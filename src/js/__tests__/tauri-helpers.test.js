// Tests for src/js/tauri-helpers.js — the safe wrapper around the
// injected Tauri global. These are easy wins because the file has
// no DOM dependencies.

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { loadScript, resetWindow, mockTauri, mockInvoke } from './helpers.js';

beforeEach(() => resetWindow());

describe('tauri-helpers.js', () => {
  it('getInvoke returns the invoke function when Tauri is present', () => {
    mockTauri();
    loadScript('tauri-helpers.js');
    expect(typeof window.getInvoke()).toBe('function');
  });

  it('getListen returns the listen function when Tauri is present', () => {
    mockTauri();
    loadScript('tauri-helpers.js');
    expect(typeof window.getListen()).toBe('function');
  });

  it('getInvoke returns undefined when Tauri is not yet injected', () => {
    loadScript('tauri-helpers.js');
    expect(window.getInvoke()).toBeUndefined();
    expect(window.getListen()).toBeUndefined();
  });

  it('tauriInvoke forwards the command and args', async () => {
    const { invokeCalls } = mockTauri();
    mockInvoke('get_settings', { theme: 'dark' });
    loadScript('tauri-helpers.js');

    const result = await window.tauriInvoke('get_settings');
    expect(result).toEqual({ theme: 'dark' });
    expect(invokeCalls).toEqual([{ cmd: 'get_settings', args: undefined }]);
  });

  it('tauriInvoke throws a clear error when Tauri is not available', async () => {
    loadScript('tauri-helpers.js');
    await expect(window.tauriInvoke('anything')).rejects.toThrow(/Tauri invoke not available/);
  });

  it('tauriListen registers an event handler that can be invoked later', async () => {
    const { listeners } = mockTauri();
    loadScript('tauri-helpers.js');

    const handler = vi.fn();
    await window.tauriListen('phase_change', handler);
    expect(listeners.has('phase_change')).toBe(true);

    // Simulate the Tauri side firing the event
    listeners.get('phase_change')({ payload: { new_phase: 'Working' } });
    expect(handler).toHaveBeenCalledWith({ payload: { new_phase: 'Working' } });
  });

  it('waitForTauri fires the callback synchronously when Tauri is already there', () => {
    mockTauri();
    loadScript('tauri-helpers.js');
    const cb = vi.fn();
    window.waitForTauri(cb);
    expect(cb).toHaveBeenCalledOnce();
  });
});
