use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use folderboard_core::state_dir;
use serde::{Deserialize, Serialize};

const QUIET: Duration = Duration::from_secs(30 * 60);

/// What the hooks remember about one agent session, kept in the private state folder.
#[derive(Debug, Serialize, Deserialize)]
pub struct Session {
    start: SystemTime,
    reminded: Option<SystemTime>,
}

impl Session {
    /// Loads the session, starting it now when it is not known yet.
    pub fn load_or_start(id: &str) -> Self {
        let known = file(id).and_then(|f| fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok());
        known.unwrap_or_else(|| {
            let fresh = Self { start: SystemTime::now(), reminded: None };
            fresh.save(id);
            fresh
        })
    }

    /// Work done after this moment still has to reach the board.
    pub fn since(&self) -> SystemTime {
        self.reminded.map_or(self.start, |r| r.max(self.start))
    }

    /// True for half an hour after a reminder.
    pub fn is_quiet(&self) -> bool {
        self.reminded.is_some_and(|r| r.elapsed().is_ok_and(|e| e < QUIET))
    }

    /// Records a reminder. Returns false if it could not be saved: then stay silent,
    /// because the same reminder would come back at every stop.
    pub fn mark_reminded(&mut self, id: &str) -> bool {
        self.reminded = Some(SystemTime::now());
        self.save(id)
    }

    fn save(&self, id: &str) -> bool {
        let Some(path) = file(id) else { return false };
        serde_json::to_vec(self).is_ok_and(|bytes| fs::write(path, bytes).is_ok())
    }
}

fn file(id: &str) -> Option<PathBuf> {
    let mut hasher = DefaultHasher::new();
    id.hash(&mut hasher);
    Some(state_dir().ok()?.join(format!("session-{:016x}.json", hasher.finish())))
}
