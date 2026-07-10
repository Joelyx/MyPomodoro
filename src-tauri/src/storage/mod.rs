pub mod sessions;
pub mod profiles;
pub mod settings;

use rusqlite::Connection;
use std::path::Path;

pub fn init_database(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            start_time TEXT NOT NULL,
            end_time TEXT NOT NULL,
            duration_seconds INTEGER NOT NULL,
            session_type TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            label TEXT,
            profile_name TEXT
        );
        CREATE TABLE IF NOT EXISTS profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            work_minutes INTEGER NOT NULL,
            short_break_minutes INTEGER NOT NULL,
            long_break_minutes INTEGER NOT NULL,
            cycles_until_long_break INTEGER NOT NULL,
            is_predefined INTEGER NOT NULL DEFAULT 0,
            is_active INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );"
    )?;

    // Insert predefined profiles if they don't exist
    conn.execute(
        "INSERT OR IGNORE INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES ('Clásico', 25, 5, 15, 4, 1, 1)",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES ('52/17', 52, 17, 17, 4, 1, 0)",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES ('90/20', 90, 20, 20, 3, 1, 0)",
        [],
    )?;

    // Insert default settings if they don't exist
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('discord_app_id', '')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('discord_token', '')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('sound_enabled', 'true')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('notifications_enabled', 'true')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('minimize_to_tray', 'true')",
        [],
    )?;

    Ok(conn)
}