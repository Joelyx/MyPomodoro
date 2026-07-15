pub mod state;

use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use state::{TimerState, Phase};

/// Wake signal shared between the timer thread and state mutators.
/// The thread waits on this condvar instead of busy-polling every second.
pub type WakeSignal = Arc<(Mutex<bool>, Condvar)>;

pub fn new_wake_signal() -> WakeSignal {
    Arc::new((Mutex::new(false), Condvar::new()))
}

pub fn start_timer_thread(app: AppHandle, state: Arc<Mutex<TimerState>>, wake: WakeSignal) {
    thread::spawn(move || {
        loop {
            // Block until somebody wakes us (start/skip/phase change).
            // This replaces the previous 1-second busy-wait when the timer
            // is idle.
            {
                let (lock, cvar) = &*wake;
                let mut notified = lock.lock().unwrap();
                while !*notified {
                    notified = cvar.wait(notified).unwrap();
                }
                *notified = false;
            }

            // Tick loop: keep running while is_running, with a 1s timeout
            // so the phase-complete check still fires even if no one
            // notifies us.
            loop {
                let (lock, cvar) = &*wake;
                let notified = lock.lock().unwrap();
                let _ = cvar.wait_timeout(notified, Duration::from_secs(1)).unwrap();

                // Recover from poison so a panic in one lock holder
                // doesn't permanently kill the timer thread.
                let mut s = match state.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                if !s.is_running {
                    break;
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
                drop(s);
                app.emit("timer_tick", payload).ok();

                let s = match state.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                if remaining == 0 {
                    drop(s);
                    handle_phase_complete(&app, &state);
                } else {
                    drop(s);
                }
            }
        }
    });
}

/// Notify the timer thread to wake up. Cheap, non-blocking.
pub fn notify(wake: &WakeSignal) {
    let (lock, cvar) = &**wake;
    if let Ok(mut notified) = lock.lock() {
        *notified = true;
        cvar.notify_all();
    }
}

fn handle_phase_complete(app: &AppHandle, state: &Arc<Mutex<TimerState>>) {
    // Take the lock once, snapshot what we need, mutate, then drop.
    // Inside we re-lock in a few places (DB, settings) so we keep this
    // lock brief.
    let mut s = match state.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let prev_phase = s.phase.clone();

    // Save completed work session to DB
    if prev_phase == Phase::Working {
        if let Some(db_mutex) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
            if let Ok(conn) = db_mutex.lock() {
                let now = chrono::Utc::now();
                let elapsed_secs = s.start_instant
                    .map(|inst| inst.elapsed().as_secs())
                    .unwrap_or(s.phase_duration_secs);
                let actual_duration = elapsed_secs.min(s.phase_duration_secs);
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
                    label: s.label.clone(),
                    profile_name: s.profile_name.clone(),
                };
                let _ = crate::storage::sessions::insert_session(&conn, &session);
            }
        }
    }

    let next_phase = s.next_phase();
    s.phase = next_phase.clone();
    s.phase_duration_secs = s.get_phase_duration(&next_phase);
    s.seconds_left = s.phase_duration_secs as i64;

    if prev_phase == Phase::Working {
        s.current_cycle += 1;
    }

    // Auto-start next phase if the user has opted in, otherwise wait for
    // them to bring the window into focus.
    let auto_start = get_setting_bool(app, "auto_start_next_phase");
    if next_phase == Phase::Idle {
        s.is_running = false;
        s.start_instant = None;
        s.awaiting_focus = false;
    } else if auto_start {
        s.is_running = true;
        s.start_instant = Some(Instant::now());
        s.awaiting_focus = false;
    } else {
        s.is_running = false;
        s.start_instant = None;
        s.awaiting_focus = true;
    }

    let phase_duration = s.phase_duration_secs;
    let current_cycle = s.current_cycle;
    let total_cycles = s.total_cycles;
    let awaiting_focus = s.awaiting_focus;
    drop(s);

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
    update_discord_on_phase(app, &next_phase, phase_duration);

    // Update tray icon
    crate::tray::update_tray_icon(app, &next_phase.to_string());

    // Emit events
    let phase_payload = serde_json::json!({
        "new_phase": next_phase.to_string(),
        "previous_phase": prev_phase.to_string(),
        "cycle": current_cycle,
        "total_cycles": total_cycles,
        "awaiting_focus": awaiting_focus,
        "auto_starting": auto_start && next_phase != Phase::Idle,
    });
    app.emit("phase_change", phase_payload).ok();

    if prev_phase == Phase::Working {
        app.emit("cycle_complete", serde_json::json!({
            "cycle": current_cycle,
            "total_cycles": total_cycles,
        })).ok();
    }

    if current_cycle >= total_cycles && next_phase == Phase::Idle {
        let mut s = match state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        s.is_running = false;
        drop(s);
        app.emit("timer_finished", serde_json::json!({
            "completed_cycles": current_cycle - 1,
        })).ok();
    }

    // Wake the timer thread so it picks up the new state immediately
    // instead of waiting up to 1s on the next tick.
    if let Some(wake) = app.try_state::<WakeSignal>() {
        notify(&wake);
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