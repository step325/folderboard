use std::collections::HashMap;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

use folderboard_core::{Date, BOARD_FILE};
use tauri::{AppHandle, Emitter, Manager};

use crate::store::Store;
use crate::windows::{label, remember_bounds};

const EVERY: Duration = Duration::from_millis(1500);

/// What makes a widget worth redrawing: another file version, or another day.
type Seen = (Option<(SystemTime, u64)>, Date);

/// Checks each board's timestamp. One `stat` per widget costs nothing measurable, and
/// unlike file notifications it also works on network drives and after file swaps.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut seen: HashMap<u32, Seen> = HashMap::new();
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
        }
    });
}

fn version(folder: &Path) -> Option<(SystemTime, u64)> {
    let meta = folder.join(BOARD_FILE).metadata().ok()?;
    Some((meta.modified().ok()?, meta.len()))
}
