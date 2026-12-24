import '@testing-library/jest-dom/vitest';
import { cleanup, configure } from '@testing-library/react';
import { afterEach, beforeEach, vi } from 'vitest';
import { setLanguage } from '../lib/i18n';

// Batas bawaan satu detik terlalu ketat saat komputer sedang sibuk.
configure({ asyncUtilTimeout: 4000 });

window.scrollTo = vi.fn() as typeof window.scrollTo;

// jsdom berbahasa Inggris; sebagian besar test memeriksa teks Indonesia.
beforeEach(() => setLanguage('id'));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  document.documentElement.classList.remove('dark');
  delete document.documentElement.dataset.color;
});
