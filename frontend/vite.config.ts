import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { loadEnv } from 'vite';
import { defineConfig } from 'vitest/config';
import { pdfAssets } from './pdfAssets.ts';
import { pwa } from './pwa.ts';

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, '.', 'DEV_');
  return {
    plugins: [react(), tailwindcss(), pdfAssets(), pwa()],
    server: {
      port: 5173,
      strictPort: true,
      proxy: { '/api': env.DEV_API_PROXY || 'http://127.0.0.1:8080' },
    },
    test: {
      environment: 'jsdom',
      setupFiles: './src/test/setup.ts',
    },
  };
});
