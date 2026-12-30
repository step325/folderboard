//! Windows: frees a widget from what stops it from becoming topmost.

use tauri::AppHandle;
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::SetActiveWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, FindWindowExW, GetWindow, SetWindowLongPtrW, GWLP_HWNDPARENT, GW_OWNER, WS_EX_TOOLWINDOW, WS_POPUP,
};

/// An invisible window that takes over two roles from the widget that was used last.
///
/// WebView2 leaves its hidden text input window (class `IME`) owned by that widget. While the
/// desktop is shown, Windows silently refuses to make the owner of such a window topmost.
#[derive(Clone, Copy)]
pub struct StandIn(isize);

impl StandIn {
    /// Must be called from the main thread, which owns the widgets.
    pub fn create() -> Self {
        // SAFETY: a plain window of a system class, never shown, that lives as long as the program.
        let window = unsafe {
            let style = WS_POPUP;
            CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!(""), style, 0, 0, 0, 0, None, None, None, None)
        };
        Self(window.map_or(0, |hwnd| hwnd.0 as isize))
    }

    /// Makes `active`, or this window, the active one of the program, then takes the text input
    /// windows of `widgets`. The keyboard stays where it is: `SetActiveWindow` acts only within
    /// the program unless that is in the foreground, and here the desktop is.
    pub fn relieve(self, app: &AppHandle, widgets: &[HWND], active: Option<HWND>) {
        if self.0 == 0 {
            return;
        }
        let widgets: Vec<isize> = widgets.iter().map(|w| w.0 as isize).collect();
        let active = active.map_or(self.0, |w| w.0 as isize);
        let result = app.run_on_main_thread(move || {
            // SAFETY: a plain call on a window of this thread, which Windows validates.
            let _ = unsafe { SetActiveWindow(HWND(active as *mut _)) };
            for ime in text_input_windows(&widgets) {
                // SAFETY: only changes the owner. Windows gives the window back by itself as soon
                // as a widget is used again.
                unsafe { SetWindowLongPtrW(ime, GWLP_HWNDPARENT, self.0) };
            }
        });
        if let Err(e) = result {
            eprintln!("folderboard: {e}");
        }
    }
}

/// The `IME` windows owned by one of `owners`. Collected first, because changing an owner
/// changes the order being walked.
fn text_input_windows(owners: &[isize]) -> Vec<HWND> {
    let mut found = Vec::new();
    let mut last = None;
    // The order can change while walking, so the number of steps is limited.
    for _ in 0..4096 {
        // SAFETY: searches top level windows by class; a stale `last` only ends the search.
        let Ok(ime) = (unsafe { FindWindowExW(None, last, w!("IME"), None) }) else { break };
        // SAFETY: accepts any handle.
        let owner = unsafe { GetWindow(ime, GW_OWNER) };
        if owner.is_ok_and(|o| owners.contains(&(o.0 as isize))) {
            found.push(ime);
        }
        last = Some(ime);
    }
    found
}
