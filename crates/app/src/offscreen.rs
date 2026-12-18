//! Test switch RUSTIUM_TEST_OFFSCREEN=1 (Windows): the window opens hidden, moves far off the
//! screen and only then shows, without taking focus, so update and restart tests never cover
//! the user's screen. Bounds outside every display cannot be asked of GPUI directly: it
//! replaces them with its default placement, on the user's screen.

use gpui_kit::*;

/// The switch is on (Windows only; other systems ignore it).
pub fn on() -> bool {
    cfg!(windows) && std::env::var_os("RUSTIUM_TEST_OFFSCREEN").is_some()
}

/// Moves the hidden window to x = -4000 and shows it there without activating it.
#[cfg(windows)]
pub fn show(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, ShowWindow, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_SHOWNOACTIVATE,
    };
    let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else { return };
    let hwnd = win32.hwnd.get() as _;
    // SAFETY: the handle is this live window's; plain window calls.
    unsafe {
        SetWindowPos(hwnd, std::ptr::null_mut(), -4000, 80, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

#[cfg(not(windows))]
pub fn show(_: &Window) {}
