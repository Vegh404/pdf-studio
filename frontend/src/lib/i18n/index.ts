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

/** Pilihan tersimpan lebih dulu, lalu bahasa browser. */
export function detectLanguage(): Language {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'id' || saved === 'en') return saved;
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
