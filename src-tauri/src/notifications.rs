use notify_rust::Notification;

pub fn send_notification(title: &str, body: &str) {
    let _ = Notification::new()
        .summary(title)
        .body(body)
        .appname("MyPomodoro")
        .show();
}

pub fn play_sound() {
    #[cfg(target_os = "linux")]
    {
        let sound_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("sounds/bell.wav")))
            .unwrap_or_else(|| std::path::PathBuf::from("sounds/bell.wav"));
        if sound_path.exists() {
            std::process::Command::new("aplay")
                .arg(&sound_path)
                .spawn()
                .ok();
        } else {
            std::process::Command::new("paplay")
                .arg("/usr/share/sounds/freedesktop/stereo/complete.oga")
                .spawn()
                .ok();
        }
    }
}