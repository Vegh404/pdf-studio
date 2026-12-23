import { describe, expect, it } from 'vitest';
import { id } from '../../lib/i18n/id';
import { chunkRanges, countPages, parseRanges } from './pageRanges';

describe('rentang halaman', () => {
  it('membaca halaman tunggal dan rentang', () => {
    expect(parseRanges(' 1, 3 ; 5 – 8,', 10).ranges).toEqual([
      { from: 1, to: 1 },
      { from: 3, to: 3 },
      { from: 5, to: 8 },
    ]);
  });

  it.each([
    ['', /minimal satu halaman/],
    ['abc', /bukan nomor halaman/],
    ['1-2-3', /bukan nomor halaman/],
    ['0-2', /dimulai dari 1/],
    ['5-2', /Tulis 2-5/],
    ['9-11', /hanya punya 10 halaman/],
  ])('menolak "%s"', (text, message) => {
    expect(parseRanges(text, 10).error?.(id)).toMatch(message);
  });

  it('membagi kelompok dengan sisa di akhir', () => {
    const chunks = chunkRanges(12, 5);
    expect(chunks.at(-1)).toEqual({ from: 11, to: 12 });
    expect(countPages(chunks)).toBe(12);
  });
});
