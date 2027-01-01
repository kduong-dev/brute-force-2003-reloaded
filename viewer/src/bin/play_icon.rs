//! The game window's icon, and the icon picture from the player's own game files (#849): the
//! game's splash_screen picture `h_10198036` (the cut splash screen's 128 x 128 logo), mirrored
//! top to bottom (the product owner's call of 2026-12-15), as build.rs makes it for the exe.
//!
//! Bevy 0.16's `Window` has no icon field (Bevy dropped it with winit 0.30's window attributes,
//! which bevy_winit 0.16 doesn't pass), so on Windows the system gives the window the exe's
//! icon resource through user32, once the window exists (its `RawHandleWrapper`, as
//! play_background.rs `show_window` reaches it, on the main thread that owns the window): the
//! large and small system icon sizes are loaded from the exe's icon group (RT_GROUP_ICON 1,
//! `LoadImageW` picking the nearest of its sizes), then set on the window with WM_SETICON and on
//! its window class with SetClassLongPtrW. That is the title bar's small icon, the taskbar's,
//! Alt-Tab's big icon and the process icon Task Manager shows.
//!
//! The local builds' exe carries that icon resource (build.rs, a debug build). A release build
//! carries none of the game's files, so its exe has no icon resource (#765): there, once the
//! game's imported files are in place (`common.tgz` and `splash_screen.tgz` in the data folder
//! the lookup reads), the picture is read from them at run time (`picture_from_data`), turned
//! into icons with `CreateIconIndirect` at the system's icon sizes, and set the same way. Before
//! the import the window keeps Windows' default icon, with no error; once the game's files are
//! there and the picture is missing or doesn't read, it keeps it and says so on the console.
//! Reloaded's own code (#849), the pixel work is `bf_viewer::icon_art`'s.
//!
//! The setup's last page writes the same picture as `BruteForceReloaded.ico` (six sizes) into
//! the game folder (`write_ico`) and, when its "Create a desktop shortcut" box is ticked,
//! creates `Brute Force Reloaded.lnk` on the desktop pointing at the exe with that `.ico` as its
//! icon (`create_shortcut`, Windows' IShellLink) — never over an existing shortcut of that name
//! without asking (`ask_replace`, a yes/no message box owned by Reloaded's window; a test run
//! leaves it and says so, or `BF_TEST_REPLACE=yes|no` answers it).
//!
//! Other platforms: the window icon does nothing (the system takes it from the executable's own
//! format there); `write_ico` writes the `.ico` file, and the shortcut is Windows' alone.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RawHandleWrapper};
use bf_viewer::bf::{archive::Archive, bxml, texture};
use bf_viewer::icon_art;
use bf_viewer::game_dir;

/// The icon's picture in the game's splash_screen library: `h_10198036`, the cut splash screen's
/// 128 x 128 logo (viewer/docs/play/README.md, "The exe's and the window's icon").
pub const PICTURE: u32 = 0x1019_8036;

/// The `.ico` file the setup writes into the game folder (#849): Reloaded's own name, the same
/// file the desktop shortcut takes its icon from.
pub const ICO_NAME: &str = "BruteForceReloaded.ico";

/// The desktop shortcut's file name the setup makes (#849): the project's name (the product
/// owner's naming, #44), as a Windows shortcut (`.lnk`).
pub const LNK_NAME: &str = "Brute Force Reloaded.lnk";

/// Adds the system that gives the primary window its icon (Windows: once the window exists, from
/// the exe's icon resource or, without one, from the game's picture once the imported files are
/// there).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, set_icon);
}

/// What a look for the game's picture found (`look_for_picture`).
#[cfg_attr(not(windows), allow(dead_code))]
enum Found {
    /// the game's files aren't there yet (the copy puts common.tgz last)
    NotYet,
    /// they are, and the picture didn't read
    Unread,
    /// the picture's pixels (`picture_from_data`)
    Picture((u32, u32, Vec<u8>)),
}

