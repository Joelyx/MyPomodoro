// Tests for src/js/stats.js — applyPreset range math and the
// XSS-safe session list renderer.

import { describe, it, expect, beforeEach, vi, afterEach } from 'vitest';
import { loadScript, resetWindow, mockTauri, mockInvoke } from './helpers.js';

function setupStatsDom() {
  document.body.innerHTML = `
    <div id="stats-content">
      <input id="stats-from" type="date" />
      <input id="stats-to" type="date" />
      <button id="btn-refresh-stats"></button>
      <button id="btn-export-csv"></button>
      <div id="sessions-list"></div>
      <canvas id="chart-by-day"></canvas>
      <canvas id="chart-by-label"></canvas>
    </div>
  `;
}

beforeEach(() => {
  resetWindow();
  setupStatsDom();
  mockTauri();
  loadScript('tauri-helpers.js');
});

describe('stats.js', () => {
  describe('applyPreset', () => {
    it('"today" sets from and to to the same day', () => {
      loadScript('stats.js');
      // Stub refreshStats to avoid the full Chart.js load path
      window.refreshStats = vi.fn();

      window.applyPreset('today');
      const from = document.getElementById('stats-from').value;
      const to = document.getElementById('stats-to').value;
      expect(from).toBe(to);
      expect(from).toMatch(/^\d{4}-\d{2}-\d{2}$/);
      expect(window.refreshStats).toHaveBeenCalledOnce();
    });

    it('"week" sets from 6 days back, to today', () => {
      loadScript('stats.js');
      window.refreshStats = vi.fn();

      window.applyPreset('week');
      const from = document.getElementById('stats-from').value;
      const to = document.getElementById('stats-to').value;
      const fromDate = new Date(from + 'T00:00:00Z');
      const toDate = new Date(to + 'T00:00:00Z');
      const dayDiff = Math.round((toDate - fromDate) / 86400000);
      expect(dayDiff).toBe(6);
    });

    it('"month" sets from 29 days back, to today', () => {
      loadScript('stats.js');
      window.refreshStats = vi.fn();

      window.applyPreset('month');
      const from = document.getElementById('stats-from').value;
      const to = document.getElementById('stats-to').value;
      const fromDate = new Date(from + 'T00:00:00Z');
      const toDate = new Date(to + 'T00:00:00Z');
      const dayDiff = Math.round((toDate - fromDate) / 86400000);
      expect(dayDiff).toBe(29);
    });

    it('"all" pins from to 1970-01-01 and to to today', () => {
      loadScript('stats.js');
      window.refreshStats = vi.fn();

      window.applyPreset('all');
      expect(document.getElementById('stats-from').value).toBe('1970-01-01');
      const to = document.getElementById('stats-to').value;
      expect(to).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    });
  });

  describe('renderSessionsList (XSS safety)', () => {
    it('renders a row per session using textContent (no innerHTML injection)', async () => {
      const sessions = [
        {
          start_time: '2024-01-15T10:00:00',
          duration_seconds: 1500,
          label: 'Write tests',
          profile_name: 'Clásico',
          completed: true,
        },
        {
          // Adversarial: label with HTML that should be escaped via textContent
          start_time: '2024-01-16T14:30:00',
          duration_seconds: 3000,
          label: '<img src=x onerror=alert(1)><script>evil()</script>',
          profile_name: 'Custom <Profile>',
          completed: false,
        },
      ];
      mockInvoke('get_sessions', sessions);
      loadScript('stats.js');

      await window.renderSessionsList('2024-01-01T00:00:00', '2024-01-31T23:59:59');

      const list = document.getElementById('sessions-list');
      const rows = list.querySelectorAll('.session-row');
      expect(rows.length).toBe(2);

      // Adversarial row should have its label as text, not parsed HTML
      const maliciousLabel = rows[1].querySelector('.session-label');
      expect(maliciousLabel.textContent).toBe(
        '<img src=x onerror=alert(1)><script>evil()</script>'
      );
      // No actual <img> or <script> children should have been created
      expect(maliciousLabel.querySelector('img')).toBeNull();
      expect(maliciousLabel.querySelector('script')).toBeNull();

      // Duration formatted as minutes
      expect(rows[0].querySelector('.session-dur').textContent).toBe('25m');
      expect(rows[1].querySelector('.session-dur').textContent).toBe('50m');

      // Completion mark
      expect(rows[0].querySelector('.session-state').textContent).toBe('✓');
      expect(rows[1].querySelector('.session-state').textContent).toBe('·');
    });

    it('shows an empty-state message when no sessions', async () => {
      mockInvoke('get_sessions', []);
      loadScript('stats.js');

      await window.renderSessionsList('2030-01-01T00:00:00', '2030-01-02T00:00:00');

      const list = document.getElementById('sessions-list');
      expect(list.querySelector('.sessions-empty')).not.toBeNull();
      expect(list.querySelectorAll('.session-row').length).toBe(0);
    });

    it('falls back to profile_name when label is null', async () => {
      mockInvoke('get_sessions', [
        {
          start_time: '2024-01-15T10:00:00',
          duration_seconds: 1500,
          label: null,
          profile_name: '52/17',
          completed: true,
        },
      ]);
      loadScript('stats.js');

      await window.renderSessionsList('2024-01-01T00:00:00', '2024-01-31T23:59:59');

      const row = document.querySelector('.session-row');
      expect(row.querySelector('.session-label').textContent).toBe('52/17');
    });

    it('falls back to "—" when both label and profile_name are null', async () => {
      mockInvoke('get_sessions', [
        {
          start_time: '2024-01-15T10:00:00',
          duration_seconds: 1500,
          label: null,
          profile_name: null,
          completed: true,
        },
      ]);
      loadScript('stats.js');

      await window.renderSessionsList('2024-01-01T00:00:00', '2024-01-31T23:59:59');

      expect(document.querySelector('.session-label').textContent).toBe('—');
    });
  });
});
