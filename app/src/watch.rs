use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

use folderboard_core::{Date, BOARD_FILE};
use tauri::{AppHandle, Emitter, Manager};

use crate::store::Store;
use crate::windows::{label, open, remember_bounds};

const EVERY: Duration = Duration::from_millis(1500);

/// What makes a widget worth redrawing: another file version, or another day.
type Seen = (Option<(SystemTime, u64)>, Date);

/// Checks each board's timestamp. One `stat` per widget costs nothing measurable, and
/// unlike file notifications it also works on network drives and after file swaps.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut seen: HashMap<u32, Seen> = HashMap::new();
        let mut missing = HashSet::new();
        loop {
            thread::sleep(EVERY);
            for widget in app.state::<Store>().widgets() {
                let now = (widget.folder.as_deref().and_then(version), Date::today());
                if seen.insert(widget.id, now) != Some(now) {
                    // The window may be closing: nothing to refresh then.
                    let _ = app.emit_to(label(widget.id), "board-changed", ());
                }
            }
            remember_bounds(&app);
            if cfg!(windows) {
                missing = reopen_missing(&app, &missing);
            }
        }
    });
}

/// Windows closes the widgets together with the desktop when Explorer restarts. A widget
/// missing at two checks in a row is really gone, not just being created: open it again.
fn reopen_missing(app: &AppHandle, before: &HashSet<u32>) -> HashSet<u32> {
    let mut missing = HashSet::new();
    for widget in app.state::<Store>().widgets() {
        if app.get_webview_window(&label(widget.id)).is_some() {
            continue;
        }
        if !before.contains(&widget.id) {
            missing.insert(widget.id);
        } else if let Err(e) = open(app, &widget) {
            eprintln!("folderboard: {e}");
        }
    }
    missing
}

fn version(folder: &Path) -> Option<(SystemTime, u64)> {
    let meta = folder.join(BOARD_FILE).metadata().ok()?;
    Some((meta.modified().ok()?, meta.len()))
}
