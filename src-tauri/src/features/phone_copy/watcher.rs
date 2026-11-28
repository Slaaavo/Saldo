//! It watches the file through a connection of its own, whose `data_version` moves on every
//! commit by any other connection.

use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::Manager;

use super::PhoneCopyState;
use crate::AppState;

const TICK: Duration = Duration::from_secs(1);
pub(super) const QUIET_AFTER_LAST_COMMIT: Duration = Duration::from_secs(2);
pub(super) const RETRY: Duration = Duration::from_secs(60);

struct PhoneCopyWatch(Mutex<Option<Watched>>);

pub fn start_watcher(app: tauri::AppHandle) {
    app.manage(PhoneCopyWatch(Mutex::new(None)));
    let spawned = std::thread::Builder::new()
        .name("phone-copy".into())
        .spawn(move || loop {
            if let Ok(mut watched) = app.state::<PhoneCopyWatch>().0.lock() {
                tick(&app.state::<AppState>(), &mut watched, Instant::now());
            }
            std::thread::sleep(TICK);
        });
    if let Err(e) = spawned {
        eprintln!("Could not start the phone copy watcher: {e}");
    }
}

/// A change made just before quitting is still inside its quiet period, so the copy is written
/// now instead of never.
pub fn flush_on_exit(app: &tauri::AppHandle) {
    let Some(watch) = app.try_state::<PhoneCopyWatch>() else {
        return;
    };
    let Ok(mut watched) = watch.0.lock() else {
        return;
    };
    flush(&app.state::<AppState>(), &mut watched);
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
    if w.schedule.is_due(now) {
        write_now(state, w, now);
    }
}

pub(super) fn flush(state: &AppState, watched: &mut Option<Watched>) {
    let Some(w) = watched.as_mut() else { return };
    let now = Instant::now();
    if let Ok(version) = crate::db::data_version(&w.conn) {
        w.schedule.observe(version, now);
    }
    if w.schedule.is_pending() {
        write_now(state, w, now);
    }
}

fn write_now(state: &AppState, w: &mut Watched, now: Instant) {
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
            self.due_at = Some(now + QUIET_AFTER_LAST_COMMIT);
        }
        self.seen = Some(version);
    }

    pub(super) fn is_due(&self, now: Instant) -> bool {
        self.due_at.is_some_and(|due| now >= due)
    }

    pub(super) fn is_pending(&self) -> bool {
        self.due_at.is_some()
    }

    pub(super) fn written(&mut self) {
        self.due_at = None;
    }

    pub(super) fn failed(&mut self, now: Instant) {
        self.due_at = Some(now + RETRY);
    }
}
