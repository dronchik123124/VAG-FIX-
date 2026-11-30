import { paraglideVitePlugin } from '@inlang/paraglide-js';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [
    sveltekit({
      compilerOptions: {
        runes: ({ filename }) =>
          filename.split(/[/\\]/).includes('node_modules') ? undefined : true
      },
      // Tauri serves the built files; there is no server, so every route falls back to the SPA shell.
      adapter: adapter({ fallback: 'index.html' })
    }),
    paraglideVitePlugin({
      project: './project.inlang',
      outdir: './src/lib/paraglide',
      // The locale lives in app settings, not in the URL or a cookie.
      strategy: ['globalVariable', 'baseLocale'],
      emitTsDeclarations: true
    })
  ],
  clearScreen: false,
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  // Inlined assets would become data: URLs, which the font-src CSP does not allow.
  build: { assetsInlineLimit: 0 },
  server: {
    port: 1420,
    strictPort: true
  },
  test: {
    expect: { requireAssertions: true },
    projects: [
      {
        extends: true,
        test: {
          name: 'unit',
          environment: 'node',
          include: ['src/**/*.test.ts'],
          exclude: ['src/**/*.svelte.test.ts']
        }
      },
      {
        extends: true,
        plugins: [svelteTesting()],
        test: {
          name: 'component',
          environment: 'jsdom',
          include: ['src/**/*.svelte.test.ts'],
          setupFiles: ['./vitest.setup.ts']
        }
      }
    ]
  }
});
