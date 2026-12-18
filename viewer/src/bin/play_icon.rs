//! The game window's icon: the same picture as bf_play.exe's own, the game's splash_screen
//! picture `h_10198036` (the cut splash screen's 128 x 128 logo; build.rs makes the exe's icon
//! resource from `decompiled/cut/splash_screen/h_10198036.png` when that git-ignored picture is
//! there, in a debug build only: a release build carries none of the game's files, #765).
//!
//! Bevy 0.16's `Window` has no icon field (Bevy dropped it with winit 0.30's window attributes,
//! which bevy_winit 0.16 doesn't pass), so on Windows the system gives the window the exe's
//! icon resource through user32, once the window exists (its `RawHandleWrapper`, as
//! play_background.rs `show_window` reaches it, on the main thread that owns the window): the
//! large and small system icon sizes are loaded from the exe's icon group (RT_GROUP_ICON 1,
//! LoadImageW picking the nearest of its sizes), then set on the window with WM_SETICON and on
//! its window class with SetClassLongPtrW. That is the title bar's small icon, the taskbar's,
//! Alt-Tab's big icon and the process icon Task Manager shows. An exe built without the
//! picture (a release build's, or one where the picture isn't there) has no icon resource:
//! LoadImageW returns nothing and the window keeps Windows' default icon.
//!
//! Other platforms: nothing (the system takes the icon from the executable's own format there).

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RawHandleWrapper};

/// Adds the system that gives the primary window the exe's icon (Windows: once, when the window
/// exists).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, set_icon);
}

/// Gives the primary window bf_play.exe's icon resource, once: after the window exists and on
/// the main thread (`NonSend<WinitWindows>`: the window belongs to it, as show_window's).
fn set_icon(_main_thread: NonSend<bevy::winit::WinitWindows>, windows: Query<&RawHandleWrapper, With<PrimaryWindow>>,
            mut done: Local<bool>) {
    if *done {
        return;
    }
    let Ok(handle) = windows.single() else { return };
    *done = true;
    #[cfg(windows)]
    if let raw_window_handle::RawWindowHandle::Win32(h) = handle.get_window_handle() {
        win32::set_icon(h.hwnd.get() as isize);
    }
    #[cfg(not(windows))]
    let _ = handle;
}

/// The user32 and kernel32 calls the icon needs, declared here rather than pulling in a
/// Windows bindings crate (as play_background.rs does for SetWindowPos). Values from the
/// Windows SDK's WinUser.h.
#[cfg(windows)]
mod win32 {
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
    }

    /// Gives the window `hwnd` bf_play's icon: loads the large and small sizes from the exe's
    /// icon group and sets each on the window and its class. An exe with no icon resource loads
    /// nothing and is left as it is. The handles are owned (not LR_SHARED), never freed: the
    /// window and its class keep them for the life of the process.
    pub fn set_icon(hwnd: isize) {
        // SAFETY: the module handle is this exe (null: the calling process's file); the resource
        // is the exe's own icon group; the HWND is the live primary window, on the thread that
        // owns it (the system set_icon runs on); the icon handles stay valid (not freed).
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let big = LoadImageW(module, ICON, IMAGE_ICON, GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON), LR_DEFAULTCOLOR);
            let small = LoadImageW(module, ICON, IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR);
            if big != 0 {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG, big);
                SetClassLongPtrW(hwnd, GCLP_HICON, big);
            }
            if small != 0 {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small);
                SetClassLongPtrW(hwnd, GCLP_HICONSM, small);
            }
        }
    }
}
