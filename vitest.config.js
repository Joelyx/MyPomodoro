import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    environment: 'jsdom',
    // We test by loading the production scripts as text and eval'ing
    // them inside a sandbox. Each test sets up its own window/document
    // and only needs to assert on what those scripts do when given
    // pre-populated DOM and a mocked tauri API.
    include: ['src/js/__tests__/**/*.test.js'],
    globals: true,
  },
});
