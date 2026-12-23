import type { PageRange } from '../../lib/api';
import type { Message } from '../../lib/i18n';

type Parsed = { ranges: PageRange[]; error?: undefined } | { ranges?: undefined; error: Message };

/** Membaca tulisan seperti "1, 3, 5-8". Server memeriksa ulang terhadap isi dokumen. */
export function parseRanges(text: string, pages: number): Parsed {
  const parts = text
    .split(/[,;]/)
    .map((part) => part.trim())
    .filter(Boolean);
  if (parts.length === 0) return { error: (t) => t.ranges.empty };
  const ranges: PageRange[] = [];
  for (const part of parts) {
    const match = /^(\d{1,6})(?:\s*[-–]\s*(\d{1,6}))?$/.exec(part);
    if (!match) return { error: (t) => t.ranges.notPage(part) };
    const from = Number(match[1]);
    const to = Number(match[2] ?? match[1]);
    if (from < 1) return { error: (t) => t.ranges.fromOne };
    if (to < from) return { error: (t) => t.ranges.reversed(part, to, from) };
    if (to > pages) return { error: (t) => t.ranges.outside(pages) };
    ranges.push({ from, to });
  }
  return { ranges };
}

export const rangeLabel = ({ from, to }: PageRange) => (from === to ? `${from}` : `${from}–${to}`);

/** Meringkas nomor halaman terurut, misalnya [1, 2, 3, 7] menjadi "1–3, 7". */
export function formatRanges(pages: number[]) {
  const ranges: PageRange[] = [];
  for (const page of pages) {
    const last = ranges.at(-1);
    if (last?.to === page - 1) last.to = page;
    else ranges.push({ from: page, to: page });
  }
  return ranges.map(rangeLabel).join(', ');
}

export const countPages = (ranges: PageRange[]) =>
  ranges.reduce((total, { from, to }) => total + to - from + 1, 0);

export function chunkRanges(pages: number, size: number): PageRange[] {
  return Array.from({ length: Math.ceil(pages / size) }, (_, index) => ({
    from: index * size + 1,
    to: Math.min((index + 1) * size, pages),
  }));
}
