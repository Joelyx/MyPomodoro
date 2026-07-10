const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

let timerState = {
    seconds_left: 0,
    total_seconds: 0,
    phase: 'Idle',
    cycle: 0,
    total_cycles: 4,
};

const timerText = document.getElementById('timer-text');
const phaseLabel = document.getElementById('phase-label');
const progressFill = document.querySelector('.progress-ring-fill');
const cycleDots = document.getElementById('cycle-dots');
const profileBadge = document.getElementById('profile-badge');
const labelInput = document.getElementById('label-input');
const btnStart = document.getElementById('btn-start');
const btnPause = document.getElementById('btn-pause');
const btnSkip = document.getElementById('btn-skip');
const btnStop = document.getElementById('btn-stop');

const RING_CIRCUMFERENCE = 2 * Math.PI * 130;

function formatTime(seconds) {
    const mins = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

function updateTimerDisplay(payload) {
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
    } else if (state === 'idle') {
        btnStart.disabled = false;
        btnStart.textContent = 'Iniciar';
        btnPause.disabled = true;
        btnSkip.disabled = true;
        btnStop.disabled = true;
    }
}

btnStart.addEventListener('click', async () => {
    const label = labelInput.value.trim() || null;
    await invoke('start_timer', { label });
    setControlsState('running');
});

btnPause.addEventListener('click', async () => {
    await invoke('pause_timer');
    setControlsState('paused');
});

btnSkip.addEventListener('click', async () => {
    await invoke('skip_phase');
});

btnStop.addEventListener('click', async () => {
    await invoke('stop_timer');
    setControlsState('idle');
    timerText.textContent = '25:00';
    phaseLabel.textContent = 'Listo';
    progressFill.style.strokeDashoffset = RING_CIRCUMFERENCE;
});

listen('timer_tick', (event) => {
    timerState = event.payload;
    updateTimerDisplay(event.payload);
});

listen('phase_change', (event) => {
    console.log('Phase changed:', event.payload);
});

listen('cycle_complete', (event) => {
    console.log(`Ciclo ${event.payload.cycle}/${event.payload.total_cycles} completado`);
});

listen('timer_finished', (event) => {
    setControlsState('idle');
    timerText.textContent = '25:00';
    phaseLabel.textContent = 'Completado!';
    progressFill.style.strokeDashoffset = RING_CIRCUMFERENCE;
});

async function loadActiveProfile() {
    const profile = await invoke('get_active_profile');
    if (profile) {
        profileBadge.textContent = profile.name;
        timerText.textContent = formatTime(profile.work_minutes * 60);
        timerState.total_seconds = profile.work_minutes * 60;
        timerState.total_cycles = profile.cycles_until_long_break;
    }
}

document.addEventListener('DOMContentLoaded', loadActiveProfile);

window.timerState = timerState;
window.loadActiveProfile = loadActiveProfile;