import { useSyncExternalStore } from 'react';
import { en } from './en';
import { id, type Dictionary } from './id';

export type { Dictionary };
export type Language = 'id' | 'en';

/**
 * Pesan yang disimpan di state. Diterjemahkan saat ditampilkan, jadi ikut berganti bersama bahasa.
 */
export type Message = (t: Dictionary) => string;

export const LANGUAGES: { value: Language; label: string; name: string }[] = [
  { value: 'id', label: 'ID', name: 'Bahasa Indonesia' },
  { value: 'en', label: 'EN', name: 'English' },
];

const DICTIONARIES: Record<Language, Dictionary> = { id, en };
const STORAGE_KEY = 'pdf-studio-language';

const isLanguage = (value: string | null): value is Language => value === 'id' || value === 'en';

/** `?lang=` dari mesin pencari lebih dulu, lalu pilihan tersimpan, lalu bahasa browser. */
export function detectLanguage(): Language {
  const linked = new URLSearchParams(window.location.search).get('lang');
  if (isLanguage(linked)) return linked;
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (isLanguage(saved)) return saved;
  } catch {
    // Penyimpanan bisa diblokir browser.
  }
  // "in" adalah kode lama untuk bahasa Indonesia.
  return /^(id|in)\b/i.test(navigator.language) ? 'id' : 'en';
}

let current = detectLanguage();
document.documentElement.lang = current;
const listeners = new Set<() => void>();

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

export const getLanguage = () => current;

export function setLanguage(language: Language) {
  current = language;
  document.documentElement.lang = language;
  // Tanpa ini, bahasa di alamat mengalahkan pilihan pengguna saat halaman dimuat ulang.
  const address = new URL(window.location.href);
  if (address.searchParams.has('lang')) {
    address.searchParams.delete('lang');
    window.history.replaceState(window.history.state, '', address);
  }
  try {
    localStorage.setItem(STORAGE_KEY, language);
  } catch {
    // Pilihan tetap berlaku untuk sesi ini.
  }
  listeners.forEach((listener) => listener());
}

export const useLanguage = () => useSyncExternalStore(subscribe, getLanguage);

/** Teks antarmuka dalam bahasa yang sedang dipakai. */
export const useText = (): Dictionary => DICTIONARIES[useLanguage()];
