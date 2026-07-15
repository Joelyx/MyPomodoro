use std::time::Instant;
use serde::{Serialize, Deserialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Phase {
    Idle,
    Working,
    ShortBreak,
    LongBreak,
    Paused,
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Explicit Display so renaming a variant is a compile error at the
        // event-emission sites, not a silent frontend breakage.
        let s = match self {
            Phase::Idle => "Idle",
            Phase::Working => "Working",
            Phase::ShortBreak => "ShortBreak",
            Phase::LongBreak => "LongBreak",
            Phase::Paused => "Paused",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimerState {
    pub phase: Phase,
    pub is_running: bool,
    pub seconds_left: i64,
    pub phase_duration_secs: u64,
    pub current_cycle: i64,
    pub total_cycles: i64,
    #[serde(skip)]
    pub start_instant: Option<Instant>,
    pub work_secs: u64,
    pub short_break_secs: u64,
    pub long_break_secs: u64,
    pub label: Option<String>,
    pub profile_name: Option<String>,
    pub awaiting_focus: bool,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            is_running: false,
            seconds_left: 0,
            phase_duration_secs: 0,
            current_cycle: 0,
            total_cycles: 4,
            start_instant: None,
            work_secs: 25 * 60,
            short_break_secs: 5 * 60,
            long_break_secs: 15 * 60,
            label: None,
            profile_name: None,
            awaiting_focus: false,
        }
    }
}

impl TimerState {
    pub fn next_phase(&self) -> Phase {
        match self.phase {
            Phase::Idle | Phase::Paused => Phase::Working,
            Phase::Working => {
                if self.current_cycle + 1 >= self.total_cycles {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak => Phase::Working,
            Phase::LongBreak => Phase::Idle,
        }
    }

    pub fn get_phase_duration(&self, phase: &Phase) -> u64 {
        match phase {
            Phase::Working => self.work_secs,
            Phase::ShortBreak => self.short_break_secs,
            Phase::LongBreak => self.long_break_secs,
            Phase::Idle => 0,
            Phase::Paused => 0,
        }
    }

    /// Move to the next phase in one place, incrementing the cycle counter
    /// when leaving a Working phase. Returns the previous phase so callers
    /// can decide whether to persist a session / fire events.
    pub fn advance_phase(&mut self) -> Phase {
        let prev = self.phase.clone();
        let next = self.next_phase();
        if prev == Phase::Working {
            self.current_cycle += 1;
        }
        self.phase = next.clone();
        self.phase_duration_secs = self.get_phase_duration(&next);
        self.start_instant = Some(Instant::now());
        self.seconds_left = self.phase_duration_secs as i64;
        prev
    }

    /// Apply a profile's durations/cycles in one place. Used by both the
    /// start_timer command and the tray "start" handler.
    pub fn apply_profile(&mut self, work_minutes: i64, short_break_minutes: i64, long_break_minutes: i64, cycles: i64, name: Option<String>) {
        self.work_secs = (work_minutes.max(0) as u64) * 60;
        self.short_break_secs = (short_break_minutes.max(0) as u64) * 60;
        self.long_break_secs = (long_break_minutes.max(0) as u64) * 60;
        self.total_cycles = cycles.max(1);
        self.profile_name = name;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let state = TimerState::default();
        assert_eq!(state.phase, Phase::Idle);
        assert!(!state.is_running);
        assert_eq!(state.work_secs, 25 * 60);
        assert_eq!(state.short_break_secs, 5 * 60);
        assert_eq!(state.long_break_secs, 15 * 60);
        assert_eq!(state.total_cycles, 4);
    }

    #[test]
    fn test_next_phase_from_idle() {
        let state = TimerState::default();
        assert_eq!(state.next_phase(), Phase::Working);
    }

    #[test]
    fn test_next_phase_working_to_short_break() {
        let mut state = TimerState::default();
        state.phase = Phase::Working;
        state.current_cycle = 0;
        state.total_cycles = 4;
        assert_eq!(state.next_phase(), Phase::ShortBreak);
    }

    #[test]
    fn test_next_phase_working_to_long_break() {
        let mut state = TimerState::default();
        state.phase = Phase::Working;
        state.current_cycle = 3;
        state.total_cycles = 4;
        assert_eq!(state.next_phase(), Phase::LongBreak);
    }

    #[test]
    fn test_next_phase_short_break_to_working() {
        let mut state = TimerState::default();
        state.phase = Phase::ShortBreak;
        assert_eq!(state.next_phase(), Phase::Working);
    }

    #[test]
    fn test_next_phase_long_break_to_idle() {
        let mut state = TimerState::default();
        state.phase = Phase::LongBreak;
        assert_eq!(state.next_phase(), Phase::Idle);
    }

    #[test]
    fn test_get_phase_duration() {
        let state = TimerState::default();
        assert_eq!(state.get_phase_duration(&Phase::Working), 25 * 60);
        assert_eq!(state.get_phase_duration(&Phase::ShortBreak), 5 * 60);
        assert_eq!(state.get_phase_duration(&Phase::LongBreak), 15 * 60);
        assert_eq!(state.get_phase_duration(&Phase::Idle), 0);
    }
}