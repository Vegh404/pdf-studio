import type { PageViewport } from 'pdfjs-dist';
import type { PdfDocument } from '../pdf/pdf';
import { areaAround, quarter, type Area, type Quarter } from './geometry';
import type { MarkKind } from './model';

/** Sepotong teks di halaman. `up` adalah putaran teksnya: 0 berarti tegak di ruang dasar. */
export interface TextRun {
  area: Area;
  up: Quarter;
}

/** Bagian huruf di atas dan di bawah garis dasar, relatif terhadap tinggi font. */
const ASCENT = 0.8;
const DESCENT = 0.22;

interface TextPiece {
  str: string;
  transform: number[];
  width: number;
}

export function toRun(piece: TextPiece, viewport: Pick<PageViewport, 'convertToViewportPoint'>) {
  const [a = 0, b = 0, c = 0, d = 0, e = 0, f = 0] = piece.transform;
  const [along, height] = [Math.hypot(a, b), Math.hypot(c, d)];
  if (!piece.str.trim() || along === 0 || height === 0 || piece.width <= 0) return null;
  const right = { x: (a / along) * piece.width, y: (b / along) * piece.width };
  const corners = [-DESCENT, ASCENT].flatMap((level) =>
    [0, 1].map((side) => {
      const [x = 0, y = 0] = viewport.convertToViewportPoint(
        e + c * level + right.x * side,
        f + d * level + right.y * side,
      );
      return { x, y };
    }),
  );
  const [start, end] = corners;
  if (!start || !end) return null;
  const degrees = (Math.atan2(end.y - start.y, end.x - start.x) * 180) / Math.PI;
  return { area: areaAround(corners), up: quarter(Math.round(degrees / 90) * 90) };
}

export async function readRuns(pdf: PdfDocument, page: number): Promise<TextRun[]> {
  const source = await pdf.getPage(page);
  const viewport = source.getViewport({ scale: 1 });
  const { items } = await source.getTextContent();
  return items.flatMap((item) => {
    const run = 'str' in item ? toRun(item, viewport) : null;
    return run ? [run] : [];
  });
}

const overlap = (from: number, length: number, otherFrom: number, otherLength: number) =>
  Math.min(from + length, otherFrom + otherLength) - Math.max(from, otherFrom);

/** Baris yang disentuh geseran harus tertutup sebagian ini supaya ikut ditandai. */
const MIN_COVER = 0.35;

const swap = ({ x, y, width, height }: Area): Area => ({
  x: y,
  y: x,
  width: height,
  height: width,
});

/** Potongan baris teks di dalam `selection`; potongan sebaris yang berdekatan disatukan. */
export function runsWithin(runs: TextRun[], selection: Area): TextRun[] {
  const found: TextRun[] = [];
  for (const { area, up } of runs) {
    // Teks tegak lurus dihitung dengan sumbu yang ditukar.
    const flat = up % 180 === 0 ? (value: Area) => value : swap;
    const [run, picked] = [flat(area), flat(selection)];
    if (overlap(run.y, run.height, picked.y, picked.height) < run.height * MIN_COVER) continue;
    const width = overlap(run.x, run.width, picked.x, picked.width);
    if (width <= 0) continue;
    const part = { ...run, x: Math.max(run.x, picked.x), width };
    const last = found.at(-1);
    const before = last && last.up === up ? flat(last.area) : null;
    if (
      last &&
      before &&
      overlap(before.y, before.height, part.y, part.height) > part.height * 0.6 &&
      overlap(before.x, before.width, part.x, part.width) > -part.height
    ) {
      const [x, y] = [Math.min(before.x, part.x), Math.min(before.y, part.y)];
      last.area = flat({
        x,
        y,
        width: Math.max(before.x + before.width, part.x + part.width) - x,
        height: Math.max(before.y + before.height, part.y + part.height) - y,
      });
    } else {
      found.push({ area: flat(part), up });
    }
  }
  return found;
}

/** Letak garis dihitung dari sisi atas huruf. */
const LINE_AT = { underline: 0.9, strike: 0.52 } as const;

export function markArea(kind: MarkKind, { area, up }: TextRun): Area {
  if (kind === 'highlight') return area;
  const tall = up % 180 === 0 ? area.height : area.width;
  const thick = Math.min(Math.max(tall * 0.07, 0.6), 4);
  const from = LINE_AT[kind] * tall;
  switch (up) {
    case 0:
      return { ...area, y: area.y + from, height: thick };
    case 180:
      return { ...area, y: area.y + area.height - from - thick, height: thick };
    case 90:
      return { ...area, x: area.x + area.width - from - thick, width: thick };
    case 270:
      return { ...area, x: area.x + from, width: thick };
  }
}
