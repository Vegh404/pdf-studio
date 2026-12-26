import type { EditObject, PageEdit } from '../../lib/api';
import { fontId, LINE_HEIGHT, type FontFamily, type FontId, type Fonts } from './fonts';
import {
  add,
  areaAround,
  centerOf,
  joinAreas,
  originFor,
  quarter,
  toBase,
  turnedSize,
  type Area,
  type Box,
  type Point,
  type Quarter,
  type Size,
} from './geometry';

export interface TextItem extends Point {
  id: string;
  type: 'text';
  angle: number;
  text: string;
  size: number;
  font: FontFamily;
  bold: boolean;
  color: string;
  opacity: number;
}

export interface ImageItem extends Box {
  id: string;
  type: 'image';
  /** Kunci ke daftar gambar milik editor. */
  asset: string;
  opacity: number;
}

export interface CoverItem extends Area {
  id: string;
  type: 'cover';
  color: string;
}

export type MarkKind = 'highlight' | 'underline' | 'strike';

/** Tanda pada satu atau beberapa baris teks sekaligus. */
export interface MarkItem {
  id: string;
  type: 'mark';
  kind: MarkKind;
  areas: Area[];
  color: string;
}

export interface InkItem {
  id: string;
  type: 'ink';
  points: Point[];
  width: number;
  color: string;
}

export type Item = TextItem | ImageItem | CoverItem | MarkItem | InkItem;

export interface Sheet {
  /** Nomor halaman di dokumen asli. */
  page: number;
  /** Ukuran di ruang dasar. */
  size: Size;
  rotate: Quarter;
  crop: Area | null;
  items: Item[];
}

export interface Watermark {
  text: string;
  size: number;
  bold: boolean;
  color: string;
  opacity: number;
  diagonal: boolean;
}

export const NUMBER_PLACES = [
  'top-left',
  'top-center',
  'top-right',
  'bottom-left',
  'bottom-center',
  'bottom-right',
] as const;
export type NumberPlace = (typeof NUMBER_PLACES)[number];

export interface Numbering {
  place: NumberPlace;
  start: number;
  withTotal: boolean;
  /** Halaman sampul tidak diberi nomor, dan halaman sesudahnya menjadi nomor pertama. */
  skipFirst: boolean;
  size: number;
  color: string;
}

export const NEW_WATERMARK: Watermark = {
  text: '',
  size: 72,
  bold: true,
  color: '#d43a2a',
  opacity: 0.2,
  diagonal: true,
};
export const NEW_NUMBERING: Numbering = {
  place: 'bottom-center',
  start: 1,
  withTotal: false,
  skipFirst: false,
  size: 11,
  color: '#111a36',
};

export interface Draft {
  sheets: Sheet[];
  watermark: Watermark | null;
  numbering: Numbering | null;
}

export const newDraft = (sizes: Size[]): Draft => ({
  sheets: sizes.map((size, index) => ({
    page: index + 1,
    size,
    rotate: 0,
    crop: null,
    items: [],
  })),
  watermark: null,
  numbering: null,
});

/** Salinan gambar di halaman lain, di posisi yang sebanding dan tidak keluar dari halamannya. */
export function placeOn(item: ImageItem, from: Size, to: Size): ImageItem {
  const fit = Math.min(1, to.width / item.width, to.height / item.height);
  const [width, height] = [item.width * fit, item.height * fit];
  const along = (start: number, side: number, old: number, room: number, next: number) =>
    old > side ? Math.min(Math.max(start / (old - side), 0), 1) * (room - next) : 0;
  return {
    ...item,
    id: crypto.randomUUID(),
    width,
    height,
    x: along(item.x, item.width, from.width, to.width, width),
    y: along(item.y, item.height, from.height, to.height, height),
  };
}

/** Bagian halaman yang tetap terlihat setelah crop, di ruang dasar. */
export const visibleArea = ({ crop, size }: Sheet): Area => crop ?? { x: 0, y: 0, ...size };

/** Sudut yang membuat objek baru tampak tegak di halaman yang sudah diputar. */
export const uprightAngle = ({ rotate }: Sheet) => quarter(-rotate);

export function textSize(item: Pick<TextItem, 'text' | 'size' | 'font' | 'bold'>, fonts: Fonts) {
  const metrics = fonts[fontId(item.font, item.bold)];
  const lines = item.text.split('\n');
  const widest = Math.max(...lines.map((line) => metrics?.width(line) ?? line.length * 0.5));
  return { width: widest * item.size, height: lines.length * LINE_HEIGHT * item.size };
}

