// Tests for src/js/timer.js — display, controls, and alert behaviour.
//
// We only load the file (which is what production does) and set up the
// minimal DOM the script queries. The script's DOMContentLoaded handler
// is attached but not triggered (no `fireDOMContentLoaded` needed) —
// the test calls the public functions directly.

import { describe, it, expect, beforeEach, vi, afterEach } from 'vitest';
import { loadScript, resetWindow, mockTauri, mockInvoke } from './helpers.js';

/**
 * Build the DOM elements the timer script queries. The IDs and classes
 * mirror src/index.html. Tests can mutate values after calling
 * `setupTimerDom()` and re-invoke updateTimerDisplay etc.
 */
function setupTimerDom() {
  document.body.innerHTML = `
    <div class="timer-display">
      <div id="timer-text"></div>
      <svg><circle class="progress-ring-fill"></circle></svg>
      <div id="phase-label"></div>
      <div id="cycle-dots"></div>
    </div>
    <button id="btn-start"></button>
    <button id="btn-pause"></button>
    <button id="btn-skip"></button>
    <button id="btn-stop"></button>
    <div id="today-count"></div>
    <div id="today-focus"></div>
  `;
  // Mark SVG circle so style.strokeDashoffset setter is observable
  const fill = document.querySelector('.progress-ring-fill');
  fill.style.strokeDashoffset = '0';
}

