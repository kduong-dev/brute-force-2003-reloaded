//! What Reloaded does when the graphics device runs out of memory or is lost (#845).
//!
//! On an adapter with too little video memory (Windows Sandbox with its vGPU off: "Microsoft Basic
//! Render Driver", 511 MB, where every level died within about 5.6 s, #845) wgpu reports the failure
//! as an uncaptured device error. wgpu 24's default handler for one panics in the render thread
//! ("wgpu error: ... Not enough memory left."), Bevy sees the render thread gone and asks for an
//! error exit, and `main` ignores the exit: the window closed with code 0 and nothing was said but
//! the log's lines. Reloaded installs its own handlers on the device at the first update, before
//! any frame: an out-of-memory error or a lost device (not `DeviceLostReason::Destroyed`, which
//! wgpu reports when the device is let go as the run ends) says the failure in the log (the console
//! in a debug build, `logs\latest.log` in a release build: play_release.rs), shows a native message
//! box with what to try, and exits with `EXIT_CODE`. Any other uncaptured error still panics, with
//! wgpu's own words. The words and the exit code are Reloaded's own (#845).

use bevy::prelude::*;
use bevy::render::renderer::RenderDevice;

/// The exit code when the graphics device fails (Reloaded's own: 1, the code a console run exits
/// with when it fails).
pub const EXIT_CODE: i32 = 1;

/// Adds the system that installs the device's handlers: at the first `Startup`, once
/// `RenderPlugin::finish` has put `RenderDevice` in the main world and before the first frame's
/// render work.
pub fn plugin(app: &mut App) {
    app.add_systems(Startup, install);
}

/// The two graphics failures Reloaded tells the player about (#845).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    /// wgpu's `Error::OutOfMemory`: the adapter has no memory left for a buffer, texture or mesh.
    OutOfMemory,
    /// The device was lost (the driver reset, the card was removed, or the adapter ran out).
    Lost,
}

/// The words a failure's message box shows, title and body (Reloaded's own, #845): what happened
/// and what to try, as the ticket asks (a graphics card with more memory, closing other programs).
fn words(failure: Failure) -> (&'static str, &'static str) {
    match failure {
        Failure::OutOfMemory => (
            "Brute Force Reloaded",
            "Brute Force Reloaded ran out of graphics memory and has to close.\n\n\
             This graphics card does not have enough memory for this level.\n\n\
             Try a graphics card with more memory, or close other programs that use the graphics \
             card, then start Reloaded again.",
        ),
        Failure::Lost => (
            "Brute Force Reloaded",
            "Brute Force Reloaded lost its graphics device and has to close.\n\n\
             The graphics driver may have reset, or the graphics card was removed or ran out of \
             memory.\n\n\
             Update the graphics driver, close other programs that use the graphics card, then \
             start Reloaded again.",
        ),
    }
}

/// What the log line calls a failure: "out of memory" or "device lost" (#845).
fn log_words(failure: Failure) -> &'static str {
    match failure {
        Failure::OutOfMemory => "out of memory",
        Failure::Lost => "device lost",
    }
}

/// The error's words and each of its sources' after it, separated by ": " ("Out of Memory: Not
/// enough memory left."): the detail the log names, wgpu's own words for the cause.
fn describe(err: &wgpu::Error) -> String {
    let mut text = err.to_string();
    let mut source = <wgpu::Error as std::error::Error>::source(err);
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// Installs the handlers on the render device: an out-of-memory error fails as `Failure::OutOfMemory`
/// (any other uncaptured error still panics, as wgpu's default handler does), and a lost device as
/// `Failure::Lost`. Runs once, before the first frame's render work (see the module notes).
fn install(device: Res<RenderDevice>) {
    let device = device.wgpu_device();
    device.on_uncaptured_error(Box::new(|err: wgpu::Error| {
        if matches!(err, wgpu::Error::OutOfMemory { .. }) {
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
}

/// Says the failure in the log, shows the message box on Windows, and exits with `EXIT_CODE`.
/// Never returns: the device can't be used after this failure, and the render thread or the
/// main thread (whichever met it) stops here with the whole process.
fn fail(failure: Failure, detail: &str) -> ! {
    eprintln!("graphics: {}: {detail}", log_words(failure));
    let _ = std::io::Write::flush(&mut std::io::stderr());
    #[cfg(windows)]
    win32::message_box(words(failure).0, words(failure).1);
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

    /// The message box's words say what happened and what to try (#845's acceptance).
    #[test]
    fn the_words_name_the_failure_and_what_to_try() {
        let (title, out_of_memory) = words(Failure::OutOfMemory);
        assert_eq!(title, "Brute Force Reloaded");
        assert!(out_of_memory.contains("ran out of graphics memory"));
        assert!(out_of_memory.contains("graphics card with more memory"));
        assert!(out_of_memory.contains("close other programs"));
        let (title, lost) = words(Failure::Lost);
        assert_eq!(title, "Brute Force Reloaded");
        assert!(lost.contains("lost its graphics device"));
        assert!(lost.contains("graphics driver"));
        assert!(lost.contains("close other programs"));
        assert_ne!(out_of_memory, lost);
    }

    /// The log's words name each failure.
    #[test]
    fn the_log_names_the_failure() {
        assert_eq!(log_words(Failure::OutOfMemory), "out of memory");
        assert_eq!(log_words(Failure::Lost), "device lost");
    }

    /// The detail joins the error's words and its sources': wgpu's "Out of Memory" and the
    /// backend's own text after it.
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
    }
}
