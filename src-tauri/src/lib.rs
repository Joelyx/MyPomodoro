pub mod storage;
pub mod timer;
pub mod discord;
pub mod tray;
pub mod notifications;
pub mod commands;
pub mod secrets;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize SQLite database
            let app_data_dir = app.path().app_data_dir().expect("failed to get app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");
            let db_path = app_data_dir.join("mypomodoro.db");
            let db = storage::init_database(&db_path).expect("failed to init database");
            app.manage(std::sync::Mutex::new(db));

            // Initialize timer state
            let timer_state = std::sync::Arc::new(std::sync::Mutex::new(
                timer::state::TimerState::default()
            ));
            app.manage(timer_state.clone());

            // Wake signal so the timer thread doesn't busy-poll every second
            let wake = timer::new_wake_signal();
            app.manage(wake.clone());

            // Start timer thread
            timer::start_timer_thread(app.handle().clone(), timer_state, wake);

            // Initialize tray (skip on systems without tray support)
            let tray_created = tray::create_tray(app).is_ok();
            if !tray_created {
                eprintln!("[tray] Failed to create tray; app will quit on close");
            }
            app.manage(tray::TrayState(tray_created));

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Read minimize_to_tray setting and tray state
                let tray_state: tauri::State<tray::TrayState> = window.state();
                let minimize_to_tray = window
                    .app_handle()
                    .try_state::<std::sync::Mutex<rusqlite::Connection>>()
                    .and_then(|db| {
                        let conn = db.lock().ok()?;
                        storage::settings::get_setting(&conn, "minimize_to_tray")
                            .ok()
                            .flatten()
                    })
                    .map(|v| v == "true")
                    .unwrap_or(false);

                if tray_state.0 && minimize_to_tray {
                    window.hide().ok();
                    api.prevent_close();
                }
                // else: allow normal close (app exits)
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_timer,
            commands::pause_timer,
            commands::skip_phase,
            commands::stop_timer,
            commands::get_timer_state,
            commands::acknowledge_phase,
            commands::get_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::set_active_profile,
            commands::get_active_profile,
            commands::get_stats,
            commands::get_sessions,
            commands::export_csv,
            commands::get_settings,
            commands::update_setting,
            commands::test_discord_rpc,
            commands::test_discord_dnd,
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("[fatal] Tauri run failed: {:?}", e);
            std::process::exit(1);
        });
}