/// The wait for the game's picture: the look under way, when reading it first failed and when to try
/// again (a virus scanner may hold a newly written file for a moment), so a one-off failure tries
/// again later instead of leaving Windows' default icon at once.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Default)]
struct Waiting {
    /// When `picture_from_data` first returned None with the files there.
    first_failure: Option<std::time::Instant>,
    /// When to look again (a second after the last look).
    next_try: Option<std::time::Instant>,
    /// The look under way, on a thread of its own (#872: a game folder on a network share that can't be
    /// reached holds one some 21 s, so none is made on the window's thread).
    look: Option<std::thread::JoinHandle<Found>>,
}

/// Looks for the game's files and reads their icon picture (on a thread: `picture_once`).
#[cfg_attr(not(windows), allow(dead_code))]
fn look_for_picture() -> Found {
    let data = game_dir::data_dir();
    // (the copy puts common.tgz last: when it and splash_screen.tgz are there, the files are in)
    if !(data.join("common.tgz").is_file() && data.join("splash_screen.tgz").is_file()) {
        return Found::NotYet;
    }
    picture_from_data(&data).map_or(Found::Unread, Found::Picture)
}

/// The picture once a look has found it, without waiting for one (`now`, the frame's time): None while there
/// is nothing yet (a look under way, the files not there, or a read to try again), Some(Some) its pixels,
/// Some(None) when the files are there and it hasn't read for 15 s. One look at a time, a second apart.
#[cfg_attr(not(windows), allow(dead_code))]
fn picture_once(waiting: &mut Waiting, now: std::time::Instant, look: impl FnOnce() -> Found + Send + 'static) -> Option<Option<(u32, u32, Vec<u8>)>> {
    if waiting.look.is_none() {
        if waiting.next_try.is_none_or(|at| now >= at) {
            waiting.look = Some(std::thread::spawn(look));
        }
        return None;
    }
    if !waiting.look.as_ref().is_some_and(|l| l.is_finished()) {
        return None;
    }
    // (a look that panicked counts as one that didn't read)
    let found = waiting.look.take().and_then(|l| l.join().ok());
    waiting.next_try = Some(now + std::time::Duration::from_secs(1));
    match found {
        Some(Found::Picture(picture)) => Some(Some(picture)),
        Some(Found::NotYet) => None,
        Some(Found::Unread) | None => {
            let first = *waiting.first_failure.get_or_insert(now);
            (now.duration_since(first) >= std::time::Duration::from_secs(15)).then_some(None)
        }
    }
}

/// Gives the primary window its icon, once: after the window exists and on the main thread
/// (`NonSend<WinitWindows>`: the window belongs to it, as show_window's). With an exe icon
/// resource (a local build, build.rs) that is checked once and used at once; without one (a
/// release build) it waits for the imported game files, then reads the picture from them and
/// makes the icons from its pixels. `state`: 0 nothing yet, 1 waiting for the game's files (the
/// exe's icon resource was checked and there was none), 2 done.
fn set_icon(_main_thread: NonSend<bevy::winit::WinitWindows>, windows: Query<&RawHandleWrapper, With<PrimaryWindow>>,
            mut state: Local<u8>, mut waiting: Local<Waiting>) {
    if *state == 2 {
        return;
    }
    let Ok(handle) = windows.single() else { return };
    #[cfg(windows)]
    if let raw_window_handle::RawWindowHandle::Win32(h) = handle.get_window_handle() {
        let hwnd = h.hwnd.get() as isize;
        // (the exe's icon resource is checked once, not every frame while the files are awaited)
        if *state == 0 {
            if win32::set_icon(hwnd) {
                *state = 2;
                return;
            }
            *state = 1;
        }
        let Some(found) = picture_once(&mut waiting, std::time::Instant::now(), look_for_picture) else { return };
        match found {
            Some((w, hh, px)) => {
                if win32::set_icons_from_pixels(hwnd, &px, w as usize, hh as usize) {
                    println!("icon: the window's icon from the game's picture h_10198036 (splash_screen), {w} x {hh}");
                } else {
                    println!("icon: couldn't make the window's icon from the game's picture: Windows' default");
                }
            }
            None => println!("icon: the game's files have no picture h_10198036: Windows' default icon"),
        }
        *state = 2;
        return;
    }
    #[cfg(not(windows))]
    {
        let _ = handle;
        *state = 2;
    }
}

