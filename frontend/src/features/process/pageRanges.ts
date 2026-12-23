import type { PageRange } from '../../lib/api';

type Parsed = { ranges: PageRange[]; error?: undefined } | { ranges?: undefined; error: string };

/** Membaca tulisan seperti "1, 3, 5-8". Server memeriksa ulang terhadap isi dokumen. */
export function parseRanges(text: string, pages: number): Parsed {
  const parts = text
    .split(/[,;]/)
    .map((part) => part.trim())
    .filter(Boolean);
  if (parts.length === 0) return { error: 'Isi minimal satu halaman, misalnya 1-5.' };
  const ranges: PageRange[] = [];
  for (const part of parts) {
    const match = /^(\d{1,6})(?:\s*[-–]\s*(\d{1,6}))?$/.exec(part);
    if (!match) return { error: `“${part}” bukan nomor halaman. Contoh yang benar: 1, 3, 5-8.` };
    const from = Number(match[1]);
    const to = Number(match[2] ?? match[1]);
    if (from < 1) return { error: 'Nomor halaman dimulai dari 1.' };
    if (to < from) return { error: `Rentang ${part} terbalik. Tulis ${to}-${from}.` };
    if (to > pages) return { error: `Dokumen ini hanya punya ${pages} halaman.` };
    ranges.push({ from, to });
  }
  return { ranges };
}

export const rangeLabel = ({ from, to }: PageRange) => (from === to ? `${from}` : `${from}–${to}`);

export const countPages = (ranges: PageRange[]) =>
  ranges.reduce((total, { from, to }) => total + to - from + 1, 0);

export function chunkRanges(pages: number, size: number): PageRange[] {
  return Array.from({ length: Math.ceil(pages / size) }, (_, index) => ({
    from: index * size + 1,
    to: Math.min((index + 1) * size, pages),
  }));
}
