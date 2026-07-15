// Safe Tauri API access - waits for window.__TAURI__ to be injected

function getInvoke() {
    return window.__TAURI__?.core?.invoke;
}

function getListen() {
    return window.__TAURI__?.event?.listen;
}

function waitForTauri(callback, retries = 50) {
    if (window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke) {
        callback();
    } else if (retries > 0) {
        setTimeout(() => waitForTauri(callback, retries - 1), 100);
    } else {
        console.error('[MyPomodoro] Tauri API not available after 5s');
    }
}

async function tauriInvoke(cmd, args) {
    const invoke = getInvoke();
    if (!invoke) throw new Error('Tauri invoke not available');
    return invoke(cmd, args);
}

async function tauriListen(event, handler) {
    const listen = getListen();
    if (!listen) throw new Error('Tauri listen not available');
    return listen(event, handler);
}

window.tauriInvoke = tauriInvoke;
window.tauriListen = tauriListen;
window.waitForTauri = waitForTauri;