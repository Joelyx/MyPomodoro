const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

document.addEventListener('DOMContentLoaded', () => {
    const tabs = document.querySelectorAll('.tab');
    const views = document.querySelectorAll('.view');

    tabs.forEach(tab => {
        tab.addEventListener('click', () => {
            const targetView = tab.dataset.view;
            tabs.forEach(t => t.classList.remove('active'));
            views.forEach(v => v.classList.remove('active'));
            tab.classList.add('active');
            document.getElementById(`view-${targetView}`).classList.add('active');

            if (targetView === 'stats') {
                window.loadStats();
            } else if (targetView === 'profiles') {
                window.loadProfiles();
            } else if (targetView === 'settings') {
                window.loadSettings();
            }
        });
    });

    const themeToggle = document.getElementById('theme-toggle');
    themeToggle.addEventListener('click', () => {
        document.body.classList.toggle('light');
        const isLight = document.body.classList.contains('light');
        themeToggle.textContent = isLight ? '🌙' : '☀️';
        invoke('update_setting', { key: 'theme', value: isLight ? 'light' : 'dark' });
    });

    invoke('get_settings').then(settings => {
        if (settings.theme === 'light') {
            document.body.classList.add('light');
            themeToggle.textContent = '🌙';
        }
    });
});