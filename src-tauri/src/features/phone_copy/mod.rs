//! The copy of the database the phone app reads. Saldo writes it after every change into a
//! `Phone` folder next to `saldo.db`, so a folder sync (MEGA) can carry it to the phone. The
//! live database is two files (`saldo.db` and its WAL), which a sync can deliver from different
//! moments; the copy is one complete file that appears only by a rename.

pub mod commands;
mod watcher;

pub use watcher::start_watcher;

use rusqlite::Connection;
use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::error::AppError;
use crate::features::settings::repository::set_app_setting;

pub const FOLDER: &str = "Phone";
pub const FILE: &str = "saldo-phone.db";
/// The copy's own `app_setting` row: the local moment it was written, which the phone shows.
pub const WRITTEN_AT_KEY: &str = "phone_copy_written_at";
/// Settings the phone never needs, left out of a file that leaves the Mac.
const LEFT_OUT_SETTINGS: &[&str] = &["oxr_app_id"];

/// What Settings shows about the copy in this run of the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum PhoneCopyState {
    Pending,
    #[serde(rename_all = "camelCase")]
    Written {
        written_at: String,
    },
    Failed {
        message: String,
    },
}

pub fn copy_path(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(FOLDER)
        .join(FILE)
}

/// Writes the copy of the database behind `conn` next to `db_path`. The app and `saldo mcp`
/// may write at the same moment, so each process writes under its own temporary name.
pub fn write(conn: &Connection, db_path: &Path, written_at: &str) -> Result<PathBuf, AppError> {
    let dest = copy_path(db_path);
    let folder = dest.parent().expect("the copy path has a folder");
    std::fs::create_dir_all(folder)?;
    let tmp = folder.join(format!("{FILE}.{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let written = crate::db::vacuum_into(conn, &tmp)
        .and_then(|()| stamp(&tmp, written_at))
        .and_then(|()| Ok(std::fs::rename(&tmp, &dest)?));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written.map(|()| dest)
}

/// `VACUUM INTO` writes a file in rollback-journal mode, so this commit adds no WAL beside it,
/// and SQLite syncs the file before the commit returns.
fn stamp(tmp: &Path, written_at: &str) -> Result<(), AppError> {
    let copy = Connection::open(tmp)?;
    for key in LEFT_OUT_SETTINGS {
        copy.execute("DELETE FROM app_setting WHERE key = ?1", [key])?;
    }
    set_app_setting(&copy, WRITTEN_AT_KEY, written_at)?;
    Ok(copy.close().map_err(|(_, e)| e)?)
}

/// After a move the copy beside the old database would never change again, and a phone that
/// syncs that folder would show it as if it were current. The folder goes too when it is empty.
pub fn remove(db_path: &Path) -> Result<(), String> {
    let copy = copy_path(db_path);
    match std::fs::remove_file(&copy) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {e}", copy.display()))
        }
        _ => {}
    }
    if let Some(folder) = copy.parent() {
        let _ = std::fs::remove_dir(folder);
    }
    Ok(())
}

pub fn now() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// For `saldo mcp`, whose stdout carries the protocol: a copy that cannot be written must not
/// fail a batch that is already committed.
pub fn write_after_commit(conn: &Connection, db_path: &Path) {
    if let Err(e) = write(conn, db_path, &now()) {
        eprintln!("Could not write the phone copy: {}", e.message);
    }
}

#[cfg(test)]
mod tests;
