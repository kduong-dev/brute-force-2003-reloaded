//! What Reloaded does when the graphics device runs out of memory or is lost (#845).
//!
//! On an adapter with too little video memory (Windows Sandbox with its vGPU off: "Microsoft Basic
//! Render Driver", 511 MB, where every level died within about 5.6 s, #845) wgpu reports the failure
//! as an uncaptured device error; a buffer that won't fit arrives as `Error::Validation`
//! with "Not enough memory left." in its source chain, and wgpu 24's default handler for one panics
//! in the render thread ("wgpu error: ... Not enough memory left."), Bevy sees the render thread gone
//! and asks for an error exit, which `main` then ignored: the window closed with code 0 and nothing was
//! said but the log's lines (`main` passes an `AppExit::error` on as the exit code since #1062).
//! Reloaded installs its own handlers on the device at the first update, before any frame: an
//! out-of-memory error (an `Error::OutOfMemory`, or a validation error whose
//! source chain holds wgpu-core's `DeviceError::OutOfMemory`) or a lost device (not
//! `DeviceLostReason::Destroyed`, which wgpu 24 reports only after an explicit `Device::destroy()`,
//! which Bevy 0.16 never calls: dropping the device calls no callback) says the failure in the log
//! (the console in a debug build, `logs\latest.log` in a release build: play_release.rs), shows a
//! native message box with what to try, and exits with `EXIT_CODE`. Any other uncaptured error still
//! panics, with wgpu's own words. The words and the exit code are Reloaded's own (#845).
//!
//! Test hook: `BF_TEST_GPU_OOM=1` allocates one 512 GiB buffer after `Startup`, which Vulkan refuses
//! at once, so the failure can be checked on a PC that has enough memory (#845's review). Vulkan
//! only: DX12 caps a buffer at 2 GiB, so there the request panics in wgpu's validation with exit
//! code 101 before the handler sees an out-of-memory error.

use bevy::prelude::*;
use bevy::render::renderer::RenderDevice;

/// The exit code when the graphics device fails (Reloaded's own: 1, the code a console run exits
/// with when it fails).
pub const EXIT_CODE: i32 = 1;

/// Test hook: `BF_TEST_GPU_OOM` allocates one 512 GiB buffer after `Startup`, which the driver refuses
/// at once on Vulkan, to trigger the out-of-memory failure on a PC that has enough memory (#845's
/// review). A `BF_TEST_*` hook, so the run is a private run: no box, just the log line and exit code 1.
/// Vulkan only: on DX12 (a 2 GiB buffer cap) the request panics with exit code 101 instead.
pub const OOM_HOOK: &str = "BF_TEST_GPU_OOM";

/// Adds the system that installs the device's handlers: at the first `Startup`, once
/// `RenderPlugin::finish` has put `RenderDevice` in the main world and before the first frame's
/// render work.
pub fn plugin(app: &mut App) {
    app.add_systems(Startup, install);
}

/// The two graphics failures Reloaded tells the player about (#845).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    /// wgpu's out of memory: the adapter has no memory left for a buffer, texture or mesh.
    OutOfMemory,
    /// The device was lost (the driver reset, the card was removed, or the adapter ran out).
    Lost,
}

/// The words a failure's message box shows, title and body (Reloaded's own, #845): what happened
/// and what to try, as the ticket asks (a graphics card with more memory, closing other programs),
/// and where the log is (`said`, play_release.rs `said_where`, #833), when it is known.
#[cfg_attr(not(windows), allow(dead_code))]
fn words(failure: Failure, said: Option<&str>) -> (&'static str, String) {
    let where_said = said.map_or_else(String::new, |w| format!("\n\nThe details are said {w}."));
    let body = match failure {
        Failure::OutOfMemory => format!(
            "Brute Force Reloaded ran out of graphics memory and has to close.\n\n\
             This graphics card does not have enough memory for this level.\n\n\
             Try a graphics card with more memory, or close other programs that use the graphics \
             card, then start Reloaded again.{where_said}"
        ),
        Failure::Lost => format!(
            "Brute Force Reloaded lost its graphics device and has to close.\n\n\
             The graphics driver may have reset, or the graphics card was removed or ran out of \
             memory.\n\n\
             Update the graphics driver, close other programs that use the graphics card, then \
             start Reloaded again.{where_said}"
        ),
    };
    ("Brute Force Reloaded", body)
}

/// What the log line calls a failure: "out of memory" or "device lost" (#845).
fn log_words(failure: Failure) -> &'static str {
    match failure {
        Failure::OutOfMemory => "out of memory",
        Failure::Lost => "device lost",
    }
}

