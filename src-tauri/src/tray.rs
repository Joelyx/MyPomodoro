use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager,
};
use std::sync::{Arc, Mutex};

/// Tracks whether the system tray was successfully created.
/// Used by the window close handler to decide whether to hide or quit.
pub struct TrayState(pub bool);

pub fn create_tray(app: &tauri::App) -> tauri::Result<()> {
    let start = MenuItem::with_id(app, "start", "Start", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause", true, None::<&str>)?;
    let skip = MenuItem::with_id(app, "skip", "Skip Phase", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&start, &pause, &skip, &show, &quit])?;

    TrayIconBuilder::with_id("main-tray")
        .tooltip("MyPomodoro")
        .icon(app.default_window_icon()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no window icon"))?
            .clone())
        .menu(&menu)
        .on_menu_event(move |app, event| {
            match event.id().as_ref() {
                "start" => {
                    let state = app.state::<Arc<Mutex<crate::timer::state::TimerState>>>();
                    // Recover from poison instead of panicking
                    let mut s = match state.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if s.phase == crate::timer::state::Phase::Idle {
                        // Load active profile
                        if let Some(db) = app.try_state::<std::sync::Mutex<rusqlite::Connection>>() {
                            if let Ok(conn) = db.lock() {
                                if let Ok(Some(profile)) = crate::storage::profiles::get_active_profile(&conn) {
                                    s.apply_profile(
                                        profile.work_minutes,
                                        profile.short_break_minutes,
                                        profile.long_break_minutes,
                                        profile.cycles_until_long_break,
                                        Some(profile.name),
                                    );
                                }
                            }
                        }
                        s.phase = crate::timer::state::Phase::Working;
                        s.current_cycle = 0;
                        s.phase_duration_secs = s.get_phase_duration(&s.phase);
                        s.seconds_left = s.phase_duration_secs as i64;
                    } else {
                        s.phase_duration_secs = s.seconds_left.max(0) as u64;
                    }
                    s.is_running = true;
                    s.start_instant = Some(std::time::Instant::now());
                    s.awaiting_focus = false;
                    drop(s);

                    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
                        crate::timer::notify(&wake);
                    }

                    // Emit so UI updates
                    app.emit("timer_state_changed", serde_json::json!({})).ok();
                    crate::tray::update_tray_icon(app, "Working");
                }
                "pause" => {
                    let state = app.state::<Arc<Mutex<crate::timer::state::TimerState>>>();
                    let mut s = match state.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    s.is_running = false;
                    drop(s);

                    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
                        crate::timer::notify(&wake);
                    }

                    app.emit("timer_state_changed", serde_json::json!({})).ok();
                }
                "skip" => {
                    let state = app.state::<Arc<Mutex<crate::timer::state::TimerState>>>();
                    let mut s = match state.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    let prev = s.advance_phase();
                    let next = s.phase.clone();
                    drop(s);

                    if let Some(wake) = app.try_state::<crate::timer::WakeSignal>() {
                        crate::timer::notify(&wake);
                    }

                    let payload = serde_json::json!({
                        "new_phase": next.to_string(),
                        "previous_phase": prev.to_string(),
                    });
                    app.emit("phase_change", payload).ok();
                    crate::tray::update_tray_icon(app, &next.to_string());
                }
                "show" => {
                    if let Some(window) = app.get_webview_window("main") {
                        window.show().ok();
                        window.set_focus().ok();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}

pub fn update_tray_icon(app: &tauri::AppHandle, phase: &str) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let tooltip = match phase {
            "Working" => "MyPomodoro - Trabajando",
            "ShortBreak" => "MyPomodoro - Descanso corto",
            "LongBreak" => "MyPomodoro - Descanso largo",
            _ => "MyPomodoro",
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}