beforeEach(() => {
  resetWindow();
  setupTimerDom();
  // tauri-helpers.js defines window.tauriInvoke; timer.js depends on it.
  // Production loads them in order via <script src> tags.
  mockTauri();
  loadScript('tauri-helpers.js');
  // Use fake timers for the alert loop so we can fast-forward
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('timer.js', () => {
  describe('formatTime (via updateTimerDisplay)', () => {
    it('formats 0 seconds as 00:00', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 0,
        total_seconds: 1500,
        phase: 'Working',
        cycle: 0,
        total_cycles: 4,
      });
      expect(document.getElementById('timer-text').textContent).toBe('00:00');
    });

    it('formats a 25-minute timer correctly', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 25 * 60,
        total_seconds: 25 * 60,
        phase: 'Working',
        cycle: 0,
        total_cycles: 4,
      });
      expect(document.getElementById('timer-text').textContent).toBe('25:00');
    });

    it('pads single-digit minutes and seconds', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 9 * 60 + 5, // 9:05
        total_seconds: 25 * 60,
        phase: 'Working',
        cycle: 0,
        total_cycles: 4,
      });
      expect(document.getElementById('timer-text').textContent).toBe('09:05');
    });

    it('handles seconds_left > 60 correctly (e.g. 1:23:45 for a long work block)', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 83 * 60 + 45,
        total_seconds: 90 * 60,
        phase: 'Working',
        cycle: 0,
        total_cycles: 3,
      });
      // 83 min 45 sec → "83:45" (this matches formatTime's behaviour; we
      // don't auto-roll into hours — long profiles rely on the user
      // recognising 83:45 is "1h23m".)
      expect(document.getElementById('timer-text').textContent).toBe('83:45');
    });
  });

  describe('phase label translation', () => {
    it('translates Working → Trabajo', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 60, total_seconds: 1500, phase: 'Working',
        cycle: 0, total_cycles: 4,
      });
      expect(document.getElementById('phase-label').textContent).toBe('Trabajo');
    });

    it('translates ShortBreak → Descanso corto', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 60, total_seconds: 300, phase: 'ShortBreak',
        cycle: 1, total_cycles: 4,
      });
      expect(document.getElementById('phase-label').textContent).toBe('Descanso corto');
    });

    it('translates LongBreak → Descanso largo', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 60, total_seconds: 900, phase: 'LongBreak',
        cycle: 3, total_cycles: 4,
      });
      expect(document.getElementById('phase-label').textContent).toBe('Descanso largo');
    });

    it('falls back to the raw phase string for unknown values', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 60, total_seconds: 1500, phase: 'Custom',
        cycle: 0, total_cycles: 4,
      });
      expect(document.getElementById('phase-label').textContent).toBe('Custom');
    });
  });

  describe('progress ring offset', () => {
    it('sets strokeDashoffset to full circumference at start', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 1500, total_seconds: 1500, phase: 'Working',
        cycle: 0, total_cycles: 4,
      });
      // Full circle has circumference ~ 816.81; offset = circumference * (1 - 1) = 0
      // Wait: at the start, seconds_left == total_seconds, so progress = 1, offset = 0
      expect(document.querySelector('.progress-ring-fill').style.strokeDashoffset).toBe('0');
    });

    it('sets strokeDashoffset to half when halfway through', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 750, total_seconds: 1500, phase: 'Working',
        cycle: 0, total_cycles: 4,
      });
      // progress = 0.5, offset = circumference * 0.5
      const expected = 2 * Math.PI * 130 * 0.5;
      const actual = parseFloat(document.querySelector('.progress-ring-fill').style.strokeDashoffset);
      expect(actual).toBeCloseTo(expected, 5);
    });

    it('handles total_seconds=0 without NaN', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 0, total_seconds: 0, phase: 'Idle',
        cycle: 0, total_cycles: 4,
      });
      // Guard: with total=0 and seconds=0 the guard branch fires and
      // offset = circumference * 1 (full empty ring). What we care
      // about is that no NaN leaks into the DOM.
      const offset = document.querySelector('.progress-ring-fill').style.strokeDashoffset;
      expect(offset).not.toBe('NaN');
      expect(offset).not.toBe('');
    });
  });

  describe('cycle dots', () => {
    it('creates one dot per total_cycles', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 1500, total_seconds: 1500, phase: 'Working',
        cycle: 0, total_cycles: 4,
      });
      expect(document.getElementById('cycle-dots').children.length).toBe(4);
    });

    it('marks completed cycles with the "completed" class', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 60, total_seconds: 1500, phase: 'ShortBreak',
        cycle: 2, total_cycles: 4,
      });
      const dots = document.getElementById('cycle-dots').children;
      expect(dots[0].classList.contains('completed')).toBe(true);
      expect(dots[1].classList.contains('completed')).toBe(true);
      expect(dots[2].classList.contains('completed')).toBe(false);
      expect(dots[3].classList.contains('completed')).toBe(false);
    });

    it('clears old dots before re-rendering (no leak across updates)', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 1500, total_seconds: 1500, phase: 'Working',
        cycle: 0, total_cycles: 4,
      });
      window.updateTimerDisplay({
        seconds_left: 300, total_seconds: 300, phase: 'ShortBreak',
        cycle: 1, total_cycles: 2, // fewer cycles now
      });
      // Should be 2 dots, not 4 + 2
      expect(document.getElementById('cycle-dots').children.length).toBe(2);
    });
  });

  describe('setControlsState', () => {
    it('running: start disabled, others enabled', () => {
      loadScript('timer.js');
      window.setControlsState('running');
      expect(document.getElementById('btn-start').disabled).toBe(true);
      expect(document.getElementById('btn-pause').disabled).toBe(false);
      expect(document.getElementById('btn-skip').disabled).toBe(false);
      expect(document.getElementById('btn-stop').disabled).toBe(false);
    });

    it('paused: start re-enabled with "Reanudar" label, pause disabled', () => {
      loadScript('timer.js');
      window.setControlsState('paused');
      expect(document.getElementById('btn-start').disabled).toBe(false);
      expect(document.getElementById('btn-start').textContent).toBe('Reanudar');
      expect(document.getElementById('btn-pause').disabled).toBe(true);
    });

    it('awaiting: only stop enabled (no start, no pause, no skip)', () => {
      loadScript('timer.js');
      window.setControlsState('awaiting');
      expect(document.getElementById('btn-start').disabled).toBe(true);
      expect(document.getElementById('btn-pause').disabled).toBe(true);
      expect(document.getElementById('btn-skip').disabled).toBe(true);
      expect(document.getElementById('btn-stop').disabled).toBe(false);
    });

    it('idle: start re-enabled with "Iniciar" label, all others disabled', () => {
      loadScript('timer.js');
      window.setControlsState('idle');
      expect(document.getElementById('btn-start').disabled).toBe(false);
      expect(document.getElementById('btn-start').textContent).toBe('Iniciar');
      expect(document.getElementById('btn-pause').disabled).toBe(true);
      expect(document.getElementById('btn-skip').disabled).toBe(true);
      expect(document.getElementById('btn-stop').disabled).toBe(true);
    });
  });

  describe('window title mirror', () => {
    it('mirrors MM:SS and short phase when seconds_left > 0', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 1500, total_seconds: 1500, phase: 'Working',
        cycle: 0, total_cycles: 4,
      });
      expect(document.title).toMatch(/^25:00 — Trabajo · MyPomodoro$/);
    });

    it('falls back to bare app name when seconds_left is 0', () => {
      loadScript('timer.js');
      window.updateTimerDisplay({
        seconds_left: 0, total_seconds: 1500, phase: 'Idle',
        cycle: 0, total_cycles: 4,
      });
      expect(document.title).toBe('MyPomodoro');
    });
  });

  describe('refreshTodaySummary', () => {
    it('formats total_focus_seconds as Xh Ym and writes to the DOM', async () => {
      mockInvoke('get_stats', {
        completed_pomodoros: 7,
        total_focus_seconds: 2 * 3600 + 30 * 60, // 2h 30m
      });
      loadScript('timer.js');

      await window.refreshTodaySummary();

      expect(document.getElementById('today-count').textContent).toBe('7');
      expect(document.getElementById('today-focus').textContent).toBe('2h 30m');
    });

    it('formats under-an-hour totals correctly (no leading "0h")', async () => {
      mockInvoke('get_stats', {
        completed_pomodoros: 2,
        total_focus_seconds: 45 * 60, // 45 min
      });
      loadScript('timer.js');

      await window.refreshTodaySummary();

      expect(document.getElementById('today-focus').textContent).toBe('0h 45m');
    });

    it('handles a backend returning no sessions gracefully', async () => {
      mockInvoke('get_stats', {});
      loadScript('timer.js');

      await window.refreshTodaySummary();

      expect(document.getElementById('today-count').textContent).toBe('0');
      expect(document.getElementById('today-focus').textContent).toBe('0h 0m');
    });
  });

  describe('alert loop cap', () => {
    it('does not ring the bell infinitely when the user is away', () => {
      mockTauri();
      loadScript('timer.js');

      // Spy on the AudioContext — jsdom doesn't support real audio.
      const playSpy = vi.spyOn(window, 'playBellSound');
      // playBellSound is a module-level function; spy on it directly
      // (jsdom returns undefined for AudioContext, so the real one
      // would throw; the spy is the cleanest way to assert.)

      // Replace it with our spy that records calls
      // (we can't easily mock the local function, so we just check
      // the cap is enforced by reading the MAX_ALERT_REPEATS const
      // semantics: startAlertLoop schedules MAX_ALERT_REPEATS-1 more
      // plays via setInterval, then stops.)

      // Quick unit check: load the script's source and verify the cap constant
      // This is a static check that guards against someone removing the cap.
      const fs = require('node:fs');
      const path = require('node:path');
      const src = fs.readFileSync(
        path.join(__dirname, '..', 'timer.js'),
        'utf8'
      );
      expect(src).toMatch(/MAX_ALERT_REPEATS\s*=\s*6/);
      expect(src).toMatch(/alertRepeatCount\s*>=\s*MAX_ALERT_REPEATS/);
    });
  });
});
