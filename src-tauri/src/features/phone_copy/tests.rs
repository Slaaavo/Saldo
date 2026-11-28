use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};

use super::watcher::{flush, tick, Schedule, QUIET_AFTER_LAST_COMMIT as QUIET, RETRY};
use super::*;
use crate::features::settings::repository::{get_app_setting, set_app_setting};
use crate::AppState;

fn database(dir: &Path) -> (PathBuf, Connection) {
    let db_path = dir.join(crate::config::DB_FILENAME);
    let conn = crate::db::initialize_db(&db_path).unwrap();
    (db_path, conn)
}

fn read_only(path: &Path) -> Connection {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

fn setting(path: &Path, key: &str) -> Option<String> {
    get_app_setting(&read_only(path), key).unwrap()
}

fn file_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn the_copy_is_one_file_that_holds_what_is_still_in_the_wal() {
    let dir = tempfile::tempdir().unwrap();
    let (db_path, conn) = database(dir.path());
    set_app_setting(&conn, "theme", "dark").unwrap();
    set_app_setting(&conn, "oxr_app_id", "secret").unwrap();
    assert!(
        dir.path().join("saldo.db-wal").exists(),
        "the setup leaves the writes in the WAL"
    );

    let copy = write(&conn, &db_path, "2026-11-28T14:05:00").unwrap();

    assert_eq!(copy, dir.path().join("Phone").join("saldo-phone.db"));
    assert_eq!(file_names(&dir.path().join("Phone")), ["saldo-phone.db"]);
    let read = read_only(&copy);
    let journal_mode: String = read
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    assert_eq!(journal_mode, "delete");
    let integrity: String = read
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    let migrations = |c: &Connection| -> i64 {
        c.query_row("SELECT COUNT(*) FROM _migrations", [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(migrations(&read), migrations(&conn));
    assert_eq!(setting(&copy, "theme").as_deref(), Some("dark"));
    assert_eq!(setting(&copy, "oxr_app_id"), None);
    assert_eq!(
        setting(&copy, WRITTEN_AT_KEY).as_deref(),
        Some("2026-11-28T14:05:00")
    );
    assert_eq!(
        get_app_setting(&conn, "oxr_app_id").unwrap().as_deref(),
        Some("secret"),
        "the live database keeps the key"
    );
}

#[test]
fn a_second_write_replaces_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let (db_path, conn) = database(dir.path());
    set_app_setting(&conn, "theme", "dark").unwrap();
    let copy = write(&conn, &db_path, "2026-11-28T14:05:00").unwrap();
    set_app_setting(&conn, "theme", "light").unwrap();

    write(&conn, &db_path, "2026-11-28T14:06:00").unwrap();

    assert_eq!(setting(&copy, "theme").as_deref(), Some("light"));
    assert_eq!(
        setting(&copy, WRITTEN_AT_KEY).as_deref(),
        Some("2026-11-28T14:06:00")
    );
    assert_eq!(file_names(&dir.path().join("Phone")), ["saldo-phone.db"]);
}

#[test]
fn a_failed_write_keeps_the_last_copy_and_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let (db_path, conn) = database(dir.path());
    let copy = write(&conn, &db_path, "2026-11-28T14:05:00").unwrap();
    conn.execute_batch("DROP TABLE app_setting").unwrap();

    assert!(write(&conn, &db_path, "2026-11-28T14:06:00").is_err());

    assert_eq!(
        setting(&copy, WRITTEN_AT_KEY).as_deref(),
        Some("2026-11-28T14:05:00")
    );
    assert_eq!(file_names(&dir.path().join("Phone")), ["saldo-phone.db"]);
}

#[test]
fn a_copy_is_due_at_start_and_after_the_commits_go_quiet() {
    let t0 = Instant::now();
    let second = Duration::from_secs(1);
    let mut schedule = Schedule::new(t0);
    schedule.observe(1, t0);
    assert!(schedule.is_due(t0), "the first look writes a copy");

    schedule.written();
    schedule.observe(1, t0 + second);
    assert!(!schedule.is_due(t0 + 10 * second), "no commit, no copy");

    schedule.observe(2, t0 + 10 * second);
    schedule.observe(3, t0 + 11 * second);
    assert!(!schedule.is_due(t0 + 11 * second + QUIET - second));
    assert!(schedule.is_due(t0 + 11 * second + QUIET));

    schedule.failed(t0 + 20 * second);
    assert!(!schedule.is_due(t0 + 20 * second + RETRY - second));
    assert!(schedule.is_due(t0 + 20 * second + RETRY));
}

fn app_state(dir: &Path) -> AppState {
    let (db_path, conn) = database(dir);
    AppState::new(conn, dir.to_path_buf(), db_path, false)
}

fn written_at(state: &AppState) -> Option<String> {
    match state.phone_copy.lock().unwrap().clone() {
        PhoneCopyState::Written { written_at } => Some(written_at),
        _ => None,
    }
}

#[test]
fn the_watcher_copies_at_start_and_once_after_a_burst_of_commits() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let copy = dir.path().join("Phone").join("saldo-phone.db");
    let mut watched = None;
    let t0 = Instant::now();

    tick(&state, &mut watched, t0);
    assert!(copy.exists());
    assert!(written_at(&state).is_some());

    set_app_setting(&state.conn().unwrap(), "theme", "dark").unwrap();
    tick(&state, &mut watched, t0 + Duration::from_secs(1));
    assert_eq!(
        setting(&copy, "theme"),
        None,
        "waits for the commits to stop"
    );
    set_app_setting(&state.conn().unwrap(), "theme", "light").unwrap();
    tick(&state, &mut watched, t0 + Duration::from_secs(2));
    tick(&state, &mut watched, t0 + Duration::from_secs(2) + QUIET);

    assert_eq!(setting(&copy, "theme").as_deref(), Some("light"));
}

#[test]
fn the_watcher_sees_commits_of_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let copy = dir.path().join("Phone").join("saldo-phone.db");
    let mut watched = None;
    let t0 = Instant::now();
    tick(&state, &mut watched, t0);

    let other = crate::db::open_existing(&dir.path().join("saldo.db")).unwrap();
    set_app_setting(&other, "theme", "written-elsewhere").unwrap();
    tick(&state, &mut watched, t0 + Duration::from_secs(1));
    tick(&state, &mut watched, t0 + Duration::from_secs(1) + QUIET);

    assert_eq!(
        setting(&copy, "theme").as_deref(),
        Some("written-elsewhere")
    );
}

