//! Integration tests for the storage layer.
//!
//! Each test opens a fresh ephemeral SQLite database in a tempdir, runs
//! the production schema setup, and then exercises the storage API end
//! to end. No mocks, no Tauri harness — just real SQL on a real file
//! that gets cleaned up when the test ends.

use mypomodoro_lib::storage::{init_database, profiles, sessions, settings};
use std::collections::HashMap;
use tempfile::TempDir;

fn fresh_db() -> (TempDir, rusqlite::Connection) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("test.db");
    let conn = init_database(&path).expect("init_database");
    (dir, conn)
}

#[test]
fn init_database_is_idempotent() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("test.db");
    // Open twice: second call must not crash on existing tables.
    let _ = init_database(&path).unwrap();
    let _ = init_database(&path).unwrap();

    // Predefined profiles must still be there, exactly once each.
    let conn = init_database(&path).unwrap();
    let all = profiles::get_all_profiles(&conn).unwrap();
    let names: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names.iter().filter(|n| **n == "Clásico").count(), 1);
    assert_eq!(names.iter().filter(|n| **n == "52/17").count(), 1);
    assert_eq!(names.iter().filter(|n| **n == "90/20").count(), 1);
}

#[test]
fn init_database_seeds_default_settings() {
    let (_dir, conn) = fresh_db();
    let all = settings::get_all_settings(&conn).unwrap();
    assert_eq!(all.get("theme").map(String::as_str), Some("dark"));
    assert_eq!(all.get("sound_enabled").map(String::as_str), Some("true"));
    assert_eq!(all.get("notifications_enabled").map(String::as_str), Some("true"));
    assert_eq!(all.get("minimize_to_tray").map(String::as_str), Some("true"));
}

#[test]
fn init_database_migrates_legacy_discord_token_row() {
    // Seed a legacy DB with the old plaintext token, then init.
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("legacy.db");
    let seed = rusqlite::Connection::open(&path).unwrap();
    seed.execute_batch(
        "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO settings VALUES ('discord_token', 'leaked-secret');",
    )
    .unwrap();
    drop(seed);

    // Now run the production init on that file.
    let conn = init_database(&path).unwrap();
    let all = settings::get_all_settings(&conn).unwrap();
    assert!(
        !all.contains_key("discord_token"),
        "legacy plaintext token must be purged"
    );
    assert!(all.contains_key("discord_app_id"));
}

#[test]
fn settings_crud_round_trip() {
    let (_dir, conn) = fresh_db();
    assert_eq!(settings::get_setting(&conn, "missing").unwrap(), None);
    settings::set_setting(&conn, "theme", "light").unwrap();
    assert_eq!(
        settings::get_setting(&conn, "theme").unwrap().as_deref(),
        Some("light")
    );
    settings::delete_setting(&conn, "theme").unwrap();
    assert_eq!(settings::get_setting(&conn, "theme").unwrap(), None);
}

#[test]
fn settings_get_all_returns_insertion_order_independent_map() {
    let (_dir, conn) = fresh_db();
    settings::set_setting(&conn, "k1", "v1").unwrap();
    settings::set_setting(&conn, "k2", "v2").unwrap();
    let all: HashMap<String, String> = settings::get_all_settings(&conn).unwrap();
    assert_eq!(all.get("k1").map(String::as_str), Some("v1"));
    assert_eq!(all.get("k2").map(String::as_str), Some("v2"));
}

