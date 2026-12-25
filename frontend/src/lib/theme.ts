import { useState, useSyncExternalStore } from 'react';

const STORAGE_KEY = 'pdf-studio-theme';
const COLOR_KEY = 'pdf-studio-color';

/** Warna contoh di pemilih tema; warna halamannya ada di index.css. */
export const COLOR_THEMES = [
  { id: 'lavender', name: 'Lavender Dream', swatch: '#5b3df5' },
  { id: 'ocean', name: 'Ocean Breeze', swatch: '#1789cf' },
  { id: 'peach', name: 'Peach Blossom', swatch: '#e87878' },
  { id: 'mint', name: 'Mint Paradise', swatch: '#16a085' },
  { id: 'sunset', name: 'Sunset Glow', swatch: '#e68a2e' },
  { id: 'midnight', name: 'Midnight Blue', swatch: '#5468b8' },
] as const;

export type ColorTheme = (typeof COLOR_THEMES)[number];

/** Seperti tema gelap, pilihan awal sudah dipasang oleh public/theme.js. */
export function useColorTheme() {
  const [current, setCurrent] = useState<ColorTheme>(
    () =>
      COLOR_THEMES.find(({ id }) => id === document.documentElement.dataset.color) ??
      COLOR_THEMES[0],
  );

  const choose = (theme: ColorTheme) => {
    const root = document.documentElement;
    const standard = theme === COLOR_THEMES[0];
    if (standard) delete root.dataset.color;
    else root.dataset.color = theme.id;
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', theme.swatch);
    try {
      if (standard) localStorage.removeItem(COLOR_KEY);
      else localStorage.setItem(COLOR_KEY, theme.id);
    } catch {
      // Warna tetap berlaku untuk sesi ini.
    }
    setCurrent(theme);
  };

  return { current, choose, reset: () => choose(COLOR_THEMES[0]) };
}

const listeners = new Set<() => void>();
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};
const isDark = () => document.documentElement.classList.contains('dark');

/** Kelas awal dipasang oleh public/theme.js sebelum React berjalan. */
export function useTheme() {
  const dark = useSyncExternalStore(subscribe, isDark);

  const toggle = () => {
    const next = !dark;
    document.documentElement.classList.toggle('dark', next);
    try {
      localStorage.setItem(STORAGE_KEY, next ? 'dark' : 'light');
    } catch {
      // Penyimpanan bisa diblokir browser; tema tetap berlaku untuk sesi ini.
    }
    listeners.forEach((listener) => listener());
  };

  return { dark, toggle };
}
