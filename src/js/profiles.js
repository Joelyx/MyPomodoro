async function loadProfiles() {
    const profilesList = document.getElementById('profiles-list');
    const profileEditor = document.getElementById('profile-editor');
    const btnNewProfile = document.getElementById('btn-new-profile');
    const btnSaveProfile = document.getElementById('btn-save-profile');
    const btnCancelProfile = document.getElementById('btn-cancel-profile');
    const editorTitle = document.getElementById('editor-title');

    try {
        const profiles = await window.tauriInvoke('get_profiles');
        profilesList.innerHTML = '';

        profiles.forEach(profile => {
            const card = document.createElement('div');
            card.className = 'profile-card' + (profile.is_active ? ' active' : '');

            const info = document.createElement('div');
            info.className = 'profile-card-info';

            const name = document.createElement('div');
            name.className = 'profile-card-name';
            name.textContent = profile.name;

            const details = document.createElement('div');
            details.className = 'profile-card-details';
            details.textContent = `${profile.work_minutes} / ${profile.short_break_minutes} / ${profile.long_break_minutes} min · ${profile.cycles_until_long_break} ciclos`;

            info.appendChild(name);
            info.appendChild(details);

            const actions = document.createElement('div');
            actions.className = 'profile-card-actions';

            if (!profile.is_active) {
                const activateBtn = document.createElement('button');
                activateBtn.className = 'icon-btn';
                activateBtn.dataset.action = 'activate';
                activateBtn.dataset.id = String(profile.id);
                activateBtn.textContent = '✓';
                actions.appendChild(activateBtn);
            }
            if (!profile.is_predefined) {
                const editBtn = document.createElement('button');
                editBtn.className = 'icon-btn';
                editBtn.dataset.action = 'edit';
                editBtn.dataset.id = String(profile.id);
                editBtn.textContent = '✎';
                actions.appendChild(editBtn);

                const deleteBtn = document.createElement('button');
                deleteBtn.className = 'icon-btn';
                deleteBtn.dataset.action = 'delete';
                deleteBtn.dataset.id = String(profile.id);
                deleteBtn.textContent = '🗑';
                actions.appendChild(deleteBtn);
            }

            card.appendChild(info);
            card.appendChild(actions);

            profilesList.appendChild(card);
        });

        profilesList.querySelectorAll('.icon-btn').forEach(btn => {
            btn.addEventListener('click', async () => {
                const action = btn.dataset.action;
                const id = parseInt(btn.dataset.id);
                try {
                    if (action === 'activate') {
                        await window.tauriInvoke('set_active_profile', { id });
                        await loadProfiles();
                        await window.loadActiveProfile();
                    } else if (action === 'edit') {
                        const profiles = await window.tauriInvoke('get_profiles');
                        const profile = profiles.find(p => p.id === id);
                        if (profile) showEditor(profile);
                    } else if (action === 'delete') {
                        await window.tauriInvoke('delete_profile', { id });
                        await loadProfiles();
                    }
                } catch (e) {
                    console.error('[profiles] action failed:', e);
                    alert('Error: ' + e);
                }
            });
        });
    } catch (e) {
        console.error('[profiles] loadProfiles failed:', e);
    }
}

function showEditor(profile = null) {
    const profileEditor = document.getElementById('profile-editor');
    const editorTitle = document.getElementById('editor-title');
    profileEditor.classList.remove('hidden');
    if (profile) {
        editorTitle.textContent = 'Editar Perfil';
        document.getElementById('profile-id').value = profile.id || '';
        document.getElementById('profile-name').value = profile.name || '';
        document.getElementById('profile-work').value = profile.work_minutes || 25;
        document.getElementById('profile-short-break').value = profile.short_break_minutes || 5;
        document.getElementById('profile-long-break').value = profile.long_break_minutes || 15;
        document.getElementById('profile-cycles').value = profile.cycles_until_long_break || 4;
    } else {
        editorTitle.textContent = 'Nuevo Perfil';
        document.getElementById('profile-id').value = '';
        document.getElementById('profile-name').value = '';
        document.getElementById('profile-work').value = 25;
        document.getElementById('profile-short-break').value = 5;
        document.getElementById('profile-long-break').value = 15;
        document.getElementById('profile-cycles').value = 4;
    }
}

function hideEditor() {
    document.getElementById('profile-editor').classList.add('hidden');
}

document.addEventListener('DOMContentLoaded', () => {
    document.getElementById('btn-new-profile').addEventListener('click', () => showEditor());
    document.getElementById('btn-cancel-profile').addEventListener('click', hideEditor);
    document.getElementById('btn-save-profile').addEventListener('click', async () => {
        const id = document.getElementById('profile-id').value;
        const profile = {
            id: id ? parseInt(id) : null,
            name: document.getElementById('profile-name').value,
            work_minutes: parseInt(document.getElementById('profile-work').value),
            short_break_minutes: parseInt(document.getElementById('profile-short-break').value),
            long_break_minutes: parseInt(document.getElementById('profile-long-break').value),
            cycles_until_long_break: parseInt(document.getElementById('profile-cycles').value),
            is_predefined: false,
            is_active: false,
        };
        try {
            await window.tauriInvoke('save_profile', { profile });
            hideEditor();
            await loadProfiles();
        } catch (e) {
            console.error('[profiles] save failed:', e);
            alert('Error al guardar: ' + e);
        }
    });
});

window.loadProfiles = loadProfiles;