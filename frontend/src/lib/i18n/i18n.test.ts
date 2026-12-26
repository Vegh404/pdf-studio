import { afterEach, describe, expect, it, vi } from 'vitest';
import { detectLanguage, setLanguage } from '.';
import { errorMessage } from '../api';
import { en } from './en';
import { id } from './id';
import { adminEn } from './admin/en';
import { adminId } from './admin/id';

afterEach(() => vi.restoreAllMocks());

/** Semua teks di kamus; fungsi dipanggil dengan contoh angka. */
function texts(node: unknown, path = ''): [string, string][] {
  if (typeof node === 'string') return [[path, node]];
  if (typeof node === 'function') {
    const sample = path.startsWith('.errors.codes')
      ? [{ limit: 5 }]
      : path.startsWith('.chat.topics')
        ? [{ minutes: 5, fileMb: 6, files: 7, ai: true }]
        : [5, 6, 7];
    return [[path, String(node(...sample))]];
  }
  return Object.entries(node as object).flatMap(([key, value]) => texts(value, `${path}.${key}`));
}

describe('bahasa', () => {
  it('mengikuti browser sampai pengguna memilih sendiri', () => {
    const browser = vi.spyOn(navigator, 'language', 'get');
    for (const [language, expected] of [
      ['id-ID', 'id'],
      ['in', 'id'],
      ['en-GB', 'en'],
      ['ja', 'en'],
    ] as const) {
      localStorage.clear();
      browser.mockReturnValue(language);
      expect(detectLanguage()).toBe(expected);
    }
    localStorage.setItem('pdf-studio-language', 'id');
    expect(detectLanguage()).toBe('id');
    window.history.replaceState(null, '', '/tools?category=convert&lang=en');
    expect(detectLanguage()).toBe('en');
    // Memilih sendiri menghapus bahasa dari alamat, tetapi tidak bagian lainnya.
    setLanguage('id');
    expect(window.location.search).toBe('?category=convert');
    window.history.replaceState(null, '', '/');
  });

  it('tidak menyisakan teks Indonesia di kamus Inggris', () => {
    const indonesian =
      /\b(yang|dan|atau|halaman|unggah|unduh|tidak|dari|untuk|dengan|bisa|sudah|gambar)\b/i;
    for (const [english, original] of [
      [en, id],
      [adminEn, adminId],
    ]) {
      const all = texts(english);
      expect(all.length).toBe(texts(original).length);
      expect(all.filter(([, text]) => indonesian.test(text) || /undefined|NaN/.test(text))).toEqual(
        [],
      );
    }
  });

  it('menyusun pesan error dari kode dan angkanya', () => {
    const both = (code: string, params?: { file?: number; limit?: number }) => {
      const message = errorMessage({ code, params });
      return [message(id), message(en)];
    };
    expect(both('CORRUPT_FILE', { file: 2 })).toEqual([
      'File ke-2: File rusak atau strukturnya tidak dapat dibaca.',
      'File 2: The file is damaged or its structure cannot be read.',
    ]);
    expect(both('FILE_TOO_LARGE', { limit: 100 * 1024 * 1024 })[1]).toMatch(/100 MB/);
    expect(both('PAGE_OUT_OF_RANGE', { limit: 1 })[1]).toMatch(/only has 1 page\./);
    expect(both('KODE_BARU')).toEqual([id.errors.unknown, en.errors.unknown]);
  });
});
