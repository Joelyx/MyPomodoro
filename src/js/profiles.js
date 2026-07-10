const { invoke } = window.__TAURI__.core;

const profilesList = document.getElementById('profiles-list');
const profileEditor = document.getElementById('profile-editor');
const btnNewProfile = document.getElementById('btn-new-profile');
const btnSaveProfile = document.getElementById('btn-save-profile');
const btnCancelProfile = document.getElementById('btn-cancel-profile');
const editorTitle = document.getElementById('editor-title');

async function loadProfiles() {
    const profiles = await invoke('get_profiles');
    profilesList.innerHTML = '';

    profiles.forEach(profile => {
        const card = document.createElement('div');
        card.className = 'profile-card' + (profile.is_active ? ' active' : '');

        card.innerHTML = `
            <div class="profile-card-info">
                <div class="profile-card-name">${profile.name}</div>
                <div class="profile-card-details">
                    ${profile.work_minutes} / ${profile.short_break_minutes} / ${profile.long_break_minutes} min · ${profile.cycles_until_long_break} ciclos
                </div>
            </div>
            <div class="profile-card-actions">
                ${!profile.is_active ? `<button class="icon-btn" data-action="activate" data-id="${profile.id}">✓</button>` : ''}
                ${!profile.is_predefined ? `<button class="icon-btn" data-action="edit" data-id="${profile.id}">✎</button>` : ''}
                ${!profile.is_predefined ? `<button class="icon-btn" data-action="delete" data-id="${profile.id}">🗑</button>` : ''}
            </div>
        `;

        profilesList.appendChild(card);
    });

    profilesList.querySelectorAll('.icon-btn').forEach(btn => {
        btn.addEventListener('click', async () => {
            const action = btn.dataset.action;
            const id = parseInt(btn.dataset.id);
            if (action === 'activate') {
                await invoke('set_active_profile', { id });
                await loadProfiles();
                await window.loadActiveProfile();
            } else if (action === 'edit') {
                const profiles = await invoke('get_profiles');
                const profile = profiles.find(p => p.id === id);
                if (profile) showEditor(profile);
            } else if (action === 'delete') {
                await invoke('delete_profile', { id });
                await loadProfiles();
            }
        });
    });
}

function showEditor(profile = null) {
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
    profileEditor.classList.add('hidden');
}

btnNewProfile.addEventListener('click', () => showEditor());
btnCancelProfile.addEventListener('click', hideEditor);

btnSaveProfile.addEventListener('click', async () => {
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
    await invoke('save_profile', { profile });
    hideEditor();
    await loadProfiles();
});

window.loadProfiles = loadProfiles;