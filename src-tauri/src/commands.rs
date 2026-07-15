use std::sync::{Arc, Mutex};
use tauri::{State, AppHandle, Emitter, Manager};
use crate::storage::{sessions, profiles, settings};
use crate::timer::state::{TimerState, Phase};
use crate::discord::rpc::RpcManager;
use crate::discord::dnd::DndManager;
use rusqlite::Connection;

/// Validate a user-edited profile. Returns the trimmed name on success
/// so the caller can persist it. Pure: no I/O, no globals.
pub fn validate_profile(profile: &profiles::Profile) -> Result<String, String> {
    let trimmed = profile.name.trim().to_string();
    if trimmed.is_empty() {
        return Err("El nombre del perfil no puede estar vacío".to_string());
    }
    if trimmed.len() > 64 {
        return Err("El nombre del perfil es demasiado largo (máx 64)".to_string());
    }
    if !(1..=240).contains(&profile.work_minutes) {
        return Err("Duración de trabajo inválida (1-240 min)".to_string());
    }
    if !(1..=60).contains(&profile.short_break_minutes) {
        return Err("Descanso corto inválido (1-60 min)".to_string());
    }
    if !(1..=120).contains(&profile.long_break_minutes) {
        return Err("Descanso largo inválido (1-120 min)".to_string());
    }
    if !(1..=20).contains(&profile.cycles_until_long_break) {
        return Err("Ciclos inválidos (1-20)".to_string());
    }
    Ok(trimmed)
}

#[tauri::command]
pub fn start_timer(
    app: AppHandle,
    state: State<'_, Arc<Mutex<TimerState>>>,
    db: State<'_, Mutex<Connection>>,
    label: Option<String>,
) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;

    // Load active profile settings if coming from idle
    if s.phase == Phase::Idle {
        let conn = db.lock().map_err(|e| e.to_string())?;
        if let Some(profile) = profiles::get_active_profile(&conn).map_err(|e| e.to_string())? {
            s.apply_profile(
                profile.work_minutes,
                profile.short_break_minutes,
                profile.long_break_minutes,
                profile.cycles_until_long_break,
                Some(profile.name),
            );
        }
        s.phase = Phase::Working;
        s.current_cycle = 0;
        s.phase_duration_secs = s.get_phase_duration(&s.phase);
        s.seconds_left = s.phase_duration_secs as i64;
    } else {
        // Resume from pause: use remaining time as new duration
        s.phase_duration_secs = s.seconds_left.max(0) as u64;
    }

    s.label = label;
    s.is_running = true;
    s.awaiting_focus = false;
    s.start_instant = Some(std::time::Instant::now());
    let phase_duration = s.phase_duration_secs;
    drop(s);

    // Wake the timer thread so it doesn't wait up to 1s to start ticking
    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
        crate::timer::notify(&wake);
    }

    // Discord integration
    let conn = db.lock().map_err(|e| e.to_string())?;
    let app_id = settings::get_setting(&conn, "discord_app_id").map_err(|e| e.to_string())?.unwrap_or_default();
    drop(conn);
    let token = crate::secrets::get_secret("discord_token").unwrap_or_default();

    if !app_id.is_empty() {
        // Reuse existing connection if present
        if let Some(existing) = app.try_state::<Mutex<RpcManager>>() {
            if let Ok(mut rpc) = existing.lock() {
                if !rpc.is_connected() {
                    let _ = rpc.connect();
                }
                if rpc.is_connected() {
                    let end_ts = chrono::Utc::now().timestamp() + (phase_duration as i64);
                    let _ = rpc.update_activity("Trabajando", "Pomodoro en curso", Some(end_ts));
                }
                return Ok(());
            }
        }
        let mut rpc = RpcManager::new(&app_id);
        if rpc.connect().is_ok() {
            let end_ts = chrono::Utc::now().timestamp() + (phase_duration as i64);
            let _ = rpc.update_activity("Trabajando", "Pomodoro en curso", Some(end_ts));
        }
        app.manage(Mutex::new(rpc));
    }

    if !token.is_empty() {
        // Reuse existing dnd connection
        if let Some(existing) = app.try_state::<Mutex<DndManager>>() {
            if let Ok(dnd) = existing.lock() {
                let _ = dnd.set_dnd();
                return Ok(());
            }
        }
        let mut dnd = DndManager::new(&token);
        if dnd.save_current_status().is_ok() {
            let _ = dnd.set_dnd();
        }
        app.manage(Mutex::new(dnd));
    }

    Ok(())
}

#[tauri::command]
pub fn pause_timer(app: AppHandle, state: State<'_, Arc<Mutex<TimerState>>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    s.is_running = false;
    drop(s);
    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
        crate::timer::notify(&wake);
    }
    Ok(())
}

