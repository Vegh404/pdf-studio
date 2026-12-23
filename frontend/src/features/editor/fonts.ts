import { useQueries } from '@tanstack/react-query';

export type FontFamily = 'sans' | 'serif' | 'mono';
export type FontId = FontFamily | `${FontFamily}-bold`;

/** Sama dengan `LINE_HEIGHT` dan `FIRST_BASELINE` di server. */
export const LINE_HEIGHT = 1.2;
export const FIRST_BASELINE = 0.95;

export const fontId = (family: FontFamily, bold: boolean): FontId =>
  bold ? `${family}-bold` : family;

export const cssFont = (id: FontId) => `pdf-studio-${id}`;

/** Server menolak aksara yang ditulis dari kanan ke kiri; rentangnya harus sama. */
const RIGHT_TO_LEFT = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufeff]/;

export class FontMetrics {
  constructor(
    /** Lebar setiap karakter relatif terhadap ukuran font. */
    private readonly widths: Map<number, number>,
  ) {}

  has(character: string) {
    return !RIGHT_TO_LEFT.test(character) && this.widths.has(character.codePointAt(0) ?? 0);
  }

  width(line: string) {
    let total = 0;
    for (const character of line) total += this.widths.get(character.codePointAt(0) ?? 0) ?? 0.5;
    return total;
  }

  /** Karakter yang tidak bisa ditulis dengan font ini, tanpa pengulangan. */
  missing(text: string) {
    return [...new Set(text)].filter((character) => character !== '\n' && !this.has(character));
  }
}

/** Membaca tabel karakter dan lebarnya dari file TrueType. */
export function parseFont(data: ArrayBuffer): FontMetrics {
  const view = new DataView(data);
  const tables = new Map<string, number>();
  for (let index = 0; index < view.getUint16(4); index += 1) {
    const entry = 12 + index * 16;
    const tag = String.fromCharCode(...new Uint8Array(data, entry, 4));
    tables.set(tag, view.getUint32(entry + 8));
  }
  const table = (tag: string) => {
    const offset = tables.get(tag);
    if (offset === undefined) throw new Error(`Tabel ${tag} tidak ada`);
    return offset;
  };
  const unitsPerEm = view.getUint16(table('head') + 18);
  const measured = view.getUint16(table('hhea') + 34);
  const advances = table('hmtx');
  const widths = new Map<number, number>();
  const put = (code: number, glyph: number) => {
    if (glyph === 0) return;
    const advance = view.getUint16(advances + Math.min(glyph, measured - 1) * 4);
    widths.set(code, advance / unitsPerEm);
  };

  const cmap = table('cmap');
  for (let index = 0; index < view.getUint16(cmap + 2); index += 1) {
    const platform = view.getUint16(cmap + 4 + index * 8);
    const start = cmap + view.getUint32(cmap + 8 + index * 8);
    const format = view.getUint16(start);
    if (platform !== 0 && platform !== 3) continue;
    if (format === 12) {
      for (let group = 0; group < view.getUint32(start + 12); group += 1) {
        const at = start + 16 + group * 12;
        const [first, last, glyph] = [0, 4, 8].map((shift) => view.getUint32(at + shift));
        for (let code = first ?? 0; code <= (last ?? -1); code += 1) {
          put(code, (glyph ?? 0) + code - (first ?? 0));
        }
      }
    } else if (format === 4) {
      const span = view.getUint16(start + 6);
      for (let segment = 0; segment < span; segment += 2) {
        const end = view.getUint16(start + 14 + segment);
        const first = view.getUint16(start + 16 + span + segment);
        const delta = view.getUint16(start + 16 + span * 2 + segment);
        const rangeAt = start + 16 + span * 3 + segment;
        const range = view.getUint16(rangeAt);
        for (let code = first; code <= end && code < 0xffff; code += 1) {
          const glyph = range === 0 ? code : view.getUint16(rangeAt + range + (code - first) * 2);
          put(code, range !== 0 && glyph === 0 ? 0 : (glyph + delta) & 0xffff);
        }
      }
    }
  }
  return new FontMetrics(widths);
}

async function loadFont(id: FontId): Promise<FontMetrics> {
  const response = await fetch(`/api/fonts/${id}`);
  if (!response.ok) throw new Error(`Font ${id}: ${response.status}`);
  const data = await response.arrayBuffer();
  document.fonts.add(await new FontFace(cssFont(id), data).load());
  return parseFont(data);
}

export type Fonts = Partial<Record<FontId, FontMetrics>>;

/** Font diunduh saat pertama kali dipakai, dari file yang sama dengan yang ditanam ke PDF. */
export function useFonts(ids: FontId[]) {
  return useQueries({
    queries: ids.map((id) => ({
      queryKey: ['font', id],
      queryFn: () => loadFont(id),
      staleTime: Infinity,
      gcTime: Infinity,
    })),
    combine: (results) => ({
      fonts: Object.fromEntries(
        results.flatMap(({ data }, index) => (data ? [[ids[index], data]] : [])),
      ) as Fonts,
      failed: results.some(({ isError }) => isError),
      retry: () => results.forEach((result) => result.isError && void result.refetch()),
    }),
  });
}
