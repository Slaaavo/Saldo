use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite::Connection;

use super::*;
use crate::features::settings::repository::set_app_setting;
use crate::features::transactions::commands::get_accounts_snapshot_inner;
use crate::features::transactions::repository::{GetSnapshotParams, Moment};

fn mac_with_copy(dir: &Path) -> (Connection, PathBuf) {
    let db_path = dir.join("mac").join(crate::config::DB_FILENAME);
    std::fs::create_dir_all(db_path.parent().unwrap()).unwrap();
    let conn = crate::db::initialize_db(&db_path).unwrap();
    crate::demo::seed_demo_data(&conn, Some("secret".into()), None).unwrap();
    let copy = crate::features::phone_copy::write(&conn, &db_path, "2026-11-28T14:05:00").unwrap();
    (conn, copy)
}

fn picked(copy: &Path, phone: &Path) -> PathBuf {
    std::fs::create_dir_all(phone).unwrap();
    let incoming = phone.join("incoming-saldo-phone.db");
    std::fs::copy(copy, &incoming).unwrap();
    incoming
}

fn live_snapshot(conn: &Connection, person_id: Option<i64>) -> serde_json::Value {
    let snapshot = get_accounts_snapshot_inner(
        conn,
        GetSnapshotParams {
            moment: Moment::live(Local::now().date_naive()),
            person_id,
        },
    )
    .unwrap();
    serde_json::to_value(snapshot).unwrap()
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
fn the_phone_shows_the_numbers_the_mac_shows() {
    let dir = tempfile::tempdir().unwrap();
    let (mac, copy) = mac_with_copy(dir.path());
    let phone = dir.path().join("phone");
    let incoming = picked(&copy, &phone);

    let (shown_conn, kept) = adopt(&incoming, &phone).unwrap();

    assert_eq!(live_snapshot(&shown_conn, None), live_snapshot(&mac, None));
    let person: i64 = mac
        .query_row("SELECT id FROM person ORDER BY id LIMIT 1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(
        live_snapshot(&shown_conn, Some(person)),
        live_snapshot(&mac, Some(person))
    );
    assert_eq!(
        shown(&shown_conn).written_at.as_deref(),
        Some("2026-11-28T14:05:00")
    );
    assert_eq!(kept, phone.join("saldo-phone-1.db"));
    assert!(!incoming.exists());
}

#[test]
fn the_live_database_is_not_a_phone_copy() {
    let dir = tempfile::tempdir().unwrap();
    let (mac, _) = mac_with_copy(dir.path());
    drop(mac);
    let phone = dir.path().join("phone");
    let incoming = picked(&dir.path().join("mac").join("saldo.db"), &phone);

    assert_eq!(adopt(&incoming, &phone).err(), Some(Problem::NotPhoneCopy));
    assert!(file_names(&phone).is_empty(), "{:?}", file_names(&phone));
}

#[test]
fn a_file_cut_off_by_a_sync_is_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let (_, copy) = mac_with_copy(dir.path());
    let phone = dir.path().join("phone");
    let incoming = picked(&copy, &phone);
    let bytes = std::fs::read(&incoming).unwrap();
    std::fs::write(&incoming, &bytes[..bytes.len() / 2]).unwrap();

    assert_eq!(adopt(&incoming, &phone).err(), Some(Problem::Unreadable));
    assert!(file_names(&phone).is_empty());
}

#[test]
fn a_copy_from_a_newer_saldo_asks_for_an_update() {
    let dir = tempfile::tempdir().unwrap();
    let (_, copy) = mac_with_copy(dir.path());
    let phone = dir.path().join("phone");
    let incoming = picked(&copy, &phone);
    Connection::open(&incoming)
        .unwrap()
        .execute(
            "INSERT INTO _migrations (filename) VALUES ('999_from_the_future.sql')",
            [],
        )
        .unwrap();

    assert_eq!(adopt(&incoming, &phone).err(), Some(Problem::NewerSaldo));
}

#[test]
fn the_newest_kept_copy_wins_and_the_others_go() {
    let dir = tempfile::tempdir().unwrap();
    let (mac, copy) = mac_with_copy(dir.path());
    let phone = dir.path().join("phone");
    let (first, first_path) = adopt(&picked(&copy, &phone), &phone).unwrap();
    set_app_setting(&mac, "theme", "newer").unwrap();
    let copy = crate::features::phone_copy::write(
        &mac,
        &dir.path().join("mac").join("saldo.db"),
        "2026-11-28T15:00:00",
    )
    .unwrap();

    let (_second, second_path) = adopt(&picked(&copy, &phone), &phone).unwrap();
    assert_eq!(newest_kept(&phone), Some(second_path.clone()));
    drop(first);
    remove_other_copies(&phone, &second_path);

    assert!(!first_path.exists());
    assert!(file_names(&phone)
        .iter()
        .all(|name| name.starts_with("saldo-phone-2.db")));
}

#[test]
fn a_file_that_is_no_saldo_database_is_not_the_phone_copy() {
    let dir = tempfile::tempdir().unwrap();
    let phone = dir.path().join("phone");
    std::fs::create_dir_all(&phone).unwrap();
    let pdf = phone.join("pdf");
    std::fs::write(&pdf, b"%PDF-1.7 a receipt, not a database").unwrap();
    let other_app = phone.join("other");
    Connection::open(&other_app)
        .unwrap()
        .execute_batch("CREATE TABLE notes (text TEXT)")
        .unwrap();

    assert_eq!(adopt(&pdf, &phone).err(), Some(Problem::NotPhoneCopy));
    assert_eq!(adopt(&other_app, &phone).err(), Some(Problem::NotPhoneCopy));
}

#[test]
fn an_empty_or_missing_file_is_unreadable_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let phone = dir.path().join("phone");
    std::fs::create_dir_all(&phone).unwrap();
    let empty = phone.join("empty");
    std::fs::write(&empty, b"").unwrap();
    let missing = phone.join("missing");

    assert_eq!(adopt(&empty, &phone).err(), Some(Problem::Unreadable));
    assert_eq!(adopt(&missing, &phone).err(), Some(Problem::Unreadable));
    assert!(file_names(&phone).is_empty(), "{:?}", file_names(&phone));
}

#[test]
fn a_copy_numbers_after_the_kept_one_whatever_the_clock_says() {
    let dir = tempfile::tempdir().unwrap();
    let (_, copy) = mac_with_copy(dir.path());
    let phone = dir.path().join("phone");
    std::fs::create_dir_all(&phone).unwrap();
    std::fs::copy(&copy, phone.join("saldo-phone-41.db")).unwrap();

    let (_, kept) = adopt(&picked(&copy, &phone), &phone).unwrap();

    assert_eq!(kept, phone.join("saldo-phone-42.db"));
    assert_eq!(newest_kept(&phone), Some(kept));
}
