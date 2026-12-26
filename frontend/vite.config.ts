import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { loadEnv } from 'vite';
import { defineConfig } from 'vitest/config';
import { pages } from './pages.ts';
import { pdfAssets } from './pdfAssets.ts';
import { pwa } from './pwa.ts';
import { securityHeaders } from './security.ts';

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, '.', 'DEV_');
  const proxy = { '/api': env.DEV_API_PROXY || 'http://127.0.0.1:8080' };
  return {
    plugins: [react(), tailwindcss(), pdfAssets(), pwa(), pages()],
    server: {
      port: 5173,
      strictPort: true,
      proxy,
    },
    preview: { port: 4173, strictPort: true, proxy, headers: securityHeaders },
    test: {
      environment: 'jsdom',
      setupFiles: './src/test/setup.ts',
    },
  };
});
