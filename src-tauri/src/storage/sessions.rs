use rusqlite::Connection;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Session {
    pub id: Option<i64>,
    pub start_time: String,
    pub end_time: String,
    pub duration_seconds: i64,
    pub session_type: String,
    pub completed: bool,
    pub label: Option<String>,
    pub profile_name: Option<String>,
}

pub fn insert_session(conn: &Connection, session: &Session) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO sessions (start_time, end_time, duration_seconds, session_type, completed, label, profile_name)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            session.start_time,
            session.end_time,
            session.duration_seconds,
            session.session_type,
            session.completed as i32,
            session.label,
            session.profile_name,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_sessions_in_range(conn: &Connection, from: &str, to: &str) -> rusqlite::Result<Vec<Session>> {
    let mut stmt = conn.prepare(
        "SELECT id, start_time, end_time, duration_seconds, session_type, completed, label, profile_name
         FROM sessions WHERE start_time >= ?1 AND start_time <= ?2 ORDER BY start_time DESC"
    )?;
    let sessions = stmt.query_map(rusqlite::params![from, to], |row| {
        Ok(Session {
            id: Some(row.get(0)?),
            start_time: row.get(1)?,
            end_time: row.get(2)?,
            duration_seconds: row.get(3)?,
            session_type: row.get(4)?,
            completed: row.get::<_, i32>(5)? != 0,
            label: row.get(6)?,
            profile_name: row.get(7)?,
        })
    })?;
    sessions.collect()
}

/// RFC 4180 escape: wrap in quotes if field contains comma, quote, CR or LF.
/// Double up internal quotes.
fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        let escaped = field.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        field.to_string()
    }
}

pub fn export_sessions_csv(conn: &Connection, from: &str, to: &str) -> rusqlite::Result<String> {
    let sessions = get_sessions_in_range(conn, from, to)?;
    let mut csv = String::from("id,start_time,end_time,duration_seconds,session_type,completed,label,profile_name\n");
    for s in sessions {
        let label = s.label.as_deref().unwrap_or("");
        let profile = s.profile_name.as_deref().unwrap_or("");
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            s.id.unwrap_or(0),
            csv_escape(&s.start_time),
            csv_escape(&s.end_time),
            s.duration_seconds,
            csv_escape(&s.session_type),
            s.completed,
            csv_escape(label),
            csv_escape(profile),
        ));
    }
    Ok(csv)
}