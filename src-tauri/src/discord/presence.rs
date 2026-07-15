//! Single source of truth for the Discord rich-presence copy used by
//! start_timer, skip_phase, and the phase-update tick. Centralised so
//! translations or copy tweaks only need to be made here.

use crate::timer::state::Phase;

/// Returns (state, details) for the given phase, or None if no presence
/// should be shown (Idle, Paused).
pub fn activity_for_phase(phase: &Phase) -> Option<(&'static str, &'static str)> {
    match phase {
        Phase::Working => Some(("Trabajando", "Pomodoro en curso")),
        Phase::ShortBreak => Some(("Descanso corto", "En descanso")),
        Phase::LongBreak => Some(("Descanso largo", "En descanso")),
        Phase::Idle | Phase::Paused => None,
    }
}