/// Whether `err` is the graphics device running out of memory (#845): a bare `Error::OutOfMemory`
/// (`create_command_encoder` returns one), or a `Validation` error whose source chain holds
/// wgpu-core's `DeviceError::OutOfMemory` by its words, "Not enough memory left." wgpu 24 wraps the
/// real failure in transparent variants (`CreateBufferError::Device`, `CreateTextureError::Device`,
/// `QueueWriteError::Queue`, `QueueSubmitError::Queue`), which thiserror 2's `source()` skips, so
/// the walk looks for the words rather than the type (wgpu's `backend/wgpu_core.rs` does the
/// downcast itself, and only for some of the calls).
fn is_out_of_memory(err: &wgpu::Error) -> bool {
    let words = wgpu::core::device::DeviceError::OutOfMemory.to_string();
    matches!(err, wgpu::Error::OutOfMemory { .. })
        || std::iter::successors(std::error::Error::source(err), |e| e.source()).any(|e| e.to_string() == words)
}

/// The error's words and each of its sources' after it, separated by ": " ("Out of Memory: Not
/// enough memory left."): the detail the log names, wgpu's own words for the cause. For a
/// `Validation` error it starts from the source, so the log line doesn't repeat wgpu's whole
/// "Validation Error / Caused by" text.
fn describe(err: &wgpu::Error) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !matches!(err, wgpu::Error::Validation { .. }) {
        parts.push(err.to_string());
    }
    let mut source = <wgpu::Error as std::error::Error>::source(err);
    while let Some(cause) = source {
        parts.push(cause.to_string());
        source = cause.source();
    }
    parts.join(": ")
}

/// Installs the handlers on the render device: an out-of-memory error fails as `Failure::OutOfMemory`
/// (any other uncaptured error still panics, as wgpu's default handler does), and a lost device as
/// `Failure::Lost`. Runs once, before the first frame's render work (see the module notes). With
/// `OOM_HOOK` set, allocates one 512 GiB buffer here to trigger the failure on purpose.
fn install(device: Res<RenderDevice>) {
    let device = device.wgpu_device();
    device.on_uncaptured_error(Box::new(|err: wgpu::Error| {
        if is_out_of_memory(&err) {
            fail(Failure::OutOfMemory, &describe(&err));
        }
        // wgpu 24's own default handler (backend/wgpu_core.rs `default_error_handler`) for the
        // errors this ticket isn't about: a validation or internal error is a bug to see.
        panic!("wgpu error: {err}\n");
    }));
    device.set_device_lost_callback(|reason, message| {
        if reason != wgpu::DeviceLostReason::Destroyed {
            fail(Failure::Lost, &message);
        }
    });
    // (after the handler is installed: wgpu's default handler would panic first)
    if std::env::var_os(OOM_HOOK).is_some() {
        let _ = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(OOM_HOOK),
            size: 512u64 * 1024 * 1024 * 1024,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
    }
}

/// Set once the first `fail` has run, so an out-of-memory error and a lost device on two threads
/// can't show two message boxes (#845's review).
static FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Says the failure in the log, shows the message box on Windows (not in a private run: a run with
/// `BF_BACKGROUND`, `BF_CAPTURE` or a `BF_TEST_*` hook, `play_settings::private_run`, as
/// play_game_files.rs `fail` does for #762), and exits with `EXIT_CODE`. Never returns: the device
/// can't be used after this failure, and the render thread or the main thread (whichever met it)
/// stops here with the whole process. A second thread that fails at the same time waits for this one.
fn fail(failure: Failure, detail: &str) -> ! {
    if FAILED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        loop {
            std::thread::park();
        }
    }
    eprintln!("graphics: {}: {detail}", log_words(failure));
    let _ = std::io::Write::flush(&mut std::io::stderr());
    #[cfg(windows)]
    if super::settings::private_run(&super::settings::Env::current()).is_none() {
        let (title, body) = words(failure, super::release::said_where().as_deref());
        win32::message_box(title, &body);
    }
    std::process::exit(EXIT_CODE);
}

/// The user32 call the message box needs, declared here rather than pulling in a Windows bindings
/// crate (as play_icon.rs and play_background.rs do). Values from the Windows SDK's WinUser.h.
#[cfg(windows)]
mod win32 {
    /// `MB_OK`: one OK button.
    const MB_OK: u32 = 0x0;
    /// `MB_ICONERROR`: the error sign.
    const MB_ICONERROR: u32 = 0x10;
    /// `MB_SETFOREGROUND`: the box comes to the front.
    const MB_SETFOREGROUND: u32 = 0x10000;
    /// `MB_TOPMOST`: above the game's window.
    const MB_TOPMOST: u32 = 0x40000;

