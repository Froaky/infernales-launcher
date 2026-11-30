import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

// The port is fixed because `devUrl` in src-tauri/tauri.conf.json points at it.
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: 'es2022', cssCodeSplit: false },
  // Tests are pure TypeScript and stores: no DOM needed, so they run in Node.
  test: { environment: 'node', include: ['src/**/*.test.ts'] },
});
