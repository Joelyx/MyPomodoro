//! Tests for pure helpers and validators: no DB, no Tauri, no network.

use mypomodoro_lib::commands::validate_profile;
use mypomodoro_lib::discord::presence::activity_for_phase;
use mypomodoro_lib::secrets::{is_secret, SECRET_KEYS};
use mypomodoro_lib::storage::profiles::Profile;
use mypomodoro_lib::timer::state::{Phase, TimerState};

// ---- secrets::is_secret ----

#[test]
fn secrets_only_recognises_known_keys() {
    assert!(is_secret("discord_token"));
    assert!(!is_secret("discord_app_id"));
    assert!(!is_secret("theme"));
    assert!(!is_secret(""));
    assert!(!is_secret("DISCORD_TOKEN")); // case-sensitive on purpose
}

#[test]
fn secrets_constant_matches_helper() {
    for key in SECRET_KEYS {
        assert!(is_secret(key), "SECRET_KEYS contains {key} but is_secret says no");
    }
}

// ---- discord::presence::activity_for_phase ----

#[test]
fn presence_working_returns_some_with_non_empty_strings() {
    let (state, details) = activity_for_phase(&Phase::Working).unwrap();
    assert!(!state.is_empty());
    assert!(!details.is_empty());
}

#[test]
fn presence_short_and_long_break_have_distinct_state_labels() {
    // The state label distinguishes short from long; the details
    // ("En descanso") is intentionally shared. This guards against
    // accidental collapse of the two break types in the UI.
    let (s_state, _s_details) = activity_for_phase(&Phase::ShortBreak).unwrap();
    let (l_state, _l_details) = activity_for_phase(&Phase::LongBreak).unwrap();
    assert_ne!(s_state, l_state, "short and long break must have distinct state labels");
}

#[test]
fn presence_working_state_is_distinct_from_breaks() {
    let (w_state, _) = activity_for_phase(&Phase::Working).unwrap();
    let (s_state, _) = activity_for_phase(&Phase::ShortBreak).unwrap();
    let (l_state, _) = activity_for_phase(&Phase::LongBreak).unwrap();
    assert_ne!(w_state, s_state);
    assert_ne!(w_state, l_state);
}

#[test]
fn presence_idle_and_paused_return_none() {
    // Both Idle and Paused must NOT broadcast to Discord — Idle would
    // leak "user is away" without consent, Paused would flicker.
    assert!(activity_for_phase(&Phase::Idle).is_none());
    assert!(activity_for_phase(&Phase::Paused).is_none());
}

// ---- TimerState edge cases (extending the existing unit suite) ----

#[test]
fn apply_profile_replaces_all_durations() {
    let mut s = TimerState::default();
    s.apply_profile(45, 10, 25, 5, Some("Focus".into()));
    assert_eq!(s.work_secs, 45 * 60);
    assert_eq!(s.short_break_secs, 10 * 60);
    assert_eq!(s.long_break_secs, 25 * 60);
    assert_eq!(s.total_cycles, 5);
    assert_eq!(s.profile_name.as_deref(), Some("Focus"));
    // Durations resolved for each phase
    assert_eq!(s.get_phase_duration(&Phase::Working), 45 * 60);
    assert_eq!(s.get_phase_duration(&Phase::ShortBreak), 10 * 60);
    assert_eq!(s.get_phase_duration(&Phase::LongBreak), 25 * 60);
}

#[test]
fn next_phase_picks_long_break_at_cycle_threshold() {
    // The threshold check: current_cycle + 1 >= total_cycles → LongBreak
    let mut s = TimerState::default();
    s.apply_profile(25, 5, 15, 2, None);
    s.phase = Phase::Working;

    // cycle 0 of 2: 0+1=1 < 2 → ShortBreak
    s.current_cycle = 0;
    assert_eq!(s.next_phase(), Phase::ShortBreak);

    // cycle 1 of 2: 1+1=2 >= 2 → LongBreak
    s.current_cycle = 1;
    assert_eq!(s.next_phase(), Phase::LongBreak);
}

#[test]
fn advance_phase_advances_cycle_counter_only_for_work() {
    let mut s = TimerState::default();
    s.apply_profile(25, 5, 15, 4, None);
    s.phase = Phase::ShortBreak;
    s.current_cycle = 2;
    let prev = s.advance_phase();
    assert_eq!(prev, Phase::ShortBreak);
    assert_eq!(s.phase, Phase::Working);
    // Cycle counter must NOT increment on a non-work advance
    assert_eq!(s.current_cycle, 2);

    // Now from Working, cycle should bump
    s.current_cycle = 2;
    let prev = s.advance_phase();
    assert_eq!(prev, Phase::Working);
    assert_eq!(s.current_cycle, 3);
}

#[test]
fn get_phase_duration_for_unknown_phase_is_zero() {
    let s = TimerState::default();
    // Idle and Paused are not timed — they should never be ticking
    assert_eq!(s.get_phase_duration(&Phase::Idle), 0);
    assert_eq!(s.get_phase_duration(&Phase::Paused), 0);
}

// ---- validate_profile (extracted from commands.rs) ----

fn make_profile(name: &str, work: i64, short: i64, long: i64, cycles: i64) -> Profile {
    Profile {
        id: None,
        name: name.into(),
        work_minutes: work,
        short_break_minutes: short,
        long_break_minutes: long,
        cycles_until_long_break: cycles,
        is_predefined: false,
        is_active: false,
    }
}

#[test]
fn validate_profile_accepts_normal_input_and_trims_whitespace() {
    let p = make_profile("  Focus  ", 25, 5, 15, 4);
    let trimmed = validate_profile(&p).expect("valid profile");
    assert_eq!(trimmed, "Focus");
}

#[test]
fn validate_profile_rejects_empty_name() {
    let p = make_profile("   ", 25, 5, 15, 4);
    assert!(validate_profile(&p).is_err());
}

#[test]
fn validate_profile_rejects_overlong_name() {
    let p = make_profile(&"x".repeat(65), 25, 5, 15, 4);
    let err = validate_profile(&p).expect_err("should reject");
    assert!(err.contains("64"));
}

#[test]
fn validate_profile_rejects_out_of_range_durations() {
    // work too short / too long
    assert!(validate_profile(&make_profile("P", 0, 5, 15, 4)).is_err());
    assert!(validate_profile(&make_profile("P", 241, 5, 15, 4)).is_err());
    // short break out of range
    assert!(validate_profile(&make_profile("P", 25, 0, 15, 4)).is_err());
    assert!(validate_profile(&make_profile("P", 25, 61, 15, 4)).is_err());
    // long break out of range
    assert!(validate_profile(&make_profile("P", 25, 5, 0, 4)).is_err());
    assert!(validate_profile(&make_profile("P", 25, 5, 121, 4)).is_err());
    // cycles out of range
    assert!(validate_profile(&make_profile("P", 25, 5, 15, 0)).is_err());
    assert!(validate_profile(&make_profile("P", 25, 5, 15, 21)).is_err());
}

#[test]
fn validate_profile_accepts_boundary_values() {
    // Edge values that should be allowed
    validate_profile(&make_profile("P", 1, 1, 1, 1)).expect("min");
    validate_profile(&make_profile("P", 240, 60, 120, 20)).expect("max");
}
