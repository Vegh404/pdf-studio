import { useState } from 'react';

const STORAGE_KEY = 'pdf-studio-theme';

/** Kelas awal dipasang oleh public/theme.js sebelum React berjalan. */
export function useTheme() {
  const [dark, setDark] = useState(() => document.documentElement.classList.contains('dark'));

  const toggle = () => {
    const next = !dark;
    document.documentElement.classList.toggle('dark', next);
    try {
      localStorage.setItem(STORAGE_KEY, next ? 'dark' : 'light');
    } catch {
      // Penyimpanan bisa diblokir browser; tema tetap berlaku untuk sesi ini.
    }
    setDark(next);
  };

  return { dark, toggle };
}
