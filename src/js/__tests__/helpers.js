// Test helpers: load production scripts into a fresh jsdom sandbox so
// we exercise the real code paths (global function declarations,
// window.X assignments) without needing a bundler.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const SCRIPTS_DIR = path.resolve(__dirname, '..');

/**
 * Read a script from src/js and execute it in the current jsdom
 * document by appending a <script> element. Returns the resolved
 * file path so the caller can include it in failure messages.
 */
export function loadScript(name) {
  const file = path.join(SCRIPTS_DIR, name);
  const code = fs.readFileSync(file, 'utf8');
  // jsdom does not execute <script> elements by default. We use
  // indirect eval so the code runs in the global scope, which makes
  // `function foo() {}` declarations and `window.X = ...` assignments
  // behave exactly like a real <script src> tag in a browser.
  (0, eval)(code);
  return file;
}

/**
 * Set up a minimal mock of the Tauri API the scripts use.
 * Returns an object the test can inspect / override per call.
 */
export function mockTauri() {
  const invokeCalls = [];
  const listeners = new Map();
  window.__TAURI__ = {
    core: {
      invoke: (cmd, args) => {
        invokeCalls.push({ cmd, args });
        const handler = window.__MOCK_INVOKE__?.[cmd];
        return handler ? handler(args) : undefined;
      },
    },
    event: {
      listen: (event, handler) => {
        listeners.set(event, handler);
        return Promise.resolve(() => listeners.delete(event));
      },
    },
  };
  // waitForTauri polls window.__TAURI__ — fire the callback synchronously
  // on first poll by pre-populating.
  return { invokeCalls, listeners };
}

/**
 * Register a Tauri invoke handler for `cmd` that returns `value` on
 * every call. Pass an object or array; pass a function to compute the
 * return value dynamically (it gets the args).
 */
export function mockInvoke(cmd, value) {
  window.__MOCK_INVOKE__ ??= {};
  window.__MOCK_INVOKE__[cmd] = typeof value === 'function'
    ? value
    : () => value;
}

/**
 * Reset all globals between tests so each test gets a clean window.
 * Vitest's jsdom environment already gives a fresh document per test
 * file; this is for in-file isolation.
 */
export function resetWindow() {
  delete window.__TAURI__;
  delete window.__MOCK_INVOKE__;
  // Drop any leftover globals the scripts set
  for (const key of [
    'tauriInvoke',
    'tauriListen',
    'waitForTauri',
    'timerState',
    'loadActiveProfile',
    'loadStats',
    'loadProfiles',
    'loadSettings',
    'switchView',
    'clickIfEnabled',
    'refreshTodaySummary',
    'Chart',
  ]) {
    delete window[key];
  }
}