#[test]
fn demo_writes_never_reach_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let copy = dir.path().join("Phone").join("saldo-phone.db");
    let mut watched = None;
    let t0 = Instant::now();
    tick(&state, &mut watched, t0);
    let persistent = state
        .replace_conn(crate::db::initialize_in_memory().unwrap())
        .unwrap();

    set_app_setting(&state.conn().unwrap(), "theme", "demo").unwrap();
    tick(&state, &mut watched, t0 + Duration::from_secs(1));
    tick(&state, &mut watched, t0 + Duration::from_secs(1) + QUIET);

    assert_eq!(setting(&copy, "theme"), None);
    drop(persistent);
}

#[test]
fn the_watcher_follows_a_new_database_location() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let mut watched = None;
    let t0 = Instant::now();
    tick(&state, &mut watched, t0);

    let moved = dir.path().join("moved");
    std::fs::create_dir_all(&moved).unwrap();
    let (moved_db, moved_conn) = database(&moved);
    set_app_setting(&moved_conn, "theme", "moved").unwrap();
    *state.db_path.lock().unwrap() = moved_db;
    tick(&state, &mut watched, t0 + Duration::from_secs(1));

    assert_eq!(
        setting(&moved.join("Phone").join("saldo-phone.db"), "theme").as_deref(),
        Some("moved")
    );
}

#[test]
fn a_change_made_right_before_quitting_reaches_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let copy = dir.path().join("Phone").join("saldo-phone.db");
    let mut watched = None;
    let t0 = Instant::now();
    tick(&state, &mut watched, t0);
    set_app_setting(&state.conn().unwrap(), "theme", "changed-before-quit").unwrap();
    tick(&state, &mut watched, t0 + Duration::from_secs(1));

    flush(&state, &mut watched);

    assert_eq!(
        setting(&copy, "theme").as_deref(),
        Some("changed-before-quit")
    );
}

#[test]
fn quitting_with_nothing_changed_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let copy = dir.path().join("Phone").join("saldo-phone.db");
    let mut watched = None;
    tick(&state, &mut watched, Instant::now());
    let written = std::fs::metadata(&copy).unwrap().modified().unwrap();

    flush(&state, &mut watched);

    assert_eq!(
        std::fs::metadata(&copy).unwrap().modified().unwrap(),
        written
    );
}

fn leftover(folder: &Path, name: &str, age: Duration) -> PathBuf {
    let path = folder.join(name);
    let file = std::fs::File::create(&path).unwrap();
    file.set_modified(std::time::SystemTime::now() - age)
        .unwrap();
    path
}

#[test]
fn a_write_cut_off_by_a_dead_process_is_cleared_by_the_next_write() {
    let dir = tempfile::tempdir().unwrap();
    let (db_path, conn) = database(dir.path());
    let folder = dir.path().join("Phone");
    write(&conn, &db_path, "2026-11-28T14:05:00").unwrap();
    let minutes = Duration::from_secs(120);
    leftover(&folder, "saldo-phone.db.99999.tmp", minutes);
    leftover(&folder, "saldo-phone.db.99999.tmp-journal", minutes);
    let running = leftover(&folder, "saldo-phone.db.88888.tmp", Duration::ZERO);

    write(&conn, &db_path, "2026-11-28T14:06:00").unwrap();

    assert_eq!(
        file_names(&folder),
        ["saldo-phone.db", "saldo-phone.db.88888.tmp"],
        "a write still running in another process keeps its file"
    );
    assert!(running.exists());
}

#[test]
fn a_stale_copy_goes_with_its_leftovers_and_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (db_path, conn) = database(dir.path());
    let folder = dir.path().join("Phone");
    write(&conn, &db_path, "2026-11-28T14:05:00").unwrap();
    leftover(&folder, "saldo-phone.db.99999.tmp", Duration::ZERO);

    remove_stale_copy(&db_path).unwrap();

    assert!(!folder.exists());
}