/// The game's icon picture from the imported files: `h_10198036` (the cut splash screen's
/// 128 x 128 logo) of the `splash_screen` library (`splash_screen.tgz`'s
/// `textures-splash_screen.xmb` and `.tex`, read with common's schemas from `common.tgz`), its
/// RGBA8 pixels mirrored top to bottom as the icon shows it (`icon_art::icon_pixels`). None if a
/// file is missing or doesn't read, the library lacks the picture, or it doesn't decode.
pub fn picture_from_data(data_dir: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let ar = Archive::open(&data_dir.join("splash_screen.tgz"), |n| {
        n == "textures-splash_screen.xmb" || n == "textures-splash_screen.tex"
    }).ok()?;
    let xmb = ar.get("textures-splash_screen.xmb")?;
    let tex = ar.get("textures-splash_screen.tex")?;
    let common = Archive::open(&data_dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
    let mut schemas = bxml::SchemaSet::default();
    for n in common.find("", ".xsb") {
        schemas.add(common.get(&n)?).ok()?;
    }
    let root = bxml::parse(xmb, &schemas).ok()?;
    let info = texture::index(&root).into_iter().find(|t| t.name == PICTURE)?;
    let px = texture::decode(&info, tex)?;
    let (w, hh) = (info.w as usize, info.h as usize);
    if px.len() != w * hh * 4 {
        return None;
    }
    Some((info.w, info.h, icon_art::icon_pixels(&px, w, hh)))
}

/// Writes the game's icon picture as `BruteForceReloaded.ico` (the six sizes `icon_art::SIZES`,
/// or those the picture holds) into `game_folder`, reading the picture from its `data` folder
/// (the imported files, `picture_from_data`). Returns the `.ico`'s path. An error says why (the
/// picture isn't there, the folder can't be written).
pub fn write_ico(game_folder: &Path) -> Result<PathBuf, String> {
    let (w, hh, px) = picture_from_data(&game_folder.join(game_dir::DATA))
        .ok_or("the game's picture h_10198036 isn't in the game's files")?;
    let sizes = icon_art::sizes(w as usize, hh as usize);
    if sizes.is_empty() {
        return Err(format!("the picture is {w} x {hh}, too small for an icon"));
    }
    let path = game_folder.join(ICO_NAME);
    std::fs::write(&path, icon_art::ico(&px, w as usize, hh as usize, &sizes))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// The desktop folder of the player's account, where the shortcut goes (#849): Windows'
/// known folder `FOLDERID_Desktop` (so a OneDrive-redirected desktop is the right one). None
/// when the system doesn't name it.
pub fn desktop_folder() -> Option<PathBuf> {
    // (under cargo test never the developer's real desktop: #849's review. cfg!, not #[cfg], so
    // the Windows calls stay compiled and used in the test build, which CI builds with no warnings)
    if cfg!(test) {
        return None;
    }
    #[cfg(windows)]
    {
        win32::desktop_folder()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// The primary window's HWND, for the owner of a message box, on Windows (#849's review: the box
/// belongs to Reloaded's window, so it doesn't float over every app and has no taskbar button of
/// its own). None when there is no window or not Windows.
pub fn window_owner(world: &mut World) -> Option<isize> {
    #[cfg(windows)]
    {
        let handle = world.query_filtered::<&RawHandleWrapper, With<PrimaryWindow>>().iter(world).next()?;
        if let raw_window_handle::RawWindowHandle::Win32(h) = handle.get_window_handle() {
            return Some(h.hwnd.get() as isize);
        }
        None
    }
    #[cfg(not(windows))]
    {
        let _ = world;
        None
    }
}

/// The setup's "Create a desktop shortcut" step (#849): makes `LNK_NAME` in `desktop`, pointing
/// at `exe`, starting in the exe's folder, with `ico` as its icon (the exe's own when None).
/// `ask` is called when a shortcut of that name is already there: true replaces it, false keeps
/// it. Returns the shortcut's path when written, None when an existing one was kept. An error
/// says why (Windows' own words, or that shortcuts are Windows' alone here).
pub fn create_shortcut(desktop: &Path, exe: &Path, ico: Option<&Path>, ask: impl FnOnce() -> bool)
    -> Result<Option<PathBuf>, String>
{
    let lnk = desktop.join(LNK_NAME);
    if lnk.exists() && !ask() {
        return Ok(None);
    }
    #[cfg(windows)]
    {
        win32::shortcut(&lnk, exe, ico)?;
        Ok(Some(lnk))
    }
    #[cfg(not(windows))]
    {
        let _ = (exe, ico);
        Err("desktop shortcuts are Windows' alone".into())
    }
}

/// Asks the player whether to replace an existing desktop shortcut: a native yes/no message box
/// owned by the window `owner` (the primary window's HWND, `window_owner`; #849). True for Yes.
/// On other platforms, false (kept); under cargo test, false too, so a test never shows a box
/// (the review's guard).
pub fn ask_replace(owner: Option<isize>) -> bool {
    // (cfg!, not #[cfg]: as in desktop_folder)
    if cfg!(test) {
        return false;
    }
    #[cfg(windows)]
    {
        win32::ask_replace(owner)
    }
    #[cfg(not(windows))]
    {
        let _ = owner;
        false
    }
}

/// The user32, gdi32, shell and COM calls the icon and the shortcut need, declared here or
/// through the `windows` crate (in the lock through gilrs-core; now a direct dependency of
/// viewer/Cargo.toml, #849), so no new bindings crate is pulled in. Values from the Windows
/// SDK's headers.
#[cfg(windows)]
mod win32 {
    use std::path::{Path, PathBuf};

    /// `RT_GROUP_ICON` 1: the exe's icon group (build.rs's RT_GROUP_ICON, id 1), as
    /// MAKEINTRESOURCEW(1): an ordinal in place of a name pointer.
    const ICON: *const u16 = 1 as *const u16;
    /// `IMAGE_ICON`: LoadImage is loading an icon.
    const IMAGE_ICON: u32 = 1;
    /// `LR_DEFAULTCOLOR`: the default flag, no monochrome conversion.
    const LR_DEFAULTCOLOR: u32 = 0;
    /// `WM_SETICON`; `ICON_SMALL` (0) and `ICON_BIG` (1) as its wParam.
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    /// `SM_CXICON` and `SM_CYICON` (the large icon), `SM_CXSMICON` and `SM_CYSMICON` (the small).
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;
    /// `GCLP_HICON` and `GCLP_HICONSM`: the window class's large and small icons.
    const GCLP_HICON: i32 = -14;
    const GCLP_HICONSM: i32 = -34;
    /// `MB_YESNO`, `MB_ICONQUESTION`, `MB_SETFOREGROUND`; `IDYES` (6) is Yes.
    const MB_YESNO: u32 = 0x4;
    const MB_ICONQUESTION: u32 = 0x20;
    const MB_SETFOREGROUND: u32 = 0x10000;
    const IDYES: i32 = 6;

    /// A `BITMAPINFOHEADER` (WinGdi.h): 40 bytes, top-down (`height` negative) 32-bit BI_RGB.
    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_pels_per_meter: i32,
        y_pels_per_meter: i32,
        clr_used: u32,
        clr_important: u32,
    }

    /// An `ICONINFO` (WinUser.h): an icon (not a cursor), its hotspot, and its mask and colour
    /// bitmaps as isize handles.
    #[repr(C)]
    struct IconInfo {
        icon: i32,
        x_hotspot: u32,
        y_hotspot: u32,
        mask: isize,
        color: isize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        /// kernel32's `GetModuleHandleW`: with null, this process's own exe.
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    #[link(name = "user32")]
    extern "system" {
        /// user32's `LoadImageW`: loads a resource from the module by name (an ordinal as the
        /// pointer's value); for an icon group, the size nearest cx by cy.
        fn LoadImageW(module: isize, name: *const u16, ty: u32, cx: i32, cy: i32, flags: u32) -> isize;
        /// user32's `SendMessageW`: WM_SETICON gives the window its small or big icon.
        fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        /// user32's `SetClassLongPtrW`: GCLP_HICON / GCLP_HICONSM set the class's icons (the
        /// window's own that the system reads from the class, and the class's later windows').
        fn SetClassLongPtrW(hwnd: isize, index: i32, new: isize) -> isize;
        /// user32's `GetSystemMetrics`: the system's icon sizes.
        fn GetSystemMetrics(index: i32) -> i32;
        /// user32's `CreateIconIndirect`: an icon from the `ICONINFO`'s bitmaps (user32 copies
        /// them, the caller frees its bitmaps).
        fn CreateIconIndirect(info: *const IconInfo) -> isize;
        /// user32's `MessageBoxW`: a native message box that blocks until the player answers.
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, ty: u32) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        /// gdi32's `CreateCompatibleDC`: a memory device context (null: the screen's).
        fn CreateCompatibleDC(hdc: isize) -> isize;
        /// gdi32's `DeleteDC`: frees the memory device context.
        fn DeleteDC(hdc: isize) -> i32;
        /// gdi32's `CreateDIBSection`: a DIB bitmap and a pointer to its bits (top-down when
        /// the header's height is negative), `DIB_RGB_COLORS` (0).
        fn CreateDIBSection(hdc: isize, bmi: *const BitmapInfoHeader, usage: u32,
                            bits: *mut *mut std::ffi::c_void, section: isize, offset: u32) -> isize;
        /// gdi32's `CreateBitmap`: a bitmap of `planes` planes and `bits_per_pixel` bits, its
        /// bits from the pointer (the AND mask: 1 bit a pixel).
        fn CreateBitmap(w: i32, h: i32, planes: u32, bits_per_pixel: u32, bits: *const std::ffi::c_void) -> isize;
        /// gdi32's `DeleteObject`: frees a GDI bitmap.
        fn DeleteObject(obj: isize) -> i32;
    }

    /// Gives the window `hwnd` bf_play's icon from the exe's icon resource: loads the large and
    /// small sizes from the exe's icon group and sets each on the window and its class. Returns
    /// false when the exe has no icon resource (a release build), so the caller can use the game's
    /// picture instead. The handles are owned (not LR_SHARED), never freed: the window and its
    /// class keep them for the life of the process.
    pub fn set_icon(hwnd: isize) -> bool {
        // SAFETY: the module handle is this exe (null: the calling process's file); the resource
        // is the exe's own icon group; the HWND is the live primary window, on the thread that
        // owns it (the system set_icon runs on); the icon handles stay valid (not freed).
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let big = LoadImageW(module, ICON, IMAGE_ICON, GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON), LR_DEFAULTCOLOR);
            let small = LoadImageW(module, ICON, IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR);
            if big == 0 {
                return false;
            }
            apply(hwnd, big, if small != 0 { small } else { big });
            true
        }
    }

    /// Gives the window `hwnd` the icons made from the picture's pixels (`rgba`, `w` x `h`,
    /// already mirrored as the icon shows it): one at the system's large icon size and one at
    /// its small size, each scaled by `icon_art::scaled`. Returns false if Windows made no icon.
    pub fn set_icons_from_pixels(hwnd: isize, rgba: &[u8], w: usize, h: usize) -> bool {
        // (the system's icon sizes are square: SM_CXICON for the large, SM_CXSMICON for the small)
        let large = unsafe { GetSystemMetrics(SM_CXICON) }.max(1) as usize;
        let small = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(1) as usize;
        let big = icon_from_pixels(rgba, w, h, large);
        if big == 0 {
            return false;
        }
        let small_icon = icon_from_pixels(rgba, w, h, small);
        apply(hwnd, big, if small_icon != 0 { small_icon } else { big });
        true
    }

    /// One `HICON` from `rgba` (`w` x `h`) scaled to `size` x `size`: a 32-bit top-down colour
    /// DIB (BGRA, straight alpha: icons take straight alpha) and a zeroed AND mask (every pixel
    /// opaque), through `CreateIconIndirect`; the bitmaps are freed, the icon is not. 0 on failure.
    fn icon_from_pixels(rgba: &[u8], w: usize, h: usize, size: usize) -> isize {
        let px = bf_viewer::icon_art::scaled(rgba, w, h, size, size);
        // SAFETY: the header and buffers are live for the calls; the DIB's bits pointer is
        // written only within its size * size * 4 bytes; the handles made are freed once the
        // icon copies them (or on the error paths).
        unsafe {
            let dc = CreateCompatibleDC(0);
            let bmi = BitmapInfoHeader {
                size: 40, width: size as i32, height: -(size as i32), planes: 1, bit_count: 32, compression: 0,
                size_image: 0, x_pels_per_meter: 0, y_pels_per_meter: 0, clr_used: 0, clr_important: 0,
            };
            let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
            let color = CreateDIBSection(dc, &bmi, 0, &mut bits, 0, 0);
            if dc != 0 {
                DeleteDC(dc);
            }
            if color == 0 || bits.is_null() {
                return 0;
            }
            let out = std::slice::from_raw_parts_mut(bits as *mut u8, size * size * 4);
            for i in 0..size * size {
                let p = i * 4;
                // (straight alpha: the icon's pixels are RGBA, the DIB BGRA)
                out[p] = px[p + 2];
                out[p + 1] = px[p + 1];
                out[p + 2] = px[p];
                out[p + 3] = px[p + 3];
            }
            // (1 bit a pixel, each row padded to 2 bytes; all zero: no pixel is transparent)
            let mask_bits = vec![0u8; ((size + 15) / 16) * 2 * size];
            let mask = CreateBitmap(size as i32, size as i32, 1, 1, mask_bits.as_ptr() as *const std::ffi::c_void);
            let info = IconInfo { icon: 1, x_hotspot: 0, y_hotspot: 0, mask, color };
            let icon = CreateIconIndirect(&info);
            DeleteObject(color);
            if mask != 0 {
                DeleteObject(mask);
            }
            icon
        }
    }

    /// Sets the large and small icons on the window and on its class (as `set_icon` did before
    /// #849): WM_SETICON gives the window its icons, SetClassLongPtrW the class's.
    fn apply(hwnd: isize, big: isize, small: isize) {
        // SAFETY: the HWND is the live primary window on its own thread; the HICONs stay valid.
        unsafe {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, big);
            SetClassLongPtrW(hwnd, GCLP_HICON, big);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small);
            SetClassLongPtrW(hwnd, GCLP_HICONSM, small);
        }
    }

    /// The desktop folder: Windows' known folder `FOLDERID_Desktop`, through
    /// `SHGetKnownFolderPath`; the string is copied before `CoTaskMemFree`. None if it fails.
    pub fn desktop_folder() -> Option<PathBuf> {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
        // SAFETY: the known folder call returns a COM-allocated string, freed once copied.
        unsafe {
            let pw = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None).ok()?;
            let path = String::from_utf16_lossy(pw.as_wide());
            CoTaskMemFree(Some(pw.0 as *const std::ffi::c_void));
            Some(PathBuf::from(path))
        }
    }

    /// Writes the shortcut `lnk` (`IShellLinkW` + `IPersistFile::Save`): target `exe`, starting in
    /// the exe's folder, the description "Brute Force Reloaded", and `ico` as its icon (the exe's
    /// own when None). COM is started on this thread for the call (the setup's thread); an error
    /// is Windows' own words.
    pub fn shortcut(lnk: &Path, exe: &Path, ico: Option<&Path>) -> Result<(), String> {
        use windows::core::{Interface, HSTRING};
        use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
        /// Calls `CoUninitialize` when dropped: made only after `CoInitializeEx` succeeded (S_OK or
        /// S_FALSE), and declared before `link` and `file`, so COM is uninitialized after they drop.
        /// Never made after RPC_E_CHANGED_MODE (COM was already up in another mode).
        struct ComGuard;
        impl Drop for ComGuard {
            /// Uninitializes COM on this thread, as the successful `CoInitializeEx` asks.
            fn drop(&mut self) {
                // SAFETY: this thread called CoInitializeEx successfully, and this runs once.
                unsafe { CoUninitialize(); }
            }
        }
        // (S_FALSE is Ok too: COM was already up in this mode; RPC_E_CHANGED_MODE is an error, and
        // then no CoUninitialize is called)
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok().map(|_| ComGuard);
        // SAFETY: the strings are live for each call; the COM objects are released at the end
        // of the function, before `com` drops.
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(|e| e.to_string())?;
            link.SetPath(&HSTRING::from(exe.to_string_lossy().as_ref())).map_err(|e| e.to_string())?;
            if let Some(dir) = exe.parent() {
                link.SetWorkingDirectory(&HSTRING::from(dir.to_string_lossy().as_ref())).map_err(|e| e.to_string())?;
            }
            if let Some(icon) = ico {
                link.SetIconLocation(&HSTRING::from(icon.to_string_lossy().as_ref()), 0).map_err(|e| e.to_string())?;
            }
            link.SetDescription(&HSTRING::from("Brute Force Reloaded")).map_err(|e| e.to_string())?;
            let file: IPersistFile = link.cast().map_err(|e| e.to_string())?;
            let result = file.Save(&HSTRING::from(lnk.to_string_lossy().as_ref()), true).map_err(|e| e.to_string());
            drop(file);
            drop(link);
            drop(com);
            result
        }
    }

    /// The question an existing desktop shortcut asks (#849): a native yes/no message box owned by
    /// the game's window `owner` (its HWND, or 0 when it is unknown), not topmost over other apps
    /// and without a taskbar button of its own. True for Yes (replace it), false for No.
    pub fn ask_replace(owner: Option<isize>) -> bool {
        let title: Vec<u16> = "Brute Force Reloaded".encode_utf16().chain(std::iter::once(0)).collect();
        let body: Vec<u16> = "A desktop shortcut named \"Brute Force Reloaded\" is already there.\n\nReplace it?"
            .encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: both strings are live, NUL-ended UTF-16 buffers for the call's length; the owner is
        // the live primary window (null when none is known, which Windows accepts).
        unsafe {
            MessageBoxW(owner.unwrap_or(0), body.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND) == IDYES
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder for a test to put a shortcut in (removed by `Drop`).
    struct Scratch(PathBuf);

    /// Makes the scratch folder under the system's temp folder.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_icon_test_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    impl Drop for Scratch {
        /// Removes the scratch folder and what the test made in it.
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// #849: an existing `Brute Force Reloaded.lnk` is never replaced without asking: `ask` is
    /// called, No keeps the old file untouched, and Yes replaces it. (Windows alone makes a
    /// shortcut; elsewhere the test stops at the keep.)
    #[test]
    fn an_existing_shortcut_is_kept_unless_the_answer_is_yes() {
        let s = scratch("keep");
        let exe = s.0.join("bf_play.exe");
        std::fs::write(&exe, b"exe").unwrap();
        let lnk = s.0.join(LNK_NAME);
        std::fs::write(&lnk, b"old shortcut").unwrap();
        let mut asked = 0;
        let kept = create_shortcut(&s.0, &exe, None, || {
            asked += 1;
            false
        });
        #[cfg(windows)]
        assert_eq!(kept.unwrap(), None);
        #[cfg(windows)]
        assert_eq!(asked, 1, "the player was asked once");
        #[cfg(windows)]
        assert_eq!(std::fs::read(&lnk).unwrap(), b"old shortcut", "No kept the old shortcut");
        #[cfg(not(windows))]
        assert!(kept.unwrap_err().contains("Windows"));
        #[cfg(windows)]
        {
            let made = create_shortcut(&s.0, &exe, None, || true).unwrap();
            assert_eq!(made.as_deref(), Some(lnk.as_path()), "Yes wrote it");
            assert_ne!(std::fs::read(&lnk).unwrap(), b"old shortcut", "Yes replaced the old shortcut");
        }
    }

    /// #849: with no shortcut of that name there is no question, and Windows' `IShellLinkW`
    /// writes `Brute Force Reloaded.lnk` in the folder given (the hook's or the desktop).
    #[cfg(windows)]
    #[test]
    fn the_shortcut_is_written_without_a_question() {
        let s = scratch("make");
        let exe = s.0.join("bf_play.exe");
        std::fs::write(&exe, b"exe").unwrap();
        let ico = s.0.join(ICO_NAME);
        std::fs::write(&ico, b"ico").unwrap();
        let mut asked = 0;
        let made = create_shortcut(&s.0, &exe, Some(&ico), || {
            asked += 1;
            false
        })
        .unwrap();
        assert_eq!(made.as_deref(), Some(s.0.join(LNK_NAME).as_path()));
        assert_eq!(asked, 0, "nothing to replace, no question");
        let bytes = std::fs::read(s.0.join(LNK_NAME)).unwrap();
        assert!(bytes.len() > 100, "a real .lnk file ({} bytes)", bytes.len());
    }

    /// Waits (at most 5 s) until the look under way has answered, as a later frame would find it.
    fn answered(waiting: &Waiting) {
        let at = std::time::Instant::now();
        while !waiting.look.as_ref().is_some_and(|l| l.is_finished()) {
            assert!(at.elapsed() < std::time::Duration::from_secs(5), "the look didn't answer");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// #872: a look for the picture never waits on the window's thread. The first call only starts it, the calls
    /// while it hasn't answered (a share that can't be reached holds it some 21 s) start no second one, and its
    /// answer is taken by a later call.
    #[test]
    fn a_look_never_holds_the_window() {
        let (release, held) = std::sync::mpsc::channel::<()>();
        let mut waiting = Waiting::default();
        let (now, started) = (std::time::Instant::now(), std::time::Instant::now());
        assert_eq!(picture_once(&mut waiting, now, move || {
            let _ = held.recv();
            Found::Picture((1, 1, vec![1, 2, 3, 4]))
        }), None);
        assert_eq!(picture_once(&mut waiting, now, || unreachable!("a look is under way")), None);
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "neither call waited for it");
        release.send(()).unwrap();
        answered(&waiting);
        assert_eq!(picture_once(&mut waiting, now, || unreachable!("its answer is taken first")), Some(Some((1, 1, vec![1, 2, 3, 4]))));
    }

    /// Files not there yet are waited for however long; files there whose picture doesn't read are tried again
    /// a second apart, and given up after 15 s of it (#849's wait, on #872's thread).
    #[test]
    fn a_picture_that_doesnt_read_is_tried_again_then_given_up() {
        let start = std::time::Instant::now();
        let at = |s: u64| start + std::time::Duration::from_secs(s);
        let mut waiting = Waiting::default();
        // the copy under way: not there yet, for longer than the 15 s
        for s in 0..20 {
            assert_eq!(picture_once(&mut waiting, at(s), || Found::NotYet), None);
            answered(&waiting);
            assert_eq!(picture_once(&mut waiting, at(s), || unreachable!("its answer is taken first")), None);
        }
        assert!(waiting.first_failure.is_none(), "waiting for the files is no failure");
        // the files in, and the picture not reading: a look each second, until 15 s of it
        for s in 100..115 {
            assert_eq!(picture_once(&mut waiting, at(s), || Found::Unread), None, "the look at {s} s");
            answered(&waiting);
            assert_eq!(picture_once(&mut waiting, at(s), || unreachable!("its answer is taken first")), None, "tried again after {s} s");
            assert_eq!(picture_once(&mut waiting, at(s), || unreachable!("the second isn't up")), None);
            assert!(waiting.look.is_none());
        }
        assert_eq!(picture_once(&mut waiting, at(115), || Found::Unread), None);
        answered(&waiting);
        assert_eq!(picture_once(&mut waiting, at(115), || unreachable!("its answer is taken first")), Some(None), "given up after 15 s");
    }
}