/** Kotak pilihan di layar. */
export function boxOf(item: Item, fonts: Fonts): Box {
  switch (item.type) {
    case 'text':
      return { ...textSize(item, fonts), x: item.x, y: item.y, angle: item.angle };
    case 'image':
      return item;
    case 'cover':
      return { ...item, angle: 0 };
    case 'mark':
      return { ...joinAreas(item.areas), angle: 0 };
    case 'ink': {
      const { x, y, width, height } = areaAround(item.points);
      const edge = item.width / 2;
      return {
        x: x - edge,
        y: y - edge,
        width: width + item.width,
        height: height + item.width,
        angle: 0,
      };
    }
  }
}

export function moveItem<T extends Item>(item: T, by: Point): T {
  if (item.type === 'mark') {
    return { ...item, areas: item.areas.map((area) => ({ ...area, ...add(area, by) })) };
  }
  if (item.type === 'ink') return { ...item, points: item.points.map((point) => add(point, by)) };
  return { ...item, ...add(item, by) };
}

export const MIN_FONT = 4;
export const MAX_FONT = 400;
const MIN_SIDE = 4;

/** `corner` adalah posisi baru sudut kanan bawah, relatif terhadap sudut kiri atas kotak. */
export function resizeItem(item: Item, corner: Point, fonts: Fonts): Item {
  switch (item.type) {
    case 'text': {
      const { width } = textSize(item, fonts);
      const size = width > 0 ? (item.size * corner.x) / width : item.size;
      return {
        ...item,
        size: Math.round(Math.min(Math.max(size, MIN_FONT), MAX_FONT) * 10) / 10,
      };
    }
    case 'image': {
      const ratio = Math.max(corner.x / item.width, corner.y / item.height);
      const scale = Math.max(ratio, MIN_SIDE / Math.min(item.width, item.height));
      return { ...item, width: item.width * scale, height: item.height * scale };
    }
    case 'cover':
      return {
        ...item,
        width: Math.max(corner.x, MIN_SIDE),
        height: Math.max(corner.y, MIN_SIDE),
      };
    default:
      return item;
  }
}

export const canResize = ({ type }: Item) => type !== 'mark' && type !== 'ink';

const FILL = 0.85;

/** Watermark selalu di tengah area yang terlihat dan mengecil jika tidak muat. */
function watermarkItem(sheet: Sheet, mark: Watermark, fonts: Fonts): TextItem {
  const area = visibleArea(sheet);
  const shown = turnedSize(area, sheet.rotate);
  const slope = mark.diagonal ? -(Math.atan2(shown.height, shown.width) * 180) / Math.PI : 0;
  const room = (mark.diagonal ? Math.hypot(shown.width, shown.height) : shown.width) * FILL;
  const style = { text: mark.text, font: 'sans', bold: mark.bold } as const;
  const wide = textSize({ ...style, size: mark.size }, fonts).width;
  const size = wide > room ? (mark.size * room) / wide : mark.size;
  const angle = slope - sheet.rotate;
  const origin = originFor(centerOf(area), textSize({ ...style, size }, fonts), angle);
  const { color, opacity } = mark;
  return { id: 'watermark', type: 'text', ...style, ...origin, angle, size, color, opacity };
}

const NUMBER_MARGIN = 28;

function numberItem(
  sheet: Sheet,
  index: number,
  total: number,
  { place, start, withTotal, size, color }: Numbering,
  fonts: Fonts,
): TextItem {
  const number = start + index;
  const text = withTotal ? `${number} / ${start + total - 1}` : `${number}`;
  const style = { text, size, font: 'sans', bold: false } as const;
  const box = textSize(style, fonts);
  const area = visibleArea(sheet);
  const shown = turnedSize(area, sheet.rotate);
  const [vertical, side] = place.split('-');
  const x =
    side === 'left'
      ? NUMBER_MARGIN
      : side === 'right'
        ? shown.width - NUMBER_MARGIN - box.width
        : (shown.width - box.width) / 2;
  const y = vertical === 'top' ? NUMBER_MARGIN : shown.height - NUMBER_MARGIN - box.height;
  const origin = add(toBase({ x, y }, area, sheet.rotate), area);
  const angle = uprightAngle(sheet);
  return { id: 'number', type: 'text', ...style, ...origin, angle, color, opacity: 1 };
}

