//! Windows: keeps the widgets visible after "Show desktop" (Win+D).
//!
//! Win+D raises the desktop above every window. Owning the widgets to the desktop would keep
//! them in front, but then a second Win+D no longer brings the other windows back. So the
//! widgets stay ordinary windows, and are raised only for as long as the desktop is shown.

/// Whose window has the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Foreground {
    Desktop,
    Widget,
    Other,
}

/// Whether the widgets belong in front now. `covered`: the desktop is above a widget.
fn should_raise(raised: bool, covered: bool, foreground: Foreground) -> bool {
    match foreground {
        Foreground::Other => false,
        Foreground::Widget => raised,
        // A plain click on the desktop does not cover the widgets, and must change nothing.
        Foreground::Desktop => raised || covered,
    }
}

#[cfg(windows)]
pub use system::start;

#[cfg(windows)]
mod system {
    use std::collections::HashMap;
    use std::thread;
    use std::time::{Duration, Instant};

    use tauri::{AppHandle, Manager, WebviewWindow};
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::KeyboardAndMouse::SetActiveWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, GetClassNameW, GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsWindowVisible,
        SetWindowPos, GW_HWNDPREV, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    use super::{should_raise, Foreground};

    const EVERY: Duration = Duration::from_millis(200);
    const LOADING: Duration = Duration::from_secs(3);
    /// Then a covered widget is left alone.
    const MAX_ATTEMPTS: u32 = 5;

    /// Follows the desktop from a thread of its own; each check is a few cheap calls.
    ///
    /// Must be called from the main thread, which owns the widgets.
    pub fn start(app: AppHandle) {
        let stand_in = StandIn::create();
        thread::spawn(move || {
            let mut raised = false;
            let mut attempts = 0;
            let mut opened: HashMap<String, (Instant, bool)> = HashMap::new();
            loop {
                thread::sleep(EVERY);
                let windows = app.webview_windows();
                opened.retain(|label, _| windows.contains_key(label));
                for (label, window) in &windows {
                    let (since, ready) = opened.entry(label.clone()).or_insert((Instant::now(), false));
                    if !*ready && since.elapsed() > LOADING {
                        *ready = window.set_focusable(true).is_ok();
                    }
                }
                let foreground = foreground();
                // Looking through the window order is the costly part: only with the desktop active.
                let is_behind = |w: &WebviewWindow| foreground == Foreground::Desktop && is_covered(w);
                let next = should_raise(raised, windows.values().any(is_behind), foreground);
                if next != raised {
                    if next {
                        stand_in.take_over(&app);
                    }
                    windows.values().for_each(|w| place(w, next));
                    (raised, attempts) = (next, 0);
                } else if raised && attempts < MAX_ATTEMPTS && windows.values().any(is_behind) {
                    attempts += 1;
                    stand_in.take_over(&app);
                    windows.values().filter(|w| is_behind(w)).for_each(insist);
                }
            }
        });
    }

    fn place(window: &WebviewWindow, front: bool) {
        let result = if front {
            window.set_always_on_bottom(false).and_then(|()| window.set_always_on_top(true))
        } else {
            window.set_always_on_top(false).and_then(|()| window.set_always_on_bottom(true))
        };
        if let Err(e) = result {
            eprintln!("folderboard: {e}");
        }
    }

    /// An invisible window that takes the place of the last used widget as the active window of
    /// this program. Windows keeps that role also while another program has the keyboard, and
    /// silently refuses to make the window that holds it topmost while the desktop is shown.
    #[derive(Clone, Copy)]
    struct StandIn(isize);

    impl StandIn {
        fn create() -> Self {
            // SAFETY: a plain window of a system class, never shown, that lives as long as the program.
            let window = unsafe {
                let (style, x, y) = (WS_POPUP, 0, 0);
                CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!(""), style, x, y, 0, 0, None, None, None, None)
            };
            Self(window.map_or(0, |hwnd| hwnd.0 as isize))
        }

        /// Does not touch the keyboard: `SetActiveWindow` acts only within this program unless
        /// it is in the foreground, and here the desktop is.
        fn take_over(self, app: &AppHandle) {
            let result = app.run_on_main_thread(move || {
                // SAFETY: the window was created on this thread; if that failed, null is refused.
                let _ = unsafe { SetActiveWindow(HWND(self.0 as *mut _)) };
            });
            if let Err(e) = result {
                eprintln!("folderboard: {e}");
            }
        }
    }

    /// Another try for a widget still covered; a failure shows at the next check.
    fn insist(window: &WebviewWindow) {
        let Ok(hwnd) = window.hwnd() else { return };
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        // SAFETY: a plain call on a window handle, which Windows validates.
        let _ = unsafe { SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags) };
    }

    fn foreground() -> Foreground {
        // SAFETY: both calls accept any handle, also a stale or null one, and only fill `pid`.
        let (hwnd, pid) = unsafe {
            let hwnd = GetForegroundWindow();
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            (hwnd, pid)
        };
        if is_desktop(hwnd) {
            Foreground::Desktop
        } else if pid == std::process::id() {
            Foreground::Widget
        } else {
            Foreground::Other
        }
    }

    fn is_desktop(hwnd: HWND) -> bool {
        let mut name = [0u16; 16];
        // SAFETY: the buffer is passed with its length, and a stale handle returns 0.
        let len = unsafe { GetClassNameW(hwnd, &mut name) };
        let name = String::from_utf16_lossy(&name[..usize::try_from(len).unwrap_or(0)]);
        name == "Progman" || name == "WorkerW"
    }

    /// Looks for the desktop among the windows above this one.
    fn is_covered(window: &WebviewWindow) -> bool {
        let Ok(mut hwnd) = window.hwnd() else { return false };
        // SAFETY: GetWindow and IsWindowVisible accept stale handles. The order can change while
        // walking, so the number of steps is limited.
        for _ in 0..4096 {
            match unsafe { GetWindow(hwnd, GW_HWNDPREV) } {
                Ok(above) if !above.is_invalid() => hwnd = above,
                _ => return false,
            }
            if is_desktop(hwnd) && unsafe { IsWindowVisible(hwnd) }.as_bool() {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{should_raise, Foreground};

    #[test]
    fn widgets_are_raised_only_while_the_desktop_is_shown() {
        use Foreground::{Desktop, Other, Widget};
        assert!(should_raise(false, true, Desktop), "Win+D");
        assert!(should_raise(true, false, Desktop), "still shown, no longer covered");
        assert!(should_raise(true, false, Widget), "a click on a widget keeps it");
        assert!(!should_raise(true, false, Other), "second Win+D, or another app opened");
        assert!(!should_raise(false, false, Desktop), "a click on the desktop");
        assert!(!should_raise(false, false, Widget), "a click on a widget");
        assert!(!should_raise(false, true, Other), "windows still changing places");
    }
}