#[tauri::command]
pub fn skip_phase(app: AppHandle, state: State<'_, Arc<Mutex<TimerState>>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now();
    let elapsed_secs = s.start_instant
        .map(|inst| inst.elapsed().as_secs())
        .unwrap_or(s.phase_duration_secs);
    let actual_duration = elapsed_secs.min(s.phase_duration_secs);
    let start_time = (now - chrono::Duration::seconds(actual_duration as i64))
        .format("%Y-%m-%dT%H:%M:%S").to_string();
    let end_time = now.format("%Y-%m-%dT%H:%M:%S").to_string();

    // Snapshot the partial session data before advance_phase mutates the state
    let partial_label = s.label.clone();
    let partial_profile = s.profile_name.clone();

    let prev = s.advance_phase();
    s.awaiting_focus = false;
    s.is_running = true;

    // Save partial work session to DB if skipping a work phase
    let skip_to_idle = s.phase == Phase::Idle;
    if skip_to_idle {
        s.is_running = false;
    }
    let completed = s.current_cycle;
    let new_phase_str = s.phase.to_string();
    let prev_str = prev.to_string();
    let total_cycles = s.total_cycles;
    drop(s);
    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
        crate::timer::notify(&wake);
    }

    if skip_to_idle {
        app.emit("phase_change", serde_json::json!({
            "new_phase": new_phase_str,
            "previous_phase": prev_str,
            "cycle": completed,
            "total_cycles": total_cycles,
        })).map_err(|e| e.to_string())?;
        app.emit("timer_finished", serde_json::json!({
            "completed_cycles": completed,
        })).map_err(|e| e.to_string())?;
        return Ok(());
    }

    if prev == Phase::Working {
        if let Some(db_mutex) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
            if let Ok(conn) = db_mutex.lock() {
                let session = crate::storage::sessions::Session {
                    id: None,
                    start_time,
                    end_time,
                    duration_seconds: actual_duration as i64,
                    session_type: "work".to_string(),
                    completed: false,
                    label: partial_label,
                    profile_name: partial_profile,
                };
                let _ = crate::storage::sessions::insert_session(&conn, &session);
            }
        }
    }

    app.emit("phase_change", serde_json::json!({
        "new_phase": new_phase_str,
        "previous_phase": prev_str,
        "cycle": completed,
        "total_cycles": total_cycles,
    })).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn stop_timer(app: AppHandle, state: State<'_, Arc<Mutex<TimerState>>>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let completed = s.current_cycle;
    s.is_running = false;
    s.awaiting_focus = false;
    s.phase = Phase::Idle;
    s.seconds_left = 0;
    s.current_cycle = 0;
    s.start_instant = None;

    // Restore + disconnect Discord
    if let Some(rpc_state) = app.try_state::<Mutex<RpcManager>>() {
        let rpc = rpc_state.lock().map_err(|e| e.to_string())?;
        let _ = rpc.clear_activity();
    }
    if let Some(dnd_state) = app.try_state::<Mutex<DndManager>>() {
        let dnd = dnd_state.lock().map_err(|e| e.to_string())?;
        let _ = dnd.restore_status();
    }
    // Disconnect RPC to avoid leaking IPC connections on repeated start/stop
    if let Some(rpc_state) = app.try_state::<Mutex<RpcManager>>() {
        if let Ok(mut rpc) = rpc_state.lock() {
            rpc.disconnect();
        }
    }
    drop(s);

    // Wake the timer thread so it stops ticking immediately
    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
        crate::timer::notify(&wake);
    }

    app.emit("timer_finished", serde_json::json!({"completed_cycles": completed})).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_timer_state(state: State<'_, Arc<Mutex<TimerState>>>) -> Result<TimerState, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    Ok(s.clone())
}

#[tauri::command]
pub fn acknowledge_phase(
    app: AppHandle,
    state: State<'_, Arc<Mutex<TimerState>>>,
    db: State<'_, Mutex<Connection>>,
) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;

    if !s.awaiting_focus {
        return Ok(());
    }

    s.awaiting_focus = false;
    s.is_running = true;
    s.start_instant = Some(std::time::Instant::now());
    s.phase_duration_secs = s.get_phase_duration(&s.phase);
    s.seconds_left = s.phase_duration_secs as i64;

    // Update Discord RPC for the new phase
    let conn = db.lock().map_err(|e| e.to_string())?;
    let app_id = settings::get_setting(&conn, "discord_app_id").map_err(|e| e.to_string())?.unwrap_or_default();
    drop(conn);

    if !app_id.is_empty() {
        if let Some(rpc_state) = app.try_state::<Mutex<RpcManager>>() {
            if let Ok(rpc) = rpc_state.lock() {
                if let Some((state_str, details)) = crate::discord::presence::activity_for_phase(&s.phase) {
                    let end_ts = chrono::Utc::now().timestamp() + (s.phase_duration_secs as i64);
                    let _ = rpc.update_activity(state_str, details, Some(end_ts));
                }
            }
        }
    }

    // Emit tick to update UI
    let payload = serde_json::json!({
        "seconds_left": s.seconds_left,
        "total_seconds": s.phase_duration_secs,
        "phase": s.phase.to_string(),
        "cycle": s.current_cycle,
        "total_cycles": s.total_cycles,
    });
    app.emit("timer_tick", payload).ok();

    Ok(())
}