#[test]
fn profiles_insert_update_delete_round_trip() {
    let (_dir, conn) = fresh_db();
    let p = profiles::Profile {
        id: None,
        name: "Custom".into(),
        work_minutes: 30,
        short_break_minutes: 7,
        long_break_minutes: 20,
        cycles_until_long_break: 3,
        is_predefined: false,
        is_active: false,
    };
    let id = profiles::insert_profile(&conn, &p).unwrap();
    assert!(id > 0);

    // Re-fetch and mutate
    let mut fetched = profiles::get_all_profiles(&conn)
        .unwrap()
        .into_iter()
        .find(|p| p.name == "Custom")
        .expect("inserted profile should be findable");
    fetched.work_minutes = 45;
    fetched.id = Some(id);
    profiles::update_profile(&conn, &fetched).unwrap();

    let updated = profiles::get_all_profiles(&conn)
        .unwrap()
        .into_iter()
        .find(|p| p.id == Some(id))
        .unwrap();
    assert_eq!(updated.work_minutes, 45);

    // Delete
    profiles::delete_profile(&conn, id).unwrap();
    assert!(profiles::get_all_profiles(&conn)
        .unwrap()
        .iter()
        .all(|p| p.id != Some(id)));
}

#[test]
fn profiles_cannot_delete_predefined() {
    let (_dir, conn) = fresh_db();
    // Find the Clásico predefined id
    let clasico = profiles::get_all_profiles(&conn)
        .unwrap()
        .into_iter()
        .find(|p| p.name == "Clásico")
        .expect("Clásico seeded");
    let id = clasico.id.unwrap();
    profiles::delete_profile(&conn, id).unwrap();
    // Still there
    assert!(profiles::get_all_profiles(&conn)
        .unwrap()
        .iter()
        .any(|p| p.id == Some(id)));
}

#[test]
fn set_active_profile_makes_only_one_active() {
    let (_dir, conn) = fresh_db();
    let p1 = profiles::Profile {
        id: None,
        name: "A".into(),
        work_minutes: 25,
        short_break_minutes: 5,
        long_break_minutes: 15,
        cycles_until_long_break: 4,
        is_predefined: false,
        is_active: false,
    };
    let p2 = profiles::Profile {
        id: None,
        name: "B".into(),
        work_minutes: 50,
        short_break_minutes: 10,
        long_break_minutes: 20,
        cycles_until_long_break: 4,
        is_predefined: false,
        is_active: false,
    };
    let id1 = profiles::insert_profile(&conn, &p1).unwrap();
    let id2 = profiles::insert_profile(&conn, &p2).unwrap();

    profiles::set_active_profile(&conn, id1).unwrap();
    assert_eq!(profiles::get_active_profile(&conn).unwrap().unwrap().id, Some(id1));

    profiles::set_active_profile(&conn, id2).unwrap();
    let active = profiles::get_active_profile(&conn).unwrap().unwrap();
    assert_eq!(active.id, Some(id2));
    // First one is no longer active
    let all = profiles::get_all_profiles(&conn).unwrap();
    let actives: Vec<_> = all.iter().filter(|p| p.is_active).collect();
    assert_eq!(actives.len(), 1);
}

#[test]
fn sessions_insert_and_query_in_range() {
    let (_dir, conn) = fresh_db();
    let s1 = sessions::Session {
        id: None,
        start_time: "2024-01-15T10:00:00".into(),
        end_time: "2024-01-15T10:25:00".into(),
        duration_seconds: 25 * 60,
        session_type: "work".into(),
        completed: true,
        label: Some("Write tests".into()),
        profile_name: Some("Clásico".into()),
    };
    let s2 = sessions::Session {
        start_time: "2024-01-16T10:00:00".into(),
        ..s1.clone()
    };
    let s3 = sessions::Session {
        start_time: "2024-02-01T10:00:00".into(),
        ..s1.clone()
    };
    sessions::insert_session(&conn, &s1).unwrap();
    sessions::insert_session(&conn, &s2).unwrap();
    sessions::insert_session(&conn, &s3).unwrap();

    // Range covering only January
    let jan = sessions::get_sessions_in_range(
        &conn,
        "2024-01-01T00:00:00",
        "2024-01-31T23:59:59",
    )
    .unwrap();
    assert_eq!(jan.len(), 2);
    // Whole year
    let all = sessions::get_sessions_in_range(
        &conn,
        "2024-01-01T00:00:00",
        "2024-12-31T23:59:59",
    )
    .unwrap();
    assert_eq!(all.len(), 3);
}

