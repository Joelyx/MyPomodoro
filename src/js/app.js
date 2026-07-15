// Switch to a named view (timer|profiles|stats|settings).
// Exposed globally so the keyboard-shortcut handler can use it.
window.switchView = function(targetView) {
    const tabs = document.querySelectorAll('.tab');
    const views = document.querySelectorAll('.view');
    tabs.forEach(t => t.classList.remove('active'));
    views.forEach(v => v.classList.remove('active'));
    const targetTab = document.querySelector(`.tab[data-view="${targetView}"]`);
    if (targetTab) targetTab.classList.add('active');
    const targetEl = document.getElementById(`view-${targetView}`);
    if (targetEl) targetEl.classList.add('active');

    if (targetView === 'stats') window.loadStats();
    else if (targetView === 'profiles') window.loadProfiles();
    else if (targetView === 'settings') window.loadSettings();
};

// Click a button by id if it's currently enabled.
window.clickIfEnabled = function(id) {
    const el = document.getElementById(id);
    if (el && !el.disabled) el.click();
};

document.addEventListener('DOMContentLoaded', () => {
    const tabs = document.querySelectorAll('.tab');
    const views = document.querySelectorAll('.view');

    tabs.forEach(tab => {
        tab.addEventListener('click', () => {
            window.switchView(tab.dataset.view);
        });
    });

    const themeToggle = document.getElementById('theme-toggle');
    themeToggle.addEventListener('click', () => {
        const isLight = !document.body.classList.contains('light');
        document.body.classList.toggle('light', isLight);
        themeToggle.textContent = isLight ? '🌙' : '☀️';
        // Sync the settings select so the two stay consistent
        const themeSelect = document.getElementById('setting-theme');
        if (themeSelect) themeSelect.value = isLight ? 'light' : 'dark';
        window.tauriInvoke('update_setting', { key: 'theme', value: isLight ? 'light' : 'dark' });
    });

    window.tauriInvoke('get_settings').then(settings => {
        if (settings.theme === 'light') {
            document.body.classList.add('light');
            themeToggle.textContent = '🌙';
        }
        const themeSelect = document.getElementById('setting-theme');
        if (themeSelect) themeSelect.value = settings.theme || 'dark';
    }).catch(e => console.error('[app] get_settings failed:', e));

    // Keyboard shortcuts. Ignore keys typed into form fields.
    document.addEventListener('keydown', (e) => {
        const tag = (e.target && e.target.tagName) || '';
        if (['INPUT', 'TEXTAREA', 'SELECT'].includes(tag) || e.target.isContentEditable) return;
        if (e.ctrlKey || e.metaKey || e.altKey) return;

        switch (e.key) {
            case ' ':
                e.preventDefault();
                // Toggle start/pause depending on which button is enabled
                const startBtn = document.getElementById('btn-start');
                const pauseBtn = document.getElementById('btn-pause');
                if (startBtn && !startBtn.disabled) startBtn.click();
                else if (pauseBtn && !pauseBtn.disabled) pauseBtn.click();
                break;
            case 'Escape':
                e.preventDefault();
                window.clickIfEnabled('btn-stop');
                break;
            case 's':
            case 'S':
                e.preventDefault();
                window.clickIfEnabled('btn-skip');
                break;
            case '1': window.switchView('timer'); break;
            case '2': window.switchView('profiles'); break;
            case '3': window.switchView('stats'); break;
            case '4': window.switchView('settings'); break;
        }
    });
});