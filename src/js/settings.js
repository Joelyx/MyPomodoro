async function loadSettings() {
    try {
        const settings = await window.tauriInvoke('get_settings');
        document.getElementById('setting-discord-app-id').value = settings.discord_app_id || '';
        document.getElementById('setting-discord-token').value = settings.discord_token || '';
        document.getElementById('setting-sound').checked = settings.sound_enabled === 'true';
        document.getElementById('setting-notifications').checked = settings.notifications_enabled === 'true';
        document.getElementById('setting-theme').value = settings.theme || 'dark';
        document.getElementById('setting-minimize-tray').checked = settings.minimize_to_tray === 'true';
        document.getElementById('setting-auto-start').checked = settings.auto_start_next_phase === 'true';
    } catch (e) {
        console.error('[settings] load failed:', e);
    }
}

document.addEventListener('DOMContentLoaded', () => {
    document.getElementById('btn-save-settings').addEventListener('click', async () => {
        const settings = {
            discord_app_id: document.getElementById('setting-discord-app-id').value,
            discord_token: document.getElementById('setting-discord-token').value,
            sound_enabled: document.getElementById('setting-sound').checked.toString(),
            notifications_enabled: document.getElementById('setting-notifications').checked.toString(),
            theme: document.getElementById('setting-theme').value,
            minimize_to_tray: document.getElementById('setting-minimize-tray').checked.toString(),
            auto_start_next_phase: document.getElementById('setting-auto-start').checked.toString(),
        };

        try {
            for (const [key, value] of Object.entries(settings)) {
                await window.tauriInvoke('update_setting', { key, value });
            }

            if (settings.theme === 'light') {
                document.body.classList.add('light');
            } else {
                document.body.classList.remove('light');
            }
        } catch (e) {
            console.error('[settings] save failed:', e);
            alert('Error al guardar: ' + e);
        }
    });

    document.getElementById('btn-test-rpc').addEventListener('click', async () => {
        try {
            await window.tauriInvoke('test_discord_rpc');
            alert('Rich Presence funcionando!');
        } catch (e) {
            alert('Error: ' + e);
        }
    });

    document.getElementById('btn-test-dnd').addEventListener('click', async () => {
        try {
            await window.tauriInvoke('test_discord_dnd');
            alert('DND funcionando! Tu estado debería haber cambiado a No Molestar por 3 segundos.');
        } catch (e) {
            alert('Error: ' + e);
        }
    });

    document.getElementById('btn-quit-app').addEventListener('click', async () => {
        if (!confirm('¿Salir de MyPomodoro?')) return;
        try {
            await window.tauriInvoke('quit_app');
        } catch (e) {
            console.error('[settings] quit failed:', e);
        }
    });
});

window.loadSettings = loadSettings;