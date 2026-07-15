let chartByDay = null;
let chartByLabel = null;
let chartLoadPromise = null;

// Chart.js is ~200KB and only needed for the stats view. Load it the
// first time refreshStats runs, then reuse the promise.
function ensureChartJsLoaded() {
    if (typeof window.Chart !== 'undefined') return Promise.resolve();
    if (chartLoadPromise) return chartLoadPromise;
    chartLoadPromise = new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = 'js/chart.umd.min.js';
        script.onload = () => resolve();
        script.onerror = () => reject(new Error('Failed to load Chart.js'));
        document.head.appendChild(script);
    });
    return chartLoadPromise;
}

async function loadStats() {
    const today = new Date();
    const thirtyDaysAgo = new Date();
    thirtyDaysAgo.setDate(today.getDate() - 30);

    const from = thirtyDaysAgo.toISOString().split('T')[0] + 'T00:00:00';
    const to = today.toISOString().split('T')[0] + 'T23:59:59';

    document.getElementById('stats-from').value = thirtyDaysAgo.toISOString().split('T')[0];
    document.getElementById('stats-to').value = today.toISOString().split('T')[0];

    await refreshStats(from, to);
}

async function refreshStats(from, to) {
    if (!from) {
        from = document.getElementById('stats-from').value + 'T00:00:00';
        to = document.getElementById('stats-to').value + 'T23:59:59';
    }

    try {
        await ensureChartJsLoaded();
    } catch (e) {
        console.error('[stats] Chart.js load failed:', e);
        return;
    }

    try {
        const stats = await window.tauriInvoke('get_stats', { from, to });

        document.getElementById('stat-pomodoros').textContent = stats.completed_pomodoros;
        const hours = (stats.total_focus_seconds / 3600).toFixed(1);
        document.getElementById('stat-focus-time').textContent = `${hours}h`;

        const days = Object.keys(stats.by_day).sort();
        let streak = 0;
        const todayStr = new Date().toISOString().split('T')[0];
        let checkDay = todayStr;
        for (let i = 0; i < days.length; i++) {
            if (stats.by_day[checkDay] && stats.by_day[checkDay] > 0) {
                streak++;
                const d = new Date(checkDay);
                d.setDate(d.getDate() - 1);
                checkDay = d.toISOString().split('T')[0];
            } else {
                break;
            }
        }
        document.getElementById('stat-streak').textContent = streak;

        const dayLabels = Object.keys(stats.by_day).sort();
        const dayData = dayLabels.map(d => stats.by_day[d]);

        if (chartByDay) chartByDay.destroy();
        chartByDay = new Chart(document.getElementById('chart-by-day'), {
            type: 'bar',
            data: {
                labels: dayLabels.map(d => d.split('-').slice(1).join('/')),
                datasets: [{
                    label: 'Pomodoros',
                    data: dayData,
                    backgroundColor: '#e94560',
                }]
            },
            options: {
                responsive: true,
                plugins: { legend: { display: false } },
                scales: {
                    y: { beginAtZero: true, ticks: { precision: 0 } }
                }
            }
        });

        const labelLabels = Object.keys(stats.by_label);
        const labelData = labelLabels.map(l => (stats.by_label[l] / 3600).toFixed(1));

        if (chartByLabel) chartByLabel.destroy();
        chartByLabel = new Chart(document.getElementById('chart-by-label'), {
            type: 'pie',
            data: {
                labels: labelLabels,
                datasets: [{
                    data: labelData,
                    backgroundColor: ['#e94560', '#4ecca3', '#f0a500', '#7b2cbf', '#3a86ff', '#ff006e'],
                }]
            },
            options: {
                responsive: true,
                plugins: { legend: { position: 'bottom' } }
            }
        });

        await renderSessionsList(from, to);
    } catch (e) {
        console.error('[stats] refreshStats failed:', e);
    }
}

async function renderSessionsList(from, to) {
    const container = document.getElementById('sessions-list');
    if (!container) return;
    try {
        const sessions = await window.tauriInvoke('get_sessions', { from, to });
        if (!sessions || sessions.length === 0) {
            container.innerHTML = '<div class="sessions-empty">No hay sesiones en este rango.</div>';
            return;
        }
        container.innerHTML = '';
        for (const s of sessions) {
            const row = document.createElement('div');
            row.className = 'session-row';
            const date = s.start_time.split('T')[0];
            const time = s.start_time.split('T')[1]?.slice(0, 5) || '';
            const mins = Math.round(s.duration_seconds / 60);
            const label = s.label || s.profile_name || '—';
            row.innerHTML = ''; // safety; build via textContent
            const dateEl = document.createElement('span');
            dateEl.className = 'session-date';
            dateEl.textContent = date;
            const timeEl = document.createElement('span');
            timeEl.className = 'session-time';
            timeEl.textContent = time;
            const labelEl = document.createElement('span');
            labelEl.className = 'session-label';
            labelEl.textContent = label;
            const durEl = document.createElement('span');
            durEl.className = 'session-dur';
            durEl.textContent = `${mins}m`;
            const stateEl = document.createElement('span');
            stateEl.className = 'session-state';
            stateEl.textContent = s.completed ? '✓' : '·';
            row.appendChild(dateEl);
            row.appendChild(timeEl);
            row.appendChild(labelEl);
            row.appendChild(durEl);
            row.appendChild(stateEl);
            container.appendChild(row);
        }
    } catch (e) {
        console.error('[stats] renderSessionsList failed:', e);
    }
}

function applyPreset(range) {
    const today = new Date();
    const fromEl = document.getElementById('stats-from');
    const toEl = document.getElementById('stats-to');
    const fmt = (d) => d.toISOString().split('T')[0];
    let from, to;
    switch (range) {
        case 'today':
            from = to = fmt(today);
            break;
        case 'week':
            from = fmt(new Date(today.getTime() - 6 * 86400000));
            to = fmt(today);
            break;
        case 'month':
            from = fmt(new Date(today.getTime() - 29 * 86400000));
            to = fmt(today);
            break;
        case 'all':
            from = '1970-01-01';
            to = fmt(today);
            break;
    }
    fromEl.value = from;
    toEl.value = to;
    refreshStats(from + 'T00:00:00', to + 'T23:59:59');
}

document.addEventListener('DOMContentLoaded', () => {
    document.getElementById('btn-refresh-stats').addEventListener('click', () => refreshStats());

    document.querySelectorAll('.btn-preset').forEach(btn => {
        btn.addEventListener('click', () => applyPreset(btn.dataset.range));
    });

    document.getElementById('btn-export-csv').addEventListener('click', async () => {
        const from = document.getElementById('stats-from').value + 'T00:00:00';
        const to = document.getElementById('stats-to').value + 'T23:59:59';
        try {
            const csv = await window.tauriInvoke('export_csv', { from, to });
            const blob = new Blob([csv], { type: 'text/csv' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'mypomodoro-stats.csv';
            a.click();
            URL.revokeObjectURL(url);
        } catch (e) {
            console.error('[stats] export failed:', e);
            alert('Error al exportar: ' + e);
        }
    });
});

window.loadStats = loadStats;