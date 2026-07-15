let timerState = {
    seconds_left: 0,
    total_seconds: 0,
    phase: 'Idle',
    cycle: 0,
    total_cycles: 4,
};

const RING_CIRCUMFERENCE = 2 * Math.PI * 130;

// --- Alert system: persistent sound + title flash until user returns ---
let audioCtx = null;
let alertIntervalId = null;
let originalTitle = null;
let titleFlashActive = false;
let awaitingFocus = false;

function playBellSound() {
    if (!audioCtx) {
        audioCtx = new (window.AudioContext || window.webkitAudioContext)();
    }
    if (audioCtx.state === 'suspended') {
        audioCtx.resume();
    }

    const now = audioCtx.currentTime;
    // Pleasant 3-tone descending bell: A5, E5, A4
    const frequencies = [880, 660, 440];
    frequencies.forEach((freq, i) => {
        const osc = audioCtx.createOscillator();
        const gain = audioCtx.createGain();
        osc.type = 'sine';
        osc.frequency.value = freq;
        const startTime = now + i * 0.15;
        gain.gain.setValueAtTime(0, startTime);
        gain.gain.linearRampToValueAtTime(0.3, startTime + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.001, startTime + 1.5);
        osc.connect(gain);
        gain.connect(audioCtx.destination);
        osc.start(startTime);
        osc.stop(startTime + 1.5);
    });
}

// Cap the alert loop so an absent user doesn't get pinged forever.
const MAX_ALERT_REPEATS = 6; // 6 × 10s = 1 minute of audio cues
let alertRepeatCount = 0;

// "Today" summary shown under the timer.
async function refreshTodaySummary() {
    try {
        const today = new Date().toISOString().split('T')[0];
        const stats = await window.tauriInvoke('get_stats', {
            from: today + 'T00:00:00',
            to: today + 'T23:59:59',
        });
        const count = stats.completed_pomodoros || 0;
        const totalMin = Math.round((stats.total_focus_seconds || 0) / 60);
        const h = Math.floor(totalMin / 60);
        const m = totalMin % 60;
        document.getElementById('today-count').textContent = count;
        document.getElementById('today-focus').textContent = `${h}h ${m}m`;
    } catch (e) {
        console.error('[timer] today summary failed:', e);
    }
}
window.refreshTodaySummary = refreshTodaySummary;

function startAlertLoop() {
    playBellSound();
    alertRepeatCount = 0;
    alertIntervalId = setInterval(() => {
        alertRepeatCount += 1;
        if (alertRepeatCount >= MAX_ALERT_REPEATS) {
            stopAlertLoop();
            return;
        }
        playBellSound();
    }, 10000);

    originalTitle = document.title;
    titleFlashActive = true;
    flashTitle();
}

function stopAlertLoop() {
    if (alertIntervalId) {
        clearInterval(alertIntervalId);
        alertIntervalId = null;
    }
    if (originalTitle) {
        document.title = originalTitle;
        originalTitle = null;
    }
    titleFlashActive = false;
}

function flashTitle() {
    if (!titleFlashActive) return;
    if (document.title === originalTitle) {
        document.title = '\u2668 Tiempo terminado! \u2668';
    } else {
        document.title = originalTitle;
    }
    setTimeout(flashTitle, 800);
}

// When window regains focus, acknowledge phase and start next
function handleFocusReturn() {
    if (!awaitingFocus) return;
    awaitingFocus = false;
    stopAlertLoop();
    window.tauriInvoke('acknowledge_phase').then(() => {
        setControlsState('running');
    }).catch(e => console.error('[timer] acknowledge_phase failed:', e));
}

