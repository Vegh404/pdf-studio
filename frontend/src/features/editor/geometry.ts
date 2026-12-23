/**
 * Ruang dasar: point dengan nol di kiri atas halaman, setelah crop dan rotasi asli dokumen.
 * Semua objek disimpan di ruang ini, sama seperti yang diterima server. Putaran dari editor dan
 * zoom hanya memengaruhi tampilan.
 */
export interface Point {
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

export interface Area extends Point, Size {}

/** Kotak yang bisa miring; titik putarnya di sudut kiri atas. */
export interface Box extends Area {
  angle: number;
}

export type Quarter = 0 | 90 | 180 | 270;

export const quarter = (degrees: number) => (((((degrees / 90) % 4) + 4) % 4) * 90) as Quarter;

/** Ukuran halaman seperti yang terlihat setelah diputar. */
export const turnedSize = ({ width, height }: Size, rotate: Quarter): Size =>
  rotate % 180 === 0 ? { width, height } : { width: height, height: width };

export function toShown({ x, y }: Point, { width, height }: Size, rotate: Quarter): Point {
  switch (rotate) {
    case 90:
      return { x: height - y, y: x };
    case 180:
      return { x: width - x, y: height - y };
    case 270:
      return { x: y, y: width - x };
    default:
      return { x, y };
  }
}

export function toBase({ x, y }: Point, { width, height }: Size, rotate: Quarter): Point {
  switch (rotate) {
    case 90:
      return { x: y, y: height - x };
    case 180:
      return { x: width - x, y: height - y };
    case 270:
      return { x: width - y, y: x };
    default:
      return { x, y };
  }
}

/** Atribut `transform` SVG dari ruang dasar ke tampilan. */
export function shownTransform(size: Size, rotate: Quarter) {
  const { x, y } = toShown({ x: 0, y: 0 }, size, rotate);
  return `translate(${x} ${y}) rotate(${rotate})`;
}

export function turn({ x, y }: Point, degrees: number): Point {
  const angle = (degrees * Math.PI) / 180;
  const [sin, cos] = [Math.sin(angle), Math.cos(angle)];
  return { x: x * cos - y * sin, y: x * sin + y * cos };
}

export const add = (a: Point, b: Point): Point => ({ x: a.x + b.x, y: a.y + b.y });
export const subtract = (a: Point, b: Point): Point => ({ x: a.x - b.x, y: a.y - b.y });

export function areaBetween(a: Point, b: Point): Area {
  return {
    x: Math.min(a.x, b.x),
    y: Math.min(a.y, b.y),
    width: Math.abs(a.x - b.x),
    height: Math.abs(a.y - b.y),
  };
}

export function areaAround(points: Point[]): Area {
  const xs = points.map(({ x }) => x);
  const ys = points.map(({ y }) => y);
  const [x, y] = [Math.min(...xs), Math.min(...ys)];
  return { x, y, width: Math.max(...xs) - x, height: Math.max(...ys) - y };
}

export const centerOf = ({ x, y, width, height }: Area): Point => ({
  x: x + width / 2,
  y: y + height / 2,
});

export const joinAreas = (areas: Area[]) =>
  areaAround(areas.flatMap((area) => [area, { x: area.x + area.width, y: area.y + area.height }]));

/** Memotong area supaya tidak keluar dari halaman. */
export function clampArea(area: Area, page: Size): Area {
  const x = Math.min(Math.max(area.x, 0), page.width);
  const y = Math.min(Math.max(area.y, 0), page.height);
  return {
    x,
    y,
    width: Math.min(Math.max(area.x + area.width, 0), page.width) - x,
    height: Math.min(Math.max(area.y + area.height, 0), page.height) - y,
  };
}

/** Sudut kiri atas kotak miring yang titik tengahnya ditentukan. */
export const originFor = (center: Point, { width, height }: Size, angle: number): Point =>
  subtract(center, turn({ x: width / 2, y: height / 2 }, angle));