#[tauri::command]
pub fn get_profiles(db: State<'_, Mutex<Connection>>) -> Result<Vec<profiles::Profile>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::get_all_profiles(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_profile(db: State<'_, Mutex<Connection>>, profile: profiles::Profile) -> Result<i64, String> {
    let trimmed = validate_profile(&profile)?;

    let conn = db.lock().map_err(|e| e.to_string())?;
    let mut profile = profile;
    profile.name = trimmed;
    let id = profile.id;
    if let Some(id) = id {
        profiles::update_profile(&conn, &profile).map_err(|e| e.to_string())?;
        Ok(id)
    } else {
        profiles::insert_profile(&conn, &profile).map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn delete_profile(db: State<'_, Mutex<Connection>>, id: i64) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::delete_profile(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_active_profile(db: State<'_, Mutex<Connection>>, id: i64) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::set_active_profile(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_active_profile(db: State<'_, Mutex<Connection>>) -> Result<Option<profiles::Profile>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    profiles::get_active_profile(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_stats(db: State<'_, Mutex<Connection>>, from: String, to: String) -> Result<serde_json::Value, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let stats = sessions::aggregate_stats(&conn, &from, &to).map_err(|e| e.to_string())?;

    let by_day: std::collections::HashMap<String, i64> = stats.by_day.into_iter().collect();
    let by_label: std::collections::HashMap<String, i64> = stats.by_label.into_iter()
        .map(|(label, total)| (label.unwrap_or_else(|| "Sin etiqueta".to_string()), total))
        .collect();

    Ok(serde_json::json!({
        "total_focus_seconds": stats.total_focus_seconds,
        "completed_pomodoros": stats.completed_pomodoros,
        "by_day": by_day,
        "by_label": by_label,
    }))
}

#[tauri::command]
pub fn get_sessions(db: State<'_, Mutex<Connection>>, from: String, to: String) -> Result<Vec<sessions::Session>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    sessions::get_sessions_in_range(&conn, &from, &to).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_csv(db: State<'_, Mutex<Connection>>, from: String, to: String) -> Result<String, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    sessions::export_sessions_csv(&conn, &from, &to).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(db: State<'_, Mutex<Connection>>) -> Result<std::collections::HashMap<String, String>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let mut map = settings::get_all_settings(&conn).map_err(|e| e.to_string())?;
    drop(conn);

    // Overlay secret values from the OS keyring
    for key in crate::secrets::SECRET_KEYS {
        if let Some(v) = crate::secrets::get_secret(key) {
            map.insert(key.to_string(), v);
        } else {
            // Keyring missing entry — check DB and migrate on read
            if let Ok(conn) = db.lock() {
                if let Ok(Some(plain)) = settings::get_setting(&conn, key) {
                    if !plain.is_empty() {
                        if let Err(e) = crate::secrets::set_secret(key, &plain) {
                            eprintln!("[settings] migration to keyring failed: {}", e);
                        } else {
                            let _ = settings::delete_setting(&conn, key);
                            map.insert(key.to_string(), plain);
                        }
                    }
                }
            }
        }
    }
    Ok(map)
}

#[tauri::command]
pub fn update_setting(db: State<'_, Mutex<Connection>>, key: String, value: String) -> Result<(), String> {
    // Secret keys are routed to the OS keyring, never written to SQLite
    if crate::secrets::is_secret(&key) {
        if value.is_empty() {
            return crate::secrets::delete_secret(&key);
        }
        return crate::secrets::set_secret(&key, &value);
    }
    let conn = db.lock().map_err(|e| e.to_string())?;
    settings::set_setting(&conn, &key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn test_discord_rpc(db: State<'_, Mutex<Connection>>) -> Result<(), String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    let app_id = settings::get_setting(&conn, "discord_app_id").map_err(|e| e.to_string())?.unwrap_or_default();
    drop(conn);
    if app_id.is_empty() {
        return Err("No Discord App ID configured".to_string());
    }
    // Run on a worker thread so the Tauri main thread isn't blocked
    // by the 3-second visibility window.
    std::thread::spawn(move || {
        let mut rpc = RpcManager::new(&app_id);
        if rpc.connect().is_err() { return; }
        let _ = rpc.update_activity("Test", "MyPomodoro test", None);
        std::thread::sleep(std::time::Duration::from_secs(3));
        let _ = rpc.clear_activity();
        rpc.disconnect();
    });
    Ok(())
}

#[tauri::command]
pub fn test_discord_dnd(_db: State<'_, Mutex<Connection>>) -> Result<(), String> {
    let token = crate::secrets::get_secret("discord_token").unwrap_or_default();
    if token.is_empty() {
        return Err("No Discord token configured".to_string());
    }
    // Run on a worker thread so the 3-second DND window doesn't freeze the UI.
    std::thread::spawn(move || {
        let mut dnd = DndManager::new(&token);
        if dnd.save_current_status().is_err() { return; }
        let _ = dnd.set_dnd();
        std::thread::sleep(std::time::Duration::from_secs(3));
        let _ = dnd.restore_status();
    });
    Ok(())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    // Disconnect Discord cleanly before exit
    let state: tauri::State<Arc<Mutex<TimerState>>> = app.state();
    if let Ok(mut s) = state.lock() {
        s.is_running = false;
    }
    app.exit(0);
}