// --- Timer display ---
function formatTime(seconds) {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

function updateTimerDisplay(payload) {
    const timerText = document.getElementById('timer-text');
    const phaseLabel = document.getElementById('phase-label');
    const progressFill = document.querySelector('.progress-ring-fill');
    const cycleDots = document.getElementById('cycle-dots');

    timerText.textContent = formatTime(payload.seconds_left);
    const progress = payload.total_seconds > 0 ? payload.seconds_left / payload.total_seconds : 0;
    const offset = RING_CIRCUMFERENCE * (1 - progress);
    progressFill.style.strokeDashoffset = offset;

    const phaseMap = {
        'Working': 'Trabajo',
        'ShortBreak': 'Descanso corto',
        'LongBreak': 'Descanso largo',
        'Idle': 'Listo',
        'Paused': 'Pausado',
    };
    phaseLabel.textContent = phaseMap[payload.phase] || payload.phase;

    // Mirror the time into the window title for taskbar / window-switcher
    // awareness, but only when the title isn't being flashed by the
    // alert loop.
    if (!titleFlashActive) {
        const shortPhase = (phaseMap[payload.phase] || payload.phase).split(' ')[0];
        document.title = payload.seconds_left > 0
            ? `${formatTime(payload.seconds_left)} — ${shortPhase} · MyPomodoro`
            : 'MyPomodoro';
    }

    const timerDisplay = document.querySelector('.timer-display');
    if (payload.phase === 'Working') {
        timerDisplay.classList.remove('phase-break');
    } else if (payload.phase === 'ShortBreak' || payload.phase === 'LongBreak') {
        timerDisplay.classList.add('phase-break');
    }

    cycleDots.innerHTML = '';
    for (let i = 0; i < payload.total_cycles; i++) {
        const dot = document.createElement('div');
        dot.className = 'cycle-dot';
        if (i < payload.cycle) {
            dot.classList.add('completed');
        }
        cycleDots.appendChild(dot);
    }
}

function setControlsState(state) {
    const btnStart = document.getElementById('btn-start');
    const btnPause = document.getElementById('btn-pause');
    const btnSkip = document.getElementById('btn-skip');
    const btnStop = document.getElementById('btn-stop');

    if (state === 'running') {
        btnStart.disabled = true;
        btnPause.disabled = false;
        btnSkip.disabled = false;
        btnStop.disabled = false;
    } else if (state === 'paused') {
        btnStart.disabled = false;
        btnStart.textContent = 'Reanudar';
        btnPause.disabled = true;
        btnSkip.disabled = false;
        btnStop.disabled = false;
    } else if (state === 'awaiting') {
        btnStart.disabled = true;
        btnPause.disabled = true;
        btnSkip.disabled = true;
        btnStop.disabled = false;
    } else if (state === 'idle') {
        btnStart.disabled = false;
        btnStart.textContent = 'Iniciar';
        btnPause.disabled = true;
        btnSkip.disabled = true;
        btnStop.disabled = true;
    }
}

document.addEventListener('DOMContentLoaded', () => {
    const btnStart = document.getElementById('btn-start');
    const btnPause = document.getElementById('btn-pause');
    const btnSkip = document.getElementById('btn-skip');
    const btnStop = document.getElementById('btn-stop');
    const labelInput = document.getElementById('label-input');
    const timerText = document.getElementById('timer-text');
    const phaseLabel = document.getElementById('phase-label');
    const progressFill = document.querySelector('.progress-ring-fill');

    btnStart.addEventListener('click', async () => {
        const label = labelInput.value.trim() || null;
        try {
            awaitingFocus = false;
            stopAlertLoop();
            await window.tauriInvoke('start_timer', { label });
            setControlsState('running');
            const state = await window.tauriInvoke('get_timer_state');
            const phaseMap = {
                'Working': 'Trabajo',
                'ShortBreak': 'Descanso corto',
                'LongBreak': 'Descanso largo',
                'Idle': 'Listo',
                'Paused': 'Pausado',
            };
            phaseLabel.textContent = phaseMap[state.phase] || state.phase;
        } catch (e) {
            console.error('[timer] start_timer failed:', e);
            alert('Error al iniciar timer: ' + e);
        }
    });

    btnPause.addEventListener('click', async () => {
        try {
            await window.tauriInvoke('pause_timer');
            setControlsState('paused');
            phaseLabel.textContent = 'Pausado';
        } catch (e) {
            console.error('[timer] pause_timer failed:', e);
        }
    });

    btnSkip.addEventListener('click', async () => {
        try {
            awaitingFocus = false;
            stopAlertLoop();
            await window.tauriInvoke('skip_phase');
            const state = await window.tauriInvoke('get_timer_state');
            updateTimerDisplay({
                seconds_left: state.seconds_left,
                total_seconds: state.phase_duration_secs,
                phase: state.phase,
                cycle: state.current_cycle,
                total_cycles: state.total_cycles,
            });
            setControlsState('running');
        } catch (e) {
            console.error('[timer] skip_phase failed:', e);
        }
    });

    btnStop.addEventListener('click', async () => {
        try {
            awaitingFocus = false;
            stopAlertLoop();
            await window.tauriInvoke('stop_timer');
            setControlsState('idle');
            timerText.textContent = '25:00';
            phaseLabel.textContent = 'Listo';
            progressFill.style.strokeDashoffset = RING_CIRCUMFERENCE;
        } catch (e) {
            console.error('[timer] stop_timer failed:', e);
        }
    });

    // Listen for timer events
    window.tauriListen('timer_tick', (event) => {
        timerState = event.payload;
        updateTimerDisplay(event.payload);
    }).catch(e => console.error('[timer] listen timer_tick failed:', e));

    window.tauriListen('phase_change', async (event) => {
        console.log('Phase changed:', event.payload);
        const payload = event.payload;
        try {
            const state = await window.tauriInvoke('get_timer_state');
            updateTimerDisplay({
                seconds_left: state.seconds_left,
                total_seconds: state.phase_duration_secs,
                phase: state.phase,
                cycle: state.current_cycle,
                total_cycles: state.total_cycles,
            });
        } catch (e) {
            console.error('[timer] phase_change state fetch failed:', e);
        }

        if (payload.awaiting_focus && !payload.auto_starting) {
            awaitingFocus = true;
            startAlertLoop();
            setControlsState('awaiting');
        } else if (payload.auto_starting) {
            setControlsState('running');
        }

        if (payload.new_phase === 'Idle') {
            setControlsState('idle');
        }
    }).catch(e => console.error('[timer] listen phase_change failed:', e));

    window.tauriListen('timer_state_changed', async () => {
        // Tray menu start/pause changed state — re-fetch and refresh UI
        try {
            const state = await window.tauriInvoke('get_timer_state');
            updateTimerDisplay({
                seconds_left: state.seconds_left,
                total_seconds: state.phase_duration_secs,
                phase: state.phase,
                cycle: state.current_cycle,
                total_cycles: state.total_cycles,
            });
            setControlsState(state.is_running ? 'running' : (state.phase === 'Idle' ? 'idle' : 'paused'));
        } catch (e) {
            console.error('[timer] timer_state_changed fetch failed:', e);
        }
    }).catch(e => console.error('[timer] listen timer_state_changed failed:', e));

    // Backend asks us to play the phase-done chime; uses Web Audio so it
    // works on every platform (Linux, macOS, Windows).
    window.tauriListen('play_sound', () => {
        playBellSound();
    }).catch(e => console.error('[timer] listen play_sound failed:', e));

    window.tauriListen('cycle_complete', () => {
        // A work session just completed — refresh the today summary.
        refreshTodaySummary();
    }).catch(e => console.error('[timer] listen cycle_complete for summary failed:', e));

    // Initial load
    refreshTodaySummary();

    window.tauriListen('cycle_complete', (event) => {
        console.log(`Ciclo ${event.payload.cycle}/${event.payload.total_cycles} completado`);
    }).catch(e => console.error('[timer] listen cycle_complete failed:', e));

    window.tauriListen('timer_finished', (event) => {
        awaitingFocus = false;
        stopAlertLoop();
        setControlsState('idle');
        const completed = event.payload?.completed_cycles || 0;
        timerText.textContent = '25:00';
        phaseLabel.textContent = `Completado! ${completed} pomodoros`;
        progressFill.style.strokeDashoffset = RING_CIRCUMFERENCE;
        loadActiveProfile();
    }).catch(e => console.error('[timer] listen timer_finished failed:', e));

    // Focus detection: when user returns to the app, acknowledge phase
    document.addEventListener('visibilitychange', () => {
        if (!document.hidden) {
            handleFocusReturn();
        }
    });
    window.addEventListener('focus', handleFocusReturn);

    // Load active profile on startup
    loadActiveProfile();
});

async function loadActiveProfile() {
    try {
        const profile = await window.tauriInvoke('get_active_profile');
        if (profile) {
            const profileBadge = document.getElementById('profile-badge');
            const timerText = document.getElementById('timer-text');
            profileBadge.textContent = profile.name;
            timerText.textContent = formatTime(profile.work_minutes * 60);
            timerState.total_seconds = profile.work_minutes * 60;
            timerState.total_cycles = profile.cycles_until_long_break;
        }
    } catch (e) {
        console.error('[timer] loadActiveProfile failed:', e);
    }
}

window.timerState = timerState;
window.loadActiveProfile = loadActiveProfile;
