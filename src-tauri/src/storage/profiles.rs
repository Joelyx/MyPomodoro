use rusqlite::Connection;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Profile {
    pub id: Option<i64>,
    pub name: String,
    pub work_minutes: i64,
    pub short_break_minutes: i64,
    pub long_break_minutes: i64,
    pub cycles_until_long_break: i64,
    pub is_predefined: bool,
    pub is_active: bool,
}

pub fn get_all_profiles(conn: &Connection) -> rusqlite::Result<Vec<Profile>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active FROM profiles ORDER BY is_predefined DESC, name ASC"
    )?;
    let profiles = stmt.query_map([], |row| {
        Ok(Profile {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            work_minutes: row.get(2)?,
            short_break_minutes: row.get(3)?,
            long_break_minutes: row.get(4)?,
            cycles_until_long_break: row.get(5)?,
            is_predefined: row.get::<_, i32>(6)? != 0,
            is_active: row.get::<_, i32>(7)? != 0,
        })
    })?;
    profiles.collect()
}

pub fn get_active_profile(conn: &Connection) -> rusqlite::Result<Option<Profile>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active FROM profiles WHERE is_active = 1 LIMIT 1"
    )?;
    let mut profiles = stmt.query_map([], |row| {
        Ok(Profile {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            work_minutes: row.get(2)?,
            short_break_minutes: row.get(3)?,
            long_break_minutes: row.get(4)?,
            cycles_until_long_break: row.get(5)?,
            is_predefined: row.get::<_, i32>(6)? != 0,
            is_active: row.get::<_, i32>(7)? != 0,
        })
    })?;
    if let Some(p) = profiles.next() {
        Ok(Some(p?))
    } else {
        Ok(None)
    }
}

pub fn insert_profile(conn: &Connection, profile: &Profile) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO profiles (name, work_minutes, short_break_minutes, long_break_minutes, cycles_until_long_break, is_predefined, is_active)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            profile.name,
            profile.work_minutes,
            profile.short_break_minutes,
            profile.long_break_minutes,
            profile.cycles_until_long_break,
            profile.is_predefined as i32,
            profile.is_active as i32,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update_profile(conn: &Connection, profile: &Profile) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE profiles SET name = ?1, work_minutes = ?2, short_break_minutes = ?3, long_break_minutes = ?4, cycles_until_long_break = ?5 WHERE id = ?6",
        rusqlite::params![
            profile.name,
            profile.work_minutes,
            profile.short_break_minutes,
            profile.long_break_minutes,
            profile.cycles_until_long_break,
            profile.id,
        ],
    )?;
    Ok(())
}

pub fn delete_profile(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM profiles WHERE id = ?1 AND is_predefined = 0", rusqlite::params![id])?;
    Ok(())
}

pub fn set_active_profile(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("UPDATE profiles SET is_active = 0", [])?;
    conn.execute("UPDATE profiles SET is_active = 1 WHERE id = ?1", rusqlite::params![id])?;
    Ok(())
}