#[test]
fn aggregate_stats_groups_by_day_and_label() {
    let (_dir, conn) = fresh_db();
    let mk = |day: &str, label: Option<&str>, mins: i64| sessions::Session {
        id: None,
        start_time: format!("{day}T10:00:00"),
        end_time: format!("{day}T10:{}:00", mins),
        duration_seconds: mins * 60,
        session_type: "work".into(),
        completed: true,
        label: label.map(String::from),
        profile_name: None,
    };
    sessions::insert_session(&conn, &mk("2024-01-15", Some("A"), 25)).unwrap();
    sessions::insert_session(&conn, &mk("2024-01-15", Some("A"), 25)).unwrap();
    sessions::insert_session(&conn, &mk("2024-01-15", Some("B"), 30)).unwrap();
    sessions::insert_session(&conn, &mk("2024-01-16", Some("A"), 25)).unwrap();
    sessions::insert_session(&conn, &mk("2024-01-16", Some(""), 10)).unwrap();
    // Out-of-range session: should not be counted
    sessions::insert_session(&conn, &mk("2024-02-01", Some("A"), 99)).unwrap();

    let stats = sessions::aggregate_stats(
        &conn,
        "2024-01-01T00:00:00",
        "2024-01-31T23:59:59",
    )
    .unwrap();

    // Total work: 25 + 25 + 30 + 25 + 10 = 115 minutes = 6900 seconds
    assert_eq!(stats.total_focus_seconds, 115 * 60);
    // 5 completed work sessions
    assert_eq!(stats.completed_pomodoros, 5);
    // 2 distinct days (2024-01-15 and 2024-01-16)
    assert_eq!(stats.by_day.len(), 2);
    // by_label: (label, total_seconds) — A sums 25+25+25=75 min, B 30 min, "" 10 min
    let label_totals: std::collections::HashMap<String, i64> = stats
        .by_label
        .iter()
        .map(|(l, t)| (l.clone().unwrap_or_default(), *t))
        .collect();
    assert_eq!(label_totals.get("A").copied(), Some(75 * 60));
    assert_eq!(label_totals.get("B").copied(), Some(30 * 60));
    assert_eq!(label_totals.get("").copied(), Some(10 * 60));
}

#[test]
fn aggregate_stats_empty_range_returns_zeros() {
    let (_dir, conn) = fresh_db();
    let stats = sessions::aggregate_stats(
        &conn,
        "2030-01-01T00:00:00",
        "2030-01-02T00:00:00",
    )
    .unwrap();
    assert_eq!(stats.completed_pomodoros, 0);
    assert_eq!(stats.total_focus_seconds, 0);
    assert!(stats.by_day.is_empty());
    assert!(stats.by_label.is_empty());
}

#[test]
fn export_csv_handles_commas_and_quotes() {
    let (_dir, conn) = fresh_db();
    let s = sessions::Session {
        id: None,
        start_time: "2024-01-15T10:00:00".into(),
        end_time: "2024-01-15T10:25:00".into(),
        duration_seconds: 1500,
        session_type: "work".into(),
        completed: true,
        // Comma + quote + newline to force csv_escape to wrap + double-quote
        label: Some("plan: \"x, y\"\nfollow up".into()),
        profile_name: None,
    };
    sessions::insert_session(&conn, &s).unwrap();

    let csv = sessions::export_sessions_csv(
        &conn,
        "2024-01-01T00:00:00",
        "2024-01-31T23:59:59",
    )
    .unwrap();

    // Header present
    assert!(csv.starts_with("id,start_time,end_time,duration_seconds,"));
    // The dangerous label should appear fully quoted with doubled inner quotes
    assert!(csv.contains("\"plan: \"\"x, y\"\"\nfollow up\""));
}