    #[link(name = "user32")]
    extern "system" {
        /// user32's `MessageBoxW`: a native message box that blocks until OK. No owner window
        /// (`hwnd` 0): the handler may run on the render thread, which doesn't own the game's window.
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, ty: u32) -> i32;
    }

    /// The UTF-16, NUL-ended words for a Win32 wide-string call.
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Shows the message box with `title` and `body`, and waits for the player's OK.
    pub fn message_box(title: &str, body: &str) {
        let title = wide(title);
        let body = wide(body);
        // SAFETY: both strings are live, NUL-ended UTF-16 buffers for the length of the call.
        unsafe {
            MessageBoxW(0, body.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An error shaped the way wgpu 24 really reports out of memory on a failing allocation: a
    /// `Validation` error whose source chain holds wgpu-core's `DeviceError::OutOfMemory`.
    fn real_out_of_memory() -> wgpu::Error {
        wgpu::Error::Validation {
            source: Box::new(wgpu::core::error::ContextError {
                fn_ident: "Device::create_buffer",
                source: Box::new(wgpu::core::resource::CreateBufferError::Device(wgpu::core::device::DeviceError::OutOfMemory)),
                label: "mesh".into(),
            }),
            description: String::new(),
        }
    }

    /// The message box's words say what happened and what to try (#845's acceptance), and where
    /// the log is when it is known.
    #[test]
    fn the_words_name_the_failure_and_what_to_try() {
        let (title, out_of_memory) = words(Failure::OutOfMemory, Some("in logs\\latest.log beside bf_play.exe"));
        assert_eq!(title, "Brute Force Reloaded");
        assert!(out_of_memory.contains("ran out of graphics memory"));
        assert!(out_of_memory.contains("graphics card with more memory"));
        assert!(out_of_memory.contains("close other programs"));
        assert!(out_of_memory.contains("The details are said in logs\\latest.log beside bf_play.exe."));
        let (title, lost) = words(Failure::Lost, Some("on the console"));
        assert_eq!(title, "Brute Force Reloaded");
        assert!(lost.contains("lost its graphics device"));
        assert!(lost.contains("graphics driver"));
        assert!(lost.contains("close other programs"));
        assert!(lost.contains("The details are said on the console."));
        assert_ne!(out_of_memory, lost);
        assert!(!words(Failure::Lost, None).1.contains("The details are said"), "no log known: no sentence");
    }

    /// The log's words name each failure.
    #[test]
    fn the_log_names_the_failure() {
        assert_eq!(log_words(Failure::OutOfMemory), "out of memory");
        assert_eq!(log_words(Failure::Lost), "device lost");
    }

    /// The real failure (a validation error wrapping wgpu-core's out-of-memory in a transparent
    /// variant) is classed as out of memory, and a validation error without it isn't (#845's review).
    #[test]
    fn the_real_out_of_memory_is_caught() {
        let err = real_out_of_memory();
        assert!(matches!(err, wgpu::Error::Validation { .. }), "wgpu 24 reports it as a validation error");
        assert!(is_out_of_memory(&err));
        let validation = wgpu::Error::Validation { source: Box::new(std::io::Error::other("bad usage")), description: "bad usage".into() };
        assert!(!is_out_of_memory(&validation), "a validation error without the out-of-memory cause");
        let bare = wgpu::Error::OutOfMemory { source: Box::new(std::io::Error::other("Not enough memory left.")) };
        assert!(is_out_of_memory(&bare), "a bare Error::OutOfMemory");
    }

    /// The detail joins the error's words and its sources': wgpu's "Out of Memory" and the
    /// backend's own text after it; for a validation error it starts from the source, not wgpu's
    /// whole "Validation Error" text.
    #[test]
    fn describe_walks_the_sources() {
        #[derive(Debug)]
        struct Inner;
        impl std::fmt::Display for Inner {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("Not enough memory left.")
            }
        }
        impl std::error::Error for Inner {}
        let err = wgpu::Error::OutOfMemory { source: Box::new(Inner) };
        assert_eq!(describe(&err), "Out of Memory: Not enough memory left.");
        let validation = real_out_of_memory();
        let text = describe(&validation);
        assert!(!text.contains("Validation Error"), "the validation error's own words are left out: {text}");
        assert!(text.contains("In Device::create_buffer, label = 'mesh'"), "{text}");
        assert!(text.contains("Not enough memory left."), "{text}");
    }
}
