#[cfg(mobile)]
pub mod phone;

use rusqlite::Connection;
use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::features::phone_copy::WRITTEN_AT_KEY;
use crate::features::settings::repository::get_app_setting;
use crate::migrations::{self, SchemaMismatch};

const KEPT_PREFIX: &str = "saldo-phone-";
const KEPT_SUFFIX: &str = ".db";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// Not a whole SQLite database, for example while a sync is still writing it.
    Unreadable,
    NoCopyInFolder,
    NotPhoneCopy,
    NewerSaldo,
    CannotOpen,
    NoAccess,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlanceState {
    pub shown: Option<Shown>,
    pub problem: Option<Problem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub written_at: Option<String>,
}

pub fn shown(conn: &Connection) -> Shown {
    Shown {
        written_at: get_app_setting(conn, WRITTEN_AT_KEY).ok().flatten(),
    }
}

/// A new name per copy keeps a WAL left by the previous copy from ever meeting the next one.
pub fn adopt(incoming: &Path, dir: &Path) -> Result<(Connection, PathBuf), Problem> {
    let checked = check(incoming);
    remove_side_files(incoming);
    if let Err(problem) = checked {
        let _ = std::fs::remove_file(incoming);
        return Err(problem);
    }
    let next = kept_copies(dir)
        .iter()
        .map(|(number, _)| number + 1)
        .max()
        .unwrap_or(1);
    let kept = dir.join(format!("{KEPT_PREFIX}{next}{KEPT_SUFFIX}"));
    std::fs::rename(incoming, &kept).map_err(|_| Problem::CannotOpen)?;
    match open_kept(&kept) {
        Ok(conn) => Ok((conn, kept)),
        Err(_) => {
            crate::db::remove_db_files(&kept);
            Err(Problem::CannotOpen)
        }
    }
}

const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

fn check(path: &Path) -> Result<(), Problem> {
    let mut header = [0u8; 16];
    let read = std::fs::File::open(path)
        .and_then(|mut file| std::io::Read::read(&mut file, &mut header))
        .map_err(|_| Problem::Unreadable)?;
    if read == 0 {
        return Err(Problem::Unreadable);
    }
    if read < SQLITE_HEADER.len() || header != SQLITE_HEADER {
        return Err(Problem::NotPhoneCopy);
    }
    let conn = Connection::open(path).map_err(|_| Problem::Unreadable)?;
    let integrity: String = conn
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|_| Problem::Unreadable)?;
    if integrity != "ok" {
        return Err(Problem::Unreadable);
    }
    match migrations::check_schema(&conn) {
        Ok(Ok(())) | Ok(Err(SchemaMismatch::Behind { .. })) => {}
        Ok(Err(SchemaMismatch::Ahead { .. })) => return Err(Problem::NewerSaldo),
        Ok(Err(SchemaMismatch::NotInitialized)) => return Err(Problem::NotPhoneCopy),
        Err(_) => return Err(Problem::Unreadable),
    }
    match get_app_setting(&conn, WRITTEN_AT_KEY) {
        Ok(Some(_)) => Ok(()),
        _ => Err(Problem::NotPhoneCopy),
    }
}

fn remove_side_files(path: &Path) {
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut side = path.as_os_str().to_owned();
        side.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(side));
    }
}

pub fn open_kept(path: &Path) -> Result<Connection, crate::error::AppError> {
    let conn = crate::db::initialize_db(path)?;
    crate::features::transactions::repository::generate_depreciation_events(&conn)?;
    Ok(conn)
}

pub fn newest_kept(dir: &Path) -> Option<PathBuf> {
    kept_copies(dir)
        .into_iter()
        .max_by_key(|(number, _)| *number)
        .map(|(_, path)| path)
}

pub fn remove_other_copies(dir: &Path, keep: &Path) {
    for (_, path) in kept_copies(dir) {
        if path != keep {
            crate::db::remove_db_files(&path);
        }
    }
}

fn kept_copies(dir: &Path) -> Vec<(u64, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_str()?;
            let number = name.strip_prefix(KEPT_PREFIX)?.strip_suffix(KEPT_SUFFIX)?;
            Some((number.parse().ok()?, path))
        })
        .collect()
}

#[cfg(test)]
mod tests;
