pub mod state;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use state::{TimerState, Phase};

pub fn start_timer_thread(app: AppHandle, state: Arc<Mutex<TimerState>>) {
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(1));
            // Recover from poison so a panic in one lock holder doesn't
            // permanently kill the timer thread.
            let mut s = match state.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if !s.is_running {
                drop(s);
                continue;
            }

            let elapsed = s.start_instant.unwrap().elapsed().as_secs();
            let total = s.phase_duration_secs;
            let remaining = if elapsed >= total { 0 } else { total - elapsed };

            s.seconds_left = remaining as i64;

            let payload = serde_json::json!({
                "seconds_left": s.seconds_left,
                "total_seconds": s.phase_duration_secs,
                "phase": s.phase.to_string(),
                "cycle": s.current_cycle,
                "total_cycles": s.total_cycles,
            });
            app.emit("timer_tick", payload).ok();

            if remaining == 0 {
                handle_phase_complete(&app, &mut s);
            }
        }
    });
}

fn handle_phase_complete(app: &AppHandle, state: &mut TimerState) {
    let prev_phase = state.phase.clone();

    // Save completed work session to DB
    if prev_phase == Phase::Working {
        if let Some(db_mutex) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
            if let Ok(conn) = db_mutex.lock() {
                let now = chrono::Utc::now();
                let elapsed_secs = state.start_instant
                    .map(|inst| inst.elapsed().as_secs())
                    .unwrap_or(state.phase_duration_secs);
                let actual_duration = elapsed_secs.min(state.phase_duration_secs);
                let start_time = (now - chrono::Duration::seconds(actual_duration as i64))
                    .format("%Y-%m-%dT%H:%M:%S").to_string();
                let end_time = now.format("%Y-%m-%dT%H:%M:%S").to_string();
                let session = crate::storage::sessions::Session {
                    id: None,
                    start_time,
                    end_time,
                    duration_seconds: actual_duration as i64,
                    session_type: "work".to_string(),
                    completed: true,
                    label: state.label.clone(),
                    profile_name: state.profile_name.clone(),
                };
                let _ = crate::storage::sessions::insert_session(&conn, &session);
            }
        }
    }

    let next_phase = state.next_phase();
    state.phase = next_phase.clone();
    state.phase_duration_secs = state.get_phase_duration(&next_phase);
    state.seconds_left = state.phase_duration_secs as i64;

    if prev_phase == Phase::Working {
        state.current_cycle += 1;
    }

    // Auto-start next phase if the user has opted in, otherwise wait for
    // them to bring the window into focus.
    let auto_start = get_setting_bool(app, "auto_start_next_phase");
    if next_phase == Phase::Idle {
        state.is_running = false;
        state.start_instant = None;
        state.awaiting_focus = false;
    } else if auto_start {
        state.is_running = true;
        state.start_instant = Some(Instant::now());
        state.awaiting_focus = false;
    } else {
        state.is_running = false;
        state.start_instant = None;
        state.awaiting_focus = true;
    }

    // Send notification + sound
    let sound_enabled = get_setting_bool(app, "sound_enabled");
    let notif_enabled = get_setting_bool(app, "notifications_enabled");

    let (title, body) = match (&prev_phase, &next_phase) {
        (Phase::Working, Phase::ShortBreak) => ("Trabajo terminado", "Descanso corto - vuelve a la app para empezar"),
        (Phase::Working, Phase::LongBreak) => ("Trabajo terminado", "Descanso largo - vuelve a la app para empezar"),
        (Phase::ShortBreak, Phase::Working) => ("Descanso terminado", "A trabajar! - vuelve a la app para empezar"),
        (Phase::LongBreak, Phase::Working) => ("Descanso terminado", "A trabajar! - vuelve a la app para empezar"),
        _ => ("Fase cambiada", "Vuelve a la app para continuar"),
    };

    if notif_enabled {
        crate::notifications::send_notification(title, body);
    }
    if sound_enabled {
        // The actual audio is played by the frontend via the Web Audio API
        // (cross-platform). Backend emits an event so the UI can play it.
        app.emit("play_sound", serde_json::json!({"kind": "phase_done"})).ok();
    }

    // Update Discord
    update_discord_on_phase(app, &next_phase, state.phase_duration_secs);

    // Update tray icon
    crate::tray::update_tray_icon(app, &next_phase.to_string());

    // Emit events
    let phase_payload = serde_json::json!({
        "new_phase": next_phase.to_string(),
        "previous_phase": prev_phase.to_string(),
        "cycle": state.current_cycle,
        "total_cycles": state.total_cycles,
        "awaiting_focus": state.awaiting_focus,
        "auto_starting": auto_start && next_phase != Phase::Idle,
    });
    app.emit("phase_change", phase_payload).ok();

    if prev_phase == Phase::Working {
        app.emit("cycle_complete", serde_json::json!({
            "cycle": state.current_cycle,
            "total_cycles": state.total_cycles,
        })).ok();
    }

    if state.current_cycle >= state.total_cycles && next_phase == Phase::Idle {
        state.is_running = false;
        app.emit("timer_finished", serde_json::json!({
            "completed_cycles": state.current_cycle - 1,
        })).ok();
    }
}

fn get_setting_bool(app: &AppHandle, key: &str) -> bool {
    if let Some(db_mutex) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
        if let Ok(conn) = db_mutex.lock() {
            return crate::storage::settings::get_setting(&conn, key)
                .ok()
                .flatten()
                .map(|v| v == "true")
                // Default to false: if the DB is unavailable or the setting is
                // missing, don't fire sound/notifications the user may have
                // disabled.
                .unwrap_or(false);
        }
    }
    false
}

fn update_discord_on_phase(app: &AppHandle, phase: &Phase, duration_secs: u64) {
    if let Some(db_mutex) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
        if let Ok(conn) = db_mutex.lock() {
            let app_id = crate::storage::settings::get_setting(&conn, "discord_app_id")
                .ok().flatten().unwrap_or_default();
            let token = crate::secrets::get_secret("discord_token").unwrap_or_default();

            // Update Rich Presence
            if !app_id.is_empty() {
                if let Some(rpc_state) = app.try_state::<std::sync::Mutex<crate::discord::rpc::RpcManager>>() {
                    if let Ok(rpc) = rpc_state.lock() {
                        if let Some((state_str, details)) = crate::discord::presence::activity_for_phase(phase) {
                            let end_ts = chrono::Utc::now().timestamp() + (duration_secs as i64);
                            let _ = rpc.update_activity(state_str, details, Some(end_ts));
                        }
                    }
                }
            }

            // Update DND
            if !token.is_empty() {
                if let Some(dnd_state) = app.try_state::<std::sync::Mutex<crate::discord::dnd::DndManager>>() {
                    if let Ok(dnd) = dnd_state.lock() {
                        match phase {
                            Phase::ShortBreak | Phase::LongBreak | Phase::Idle => {
                                let _ = dnd.restore_status();
                            }
                            Phase::Working => {
                                let _ = dnd.set_dnd();
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}