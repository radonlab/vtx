//! Window utilities.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// X11 window id passed to the PTY as `WINDOWID`; `0` when not on X11.
pub fn x11_window_id(handle: &impl HasWindowHandle) -> u64 {
    let Ok(handle) = handle.window_handle() else {
        return 0;
    };

    match handle.as_raw() {
        RawWindowHandle::Xlib(h) => h.window as u64,
        RawWindowHandle::Xcb(h) => h.window.get() as u64,
        _ => 0,
    }
}