/** Watermark dan nomor halaman; dihitung ulang setiap kali halaman berubah. */
export function pageStamps(draft: Draft, index: number, fonts: Fonts): TextItem[] {
  const sheet = draft.sheets[index];
  if (!sheet) return [];
  const { watermark, numbering, sheets } = draft;
  // Dokumen satu halaman tidak punya sampul.
  const skipped = numbering?.skipFirst && sheets.length > 1 ? 1 : 0;
  return [
    ...(watermark?.text.trim() ? [watermarkItem(sheet, watermark, fonts)] : []),
    ...(numbering && index >= skipped
      ? [numberItem(sheet, index - skipped, sheets.length - skipped, numbering, fonts)]
      : []),
  ];
}

const textItems = ({ sheets }: Draft) =>
  sheets.flatMap(({ items }) => items.filter((item) => item.type === 'text'));

export function usedFonts(draft: Draft): FontId[] {
  const ids = new Set<FontId>(textItems(draft).map(({ font, bold }) => fontId(font, bold)));
  if (draft.watermark) ids.add(fontId('sans', draft.watermark.bold));
  if (draft.numbering) ids.add('sans');
  return [...ids].sort();
}

/** Karakter yang tidak ada di font, dari seluruh dokumen. */
export function unsupportedCharacters(draft: Draft, fonts: Fonts): string[] {
  const texts = textItems(draft).map(({ font, bold, text }) => ({ id: fontId(font, bold), text }));
  const { watermark } = draft;
  if (watermark) texts.push({ id: fontId('sans', watermark.bold), text: watermark.text });
  return [...new Set(texts.flatMap(({ id, text }) => fonts[id]?.missing(text) ?? []))];
}

/** Teks tempelan bisa membawa tab, karakter kontrol, atau huruf beraksen yang terpisah. */
export const cleanText = (text: string) =>
  text
    .replace(/\r\n?/g, '\n')
    .replace(/\t/g, '    ')
    .replace(/[^\P{Cc}\n]/gu, '')
    .normalize('NFC');

const round = (value: number) => Math.round(value * 100) / 100;

function toObjects(item: Item, fileIds: ReadonlyMap<string, string>): EditObject[] {
  switch (item.type) {
    case 'text': {
      const { x, y, angle, text, size, font, bold, color, opacity } = item;
      if (!text.trim()) return [];
      const place = { x: round(x), y: round(y), angle: round(angle), size: round(size) };
      return [{ type: 'text', ...place, text, font, bold, color, opacity }];
    }
    case 'image': {
      const { x, y, angle, width, height, opacity } = item;
      const file_id = fileIds.get(item.asset);
      if (!file_id) throw new Error('Gambar belum diunggah');
      const place = { x: round(x), y: round(y), angle: round(angle) };
      return [
        { type: 'image', ...place, width: round(width), height: round(height), file_id, opacity },
      ];
    }
    case 'cover':
      return [rect(item, item.color, false)];
    case 'mark':
      return item.areas.map((area) => rect(area, item.color, item.kind === 'highlight'));
    case 'ink': {
      const { points, width, color } = item;
      const stroke = points.map(({ x, y }): [number, number] => [round(x), round(y)]);
      return [{ type: 'ink', strokes: [stroke], width, color, opacity: 1 }];
    }
  }
}

const rect = (area: Area, color: string, multiply: boolean): EditObject => ({
  type: 'rect',
  x: round(area.x),
  y: round(area.y),
  width: Math.max(round(area.width), 0.01),
  height: Math.max(round(area.height), 0.01),
  color,
  multiply,
});

export const usedAssets = ({ sheets }: Draft) =>
  new Set(
    sheets.flatMap(({ items }) =>
      items.flatMap((item) => (item.type === 'image' ? [item.asset] : [])),
    ),
  );

/** Bentuk yang dikirim ke server. Watermark di bawah objek lain, nomor halaman paling atas. */
export function toPages(
  draft: Draft,
  fonts: Fonts,
  fileIds: ReadonlyMap<string, string>,
): PageEdit[] {
  return draft.sheets.map((sheet, index) => {
    const stamps = pageStamps(draft, index, fonts);
    const under = stamps.filter(({ id }) => id === 'watermark');
    const over = stamps.filter(({ id }) => id === 'number');
    const objects = [...under, ...sheet.items, ...over].flatMap((item) => toObjects(item, fileIds));
    const { page, rotate, crop } = sheet;
    const cut = crop && {
      x: round(crop.x),
      y: round(crop.y),
      width: round(crop.width),
      height: round(crop.height),
    };
    return { page, rotate, ...(cut && { crop: cut }), objects };
  });
}
