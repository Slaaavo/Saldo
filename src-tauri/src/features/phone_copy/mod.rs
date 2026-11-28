//! The live database is two files (`saldo.db` and its WAL), which a folder sync can deliver
//! from different moments. The copy is one complete file that appears only by a rename.

pub mod commands;
mod watcher;

pub use watcher::{flush_on_exit, start_watcher};

use rusqlite::Connection;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::error::AppError;
use crate::features::settings::repository::set_app_setting;

pub const FOLDER: &str = "Phone";
pub const FILE: &str = "saldo-phone.db";
/// The copy's own `app_setting` row: the local moment it was written, which the phone shows.
pub const WRITTEN_AT_KEY: &str = "phone_copy_written_at";
const SECRET_SETTINGS: &[&str] = &["oxr_app_id"];
/// Older than any write that is still running, so only a dead process's file is this old.
const ABANDONED_AFTER: Duration = Duration::from_secs(60);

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

pub fn write(conn: &Connection, db_path: &Path, written_at: &str) -> Result<PathBuf, AppError> {
    let dest = copy_path(db_path);
    let folder = dest.parent().expect("the copy path has a folder");
    std::fs::create_dir_all(folder)?;
    remove_temporary_files(folder, Some(ABANDONED_AFTER));
    let tmp = this_process_temporary_path(folder);
    let _ = std::fs::remove_file(&tmp);
    let written = crate::db::vacuum_into(conn, &tmp)
        .and_then(|()| stamp(&tmp, written_at))
        .and_then(|()| Ok(std::fs::rename(&tmp, &dest)?));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written.map(|()| dest)
}

fn this_process_temporary_path(folder: &Path) -> PathBuf {
    folder.join(format!("{FILE}.{}.tmp", std::process::id()))
}

/// The temporary files of writes, with their journals, older than `older_than` when given.
fn remove_temporary_files(folder: &Path, older_than: Option<Duration>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let temporary = name.starts_with(&format!("{FILE}."))
            && (name.ends_with(".tmp") || name.ends_with(".tmp-journal"));
        let old_enough = older_than.is_none_or(|age| {
            entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|modified| modified.elapsed().ok())
                .is_some_and(|elapsed| elapsed >= age)
        });
        if temporary && old_enough {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// `VACUUM INTO` writes a file in rollback-journal mode, so this commit adds no WAL beside it,
/// and SQLite syncs the file before the commit returns.
fn stamp(tmp: &Path, written_at: &str) -> Result<(), AppError> {
    let copy = Connection::open(tmp)?;
    for key in SECRET_SETTINGS {
        copy.execute("DELETE FROM app_setting WHERE key = ?1", [key])?;
    }
    set_app_setting(&copy, WRITTEN_AT_KEY, written_at)?;
    Ok(copy.close().map_err(|(_, e)| e)?)
}

pub fn remove_stale_copy(db_path: &Path) -> Result<(), String> {
    let copy = copy_path(db_path);
    let folder = copy.parent().expect("the copy path has a folder");
    match std::fs::remove_file(&copy) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {e}", copy.display()))
        }
        _ => {}
    }
    remove_temporary_files(folder, None);
    let _ = std::fs::remove_dir(folder);
    Ok(())
}

pub fn now() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

pub fn write_or_log(conn: &Connection, db_path: &Path) {
    if let Err(e) = write(conn, db_path, &now()) {
        eprintln!("Could not write the phone copy: {}", e.message);
    }
}

#[cfg(test)]
mod tests;
