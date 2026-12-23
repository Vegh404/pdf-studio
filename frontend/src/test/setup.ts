import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeEach, vi } from 'vitest';
import { setLanguage } from '../lib/i18n';

window.scrollTo = vi.fn() as typeof window.scrollTo;

// jsdom berbahasa Inggris; sebagian besar test memeriksa teks Indonesia.
beforeEach(() => setLanguage('id'));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  document.documentElement.classList.remove('dark');
});
