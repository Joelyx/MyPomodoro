use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

pub fn create_tray(app: &tauri::App) -> tauri::Result<()> {
    let start = MenuItem::with_id(app, "start", "Start", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause", true, None::<&str>)?;
    let skip = MenuItem::with_id(app, "skip", "Skip Phase", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&start, &pause, &skip, &show, &quit])?;

    TrayIconBuilder::with_id("main-tray")
        .tooltip("MyPomodoro")
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(move |app, event| {
            match event.id().as_ref() {
                "start" => {
                    let state = app.state::<std::sync::Mutex<crate::timer::state::TimerState>>();
                    let mut s = state.lock().unwrap();
                    s.is_running = true;
                    s.phase = crate::timer::state::Phase::Working;
                    s.start_instant = Some(std::time::Instant::now());
                }
                "pause" => {
                    let state = app.state::<std::sync::Mutex<crate::timer::state::TimerState>>();
                    let mut s = state.lock().unwrap();
                    s.is_running = false;
                }
                "skip" => {
                    let state = app.state::<std::sync::Mutex<crate::timer::state::TimerState>>();
                    let mut s = state.lock().unwrap();
                    let next = s.next_phase();
                    s.phase = next.clone();
                    s.phase_duration_secs = s.get_phase_duration(&next);
                    s.start_instant = Some(std::time::Instant::now());
                    s.seconds_left = s.phase_duration_secs as i64;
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