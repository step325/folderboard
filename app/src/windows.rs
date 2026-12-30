use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::config::{Bounds, Widget};
use crate::error::AppError;
use crate::layout::free_spot;
use crate::platform::BROWSER_ARGS;
use crate::store::Store;

const SIZE: (f64, f64) = (340.0, 480.0);
const MIN_SIZE: (f64, f64) = (260.0, 180.0);
/// How much of a widget must be on a screen for it to stay where it was.
const GRIP: i32 = 60;
/// Space around a new widget; at the top it also clears a panel.
const GAP: f64 = 40.0;

pub fn label(id: u32) -> String {
    format!("widget-{id}")
}

/// The widget a window belongs to.
pub fn id_of(window: &WebviewWindow) -> Result<u32, AppError> {
    let id = window.label().strip_prefix("widget-").and_then(|n| n.parse().ok());
    id.ok_or(AppError::UnknownWidget)
}

/// Opens every saved widget, or a first empty one.
pub fn open_all(app: &AppHandle) -> Result<(), AppError> {
    let widgets = app.state::<Store>().widgets();
    if widgets.is_empty() {
        return add(app);
    }
    widgets.iter().try_for_each(|w| open(app, w))
}

pub fn add(app: &AppHandle) -> Result<(), AppError> {
    // Fresh positions, so the new widget finds a free place.
    remember_bounds(app);
    let widget = app.state::<Store>().update(|c| c.add())?;
    open(app, &widget)
}

pub fn add_or_report(app: &AppHandle) {
    if let Err(e) = add(app) {
        eprintln!("folderboard: {e}");
    }
}

pub fn open(app: &AppHandle, widget: &Widget) -> Result<(), AppError> {
    let window = WebviewWindowBuilder::new(app, label(widget.id), WebviewUrl::App("index.html".into()))
        .title("Folderboard")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_bottom(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .inner_size(SIZE.0, SIZE.1)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
        .additional_browser_args(BROWSER_ARGS)
        .focused(false)
        // Windows: `show_desktop` turns this on once the widget has loaded, because loading
        // the page would otherwise take the keyboard from the window in use.
        .focusable(!cfg!(windows))
        .visible(false)
        .build()?;
    if let Some(b) = widget.bounds.filter(|b| is_reachable(&window, *b)) {
        window.set_size(PhysicalSize::new(b.width, b.height))?;
        window.set_position(PhysicalPosition::new(b.x, b.y))?;
    } else if let Some(monitor) = window.primary_monitor()?.or(window.available_monitors()?.into_iter().next()) {
        let others: Vec<Bounds> = app.state::<Store>().widgets().iter().filter_map(|w| w.bounds).collect();
        let (origin, area) = (monitor.position(), monitor.size());
        // Not the size of the window itself: on Linux it is zero until the window is shown.
        let pixels = |length: f64| (length * monitor.scale_factor()).round() as u32;
        let screen = Bounds { x: origin.x, y: origin.y, width: area.width, height: area.height };
        let (x, y) = free_spot(screen, (pixels(SIZE.0), pixels(SIZE.1)), pixels(GAP), &others);
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    window.show()?;
    if cfg!(windows) {
        // Showing a window there puts it in front, so it has to go back down.
        window.set_always_on_bottom(false)?;
        window.set_always_on_bottom(true)?;
    }
    Ok(())
}

/// False when the monitor that held the widget is gone.
fn is_reachable(window: &WebviewWindow, b: Bounds) -> bool {
    let monitors = window.available_monitors().unwrap_or_default();
    monitors.iter().any(|m| {
        let (p, s) = (m.position(), m.size());
        overlaps(b, (p.x, p.y), (s.width.cast_signed(), s.height.cast_signed()))
    })
}

fn overlaps(b: Bounds, origin: (i32, i32), size: (i32, i32)) -> bool {
    let right = b.x.saturating_add(b.width.cast_signed());
    right - GRIP >= origin.0 && b.x + GRIP <= origin.0 + size.0 && b.y >= origin.1 && b.y + GRIP <= origin.1 + size.1
}

/// Saves where the widgets are now.
pub fn remember_bounds(app: &AppHandle) {
    for widget in app.state::<Store>().widgets() {
        let Some(window) = app.get_webview_window(&label(widget.id)) else { continue };
        let (Ok(p), Ok(s)) = (window.outer_position(), window.inner_size()) else { continue };
        let bounds = Bounds { x: p.x, y: p.y, width: s.width, height: s.height };
        if widget.bounds != Some(bounds) {
            if let Err(e) = app.state::<Store>().edit(widget.id, |w| w.bounds = Some(bounds)) {
                eprintln!("folderboard: {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widgets_on_a_missing_monitor_are_brought_back() {
        let at = |x, y| Bounds { x, y, width: 340, height: 480 };
        let screen = ((0, 0), (1920, 1080));
        assert!(overlaps(at(100, 100), screen.0, screen.1));
        assert!(overlaps(at(-200, 0), screen.0, screen.1));
        assert!(!overlaps(at(2000, 100), screen.0, screen.1));
        assert!(!overlaps(at(100, 1060), screen.0, screen.1));
    }
}
