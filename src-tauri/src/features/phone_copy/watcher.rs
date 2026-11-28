//! The app rewrites the phone copy once the database has been quiet for a moment after a commit.
//! It watches the file through a connection of its own, whose `data_version` moves on every
//! commit by any other connection: the app's own, `saldo mcp`'s, and a migration's. The demo
//! database lives in memory, so its writes never reach the file or the copy.

use rusqlite::Connection;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tauri::Manager;

use super::PhoneCopyState;
use crate::AppState;

const TICK: Duration = Duration::from_secs(1);
/// An import or an edit commits several times in a row, and one copy follows the last of them.
pub(super) const QUIET: Duration = Duration::from_secs(2);
pub(super) const RETRY: Duration = Duration::from_secs(60);

pub fn start_watcher(app: tauri::AppHandle) {
    let spawned = std::thread::Builder::new()
        .name("phone-copy".into())
        .spawn(move || {
            let state = app.state::<AppState>();
            let mut watched = None;
            loop {
                tick(&state, &mut watched, Instant::now());
                std::thread::sleep(TICK);
            }
        });
    if let Err(e) = spawned {
        eprintln!("Could not start the phone copy watcher: {e}");
    }
}

pub(super) struct Watched {
    path: PathBuf,
    conn: Connection,
    schedule: Schedule,
}

pub(super) fn tick(state: &AppState, watched: &mut Option<Watched>, now: Instant) {
    let Ok(path) = state.db_path.lock().map(|p| p.clone()) else {
        return;
    };
    if watched.as_ref().map(|w| &w.path) != Some(&path) {
        *watched = None;
        set_state(state, PhoneCopyState::Pending);
        match crate::db::open_existing(&path) {
            Ok(conn) => {
                *watched = Some(Watched {
                    path,
                    conn,
                    schedule: Schedule::new(now),
                })
            }
            Err(e) => return set_state(state, failed(&e)),
        }
    }
    let Some(w) = watched.as_mut() else { return };
    match crate::db::data_version(&w.conn) {
        Ok(version) => w.schedule.observe(version, now),
        Err(e) => return set_state(state, failed(&e)),
    }
    if !w.schedule.is_due(now) {
        return;
    }
    let written_at = super::now();
    match super::write(&w.conn, &w.path, &written_at) {
        Ok(_) => {
            w.schedule.written();
            set_state(state, PhoneCopyState::Written { written_at });
        }
        Err(e) => {
            w.schedule.failed(now);
            set_state(state, failed(&e));
        }
    }
}

fn failed(e: &crate::error::AppError) -> PhoneCopyState {
    PhoneCopyState::Failed {
        message: e.message.clone(),
    }
}

fn set_state(state: &AppState, copy: PhoneCopyState) {
    if let Ok(mut current) = state.phone_copy.lock() {
        *current = copy;
    }
}

/// When the copy is due: right after the watcher opens the file, then `QUIET` after the last
/// commit it saw, and `RETRY` after a write that failed.
#[derive(Debug)]
pub(super) struct Schedule {
    seen: Option<i64>,
    due_at: Option<Instant>,
}

impl Schedule {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            seen: None,
            due_at: Some(now),
        }
    }

    pub(super) fn observe(&mut self, version: i64, now: Instant) {
        if self.seen.is_some_and(|seen| seen != version) {
            self.due_at = Some(now + QUIET);
        }
        self.seen = Some(version);
    }

    pub(super) fn is_due(&self, now: Instant) -> bool {
        self.due_at.is_some_and(|due| now >= due)
    }

    pub(super) fn written(&mut self) {
        self.due_at = None;
    }

    pub(super) fn failed(&mut self, now: Instant) {
        self.due_at = Some(now + RETRY);
    }
}
