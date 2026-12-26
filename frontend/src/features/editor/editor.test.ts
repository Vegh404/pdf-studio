/// <reference types="node" />
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parseFont, type Fonts } from './fonts';
import { centerOf, toBase, toShown, turn, turnedSize, type Quarter } from './geometry';
import { reduceHistory } from './history';
import { markArea, runsWithin, toRun, type TextRun } from './marks';
import {
  boxOf,
  cleanText,
  moveItem,
  NEW_NUMBERING,
  newDraft,
  NUMBER_PLACES,
  pageStamps,
  placeOn,
  resizeItem,
  textSize,
  toPages,
  unsupportedCharacters,
  type Draft,
  type ImageItem,
  type Item,
  type TextItem,
} from './model';

const load = (name: string) => {
  const file = readFileSync(`../backend/crates/core/fonts/${name}.ttf`);
  return parseFont(file.buffer.slice(file.byteOffset, file.byteOffset + file.length));
};
const FONTS: Fonts = {
  sans: load('LiberationSans-Regular'),
  'sans-bold': load('LiberationSans-Bold'),
  mono: load('LiberationMono-Regular'),
};
const PAGE = { width: 600, height: 800 };
const TURNS: Quarter[] = [0, 90, 180, 270];
const TEXT: TextItem = {
  id: 't',
  type: 'text',
  x: 100,
  y: 200,
  angle: 0,
  text: 'HHH',
  size: 40,
  font: 'sans',
  bold: true,
  color: '#000000',
  opacity: 1,
};

const withItems = (items: Item[], change: Partial<Draft['sheets'][number]> = {}): Draft => {
  const draft = newDraft([PAGE]);
  return { ...draft, sheets: draft.sheets.map((sheet) => ({ ...sheet, items, ...change })) };
};

describe('font', () => {
  it('membaca lebar yang sama dengan metrik Arial', () => {
    // H dan i pada Arial: 1479 dan 455 dari 2048 satuan.
    expect(FONTS.sans?.width('H')).toBeCloseTo(1479 / 2048, 5);
    expect(FONTS.sans?.width('Hi')).toBeCloseTo((1479 + 455) / 2048, 5);
    expect(FONTS.mono?.width('iiii')).toBeCloseTo(4 * (FONTS.mono?.width('W') ?? 0), 5);
    expect(textSize({ ...TEXT, text: 'H\nHH' }, FONTS)).toEqual({
      width: 2 * 40 * (1479 / 2048),
      height: 96,
    });
  });

  it('menemukan karakter yang tidak bisa ditulis', () => {
    expect(FONTS.sans?.missing('Résumé — €\nПривет')).toEqual([]);
    expect(FONTS.sans?.missing('漢 漢 😀 م')).toEqual(['漢', '😀', 'م']);
    const draft = withItems([{ ...TEXT, bold: false, text: 'a漢' }]);
    expect(unsupportedCharacters(draft, FONTS)).toEqual(['漢']);
  });
});

describe('posisi', () => {
  it('bolak-balik antara tampilan dan ruang dasar pada setiap putaran', () => {
    for (const rotate of TURNS) {
      const shown = toShown({ x: 10, y: 20 }, PAGE, rotate);
      const { width, height } = turnedSize(PAGE, rotate);
      expect(shown.x >= 0 && shown.x <= width && shown.y >= 0 && shown.y <= height).toBe(true);
      expect(toBase(shown, PAGE, rotate)).toEqual({ x: 10, y: 20 });
    }
    // Kiri atas halaman berada di kanan atas setelah diputar searah jarum jam.
    expect(toShown({ x: 0, y: 0 }, PAGE, 90)).toEqual({ x: 800, y: 0 });
  });

  it('mengubah ukuran tanpa menggeser titik asal', () => {
    const { width } = textSize(TEXT, FONTS);
    const bigger = resizeItem(TEXT, { x: width * 2, y: 0 }, FONTS);
    expect(bigger).toMatchObject({ x: 100, y: 200, size: 80 });
    const image: Item = {
      id: 'g',
      type: 'image',
      asset: 'a',
      x: 0,
      y: 0,
      width: 100,
      height: 50,
      angle: 0,
      opacity: 1,
    };
    expect(resizeItem(image, { x: 50, y: 10 }, FONTS)).toMatchObject({ width: 50, height: 25 });
  });

  it('menggeser setiap jenis objek', () => {
    const items: Item[] = [
      TEXT,
      { id: 'c', type: 'cover', x: 1, y: 2, width: 9, height: 9, color: '#ffffff' },
      { id: 'i', type: 'ink', points: [{ x: 1, y: 2 }], width: 2, color: '#000000' },
      {
        id: 'm',
        type: 'mark',
        kind: 'strike',
        areas: [{ x: 1, y: 2, width: 9, height: 1 }],
        color: '#000000',
      },
    ];
    for (const item of items) {
      const [before, after] = [item, moveItem(item, { x: 5, y: -3 })].map((one) =>
        boxOf(one, FONTS),
      );
      expect((after?.x ?? 0) - (before?.x ?? 0)).toBeCloseTo(5);
      expect((after?.y ?? 0) - (before?.y ?? 0)).toBeCloseTo(-3);
    }
  });

  /** Kotak objek yang terlihat, dihitung dari keempat sudutnya. */
  const shownBox = (item: TextItem, rotate: Quarter) => {
    const { x, y, width, height, angle } = boxOf(item, FONTS);
    const corners = [
      [0, 0],
      [width, 0],
      [0, height],
      [width, height],
    ].map(([dx = 0, dy = 0]) => {
      const by = turn({ x: dx, y: dy }, angle);
      return toShown({ x: x + by.x, y: y + by.y }, PAGE, rotate);
    });
    const [xs, ys] = [corners.map((corner) => corner.x), corners.map((corner) => corner.y)];
    return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)] as const;
  };

  it('nomor halaman tampak tegak di sudut yang diminta, apa pun putarannya', () => {
    for (const rotate of TURNS) {
      const { width, height } = turnedSize(PAGE, rotate);
      for (const place of NUMBER_PLACES) {
        const numbering = {
          place,
          start: 7,
          withTotal: true,
          size: 12,
          color: '#000000',
          skipFirst: false,
        };
        const [stamp] = pageStamps({ ...withItems([], { rotate }), numbering }, 0, FONTS);
        if (!stamp) throw new Error('tidak ada nomor');
        expect(stamp.text).toBe('7 / 7');
        const [left, top, right, bottom] = shownBox(stamp, rotate);
        // Lebih lebar daripada tinggi berarti tulisannya mendatar.
        expect(right - left).toBeGreaterThan(bottom - top);
        if (place.startsWith('top')) expect(top).toBeCloseTo(28);
        else expect(height - bottom).toBeCloseTo(28);
        if (place.endsWith('left')) expect(left).toBeCloseTo(28);
        else if (place.endsWith('right')) expect(width - right).toBeCloseTo(28);
        else expect(left).toBeCloseTo(width - right);
      }
    }
  });

  it('watermark berada di tengah area crop dan mengecil supaya muat', () => {
    const crop = { x: 100, y: 100, width: 200, height: 300 };
    const watermark = {
      text: 'SANGAT RAHASIA SEKALI',
      size: 200,
      bold: true,
      color: '#ff0000',
      opacity: 0.2,
      diagonal: true,
    };
    for (const rotate of TURNS) {
      const draft = { ...withItems([], { rotate, crop }), watermark };
      const [stamp] = pageStamps(draft, 0, FONTS);
      if (!stamp) throw new Error('tidak ada watermark');
      const [left, top, right, bottom] = shownBox(stamp, rotate);
      const center = toShown(centerOf(crop), PAGE, rotate);
      expect((left + right) / 2).toBeCloseTo(center.x);
      expect((top + bottom) / 2).toBeCloseTo(center.y);
      expect(textSize(stamp, FONTS).width).toBeLessThan(Math.hypot(200, 300));
    }
  });
});

describe('tanda teks', () => {
  // Halaman 600x800 dengan nol PDF di kiri bawah.
  const viewport = {
    convertToViewportPoint: (x: number, y: number) => [x, 800 - y],
  };
  const run = (str: string, x: number, y: number, width: number): TextRun => {
    const found = toRun({ str, transform: [10, 0, 0, 10, x, y], width }, viewport);
    if (!found) throw new Error('tidak terbaca');
    return found;
  };

  it('menempel ke baris yang dilewati dan menyatukan potongannya', () => {
    const runs = [
      run('Satu', 50, 700, 40),
      run('dua', 95, 700, 30),
      run('Baris lain', 50, 680, 80),
      run('Jauh', 400, 700, 40),
    ];
    const found = runsWithin(runs, { x: 60, y: 92, width: 200, height: 8 });
    expect(found).toHaveLength(1);
    expect(found[0]?.area.x).toBeCloseTo(60);
    expect(found[0]?.area.width).toBeCloseTo(65);
    expect(found[0]?.area.y).toBeCloseTo(92);
    expect(runsWithin(runs, { x: 60, y: 300, width: 200, height: 8 })).toEqual([]);
  });

  it('garis bawah berada di sisi bawah huruf, juga untuk teks yang terputar', () => {
    const area = { x: 100, y: 100, width: 80, height: 10 };
    expect(markArea('underline', { area, up: 0 })).toMatchObject({ y: 109, width: 80 });
    expect(markArea('underline', { area, up: 180 }).y).toBeLessThan(101);
    const tall = { x: 100, y: 100, width: 10, height: 80 };
    // Diputar 90 derajat: atas huruf di kanan, jadi bawahnya di kiri.
    expect(markArea('underline', { area: tall, up: 90 }).x).toBeLessThan(101);
    expect(markArea('underline', { area: tall, up: 270 }).x).toBeCloseTo(109);
    const turned = toRun({ str: 'a', transform: [0, -10, 10, 0, 50, 700], width: 40 }, viewport);
    expect(turned?.up).toBe(90);
  });
});

describe('riwayat dan ekspor', () => {
  it('satu geseran menjadi satu langkah', () => {
    const add = (key: string | null) =>
      ({ type: 'change', update: (n: number) => n + 1, key }) as const;
    let state = { past: [] as number[], present: 0, future: [] as number[], key: null as never };
    const run = (action: Parameters<typeof reduceHistory<number>>[1]) => {
      state = reduceHistory<number>(state, action) as typeof state;
      return state.present;
    };
    [add('a'), add('a'), add('b'), add(null), add(null)].forEach(run);
    expect(state.present).toBe(5);
    expect([1, 2, 3, 4, 5].map(() => run({ type: 'undo' }))).toEqual([4, 3, 2, 0, 0]);
    expect(run({ type: 'redo' })).toBe(2);
    // Perubahan baru setelah undo membuang langkah yang dibatalkan.
    run(add(null));
    expect(state.future).toEqual([]);
  });

  it('mengirim halaman tersisa, crop, dan semua objek berurutan', () => {
    const items: Item[] = [
      { ...TEXT, x: 1.23456 },
      { ...TEXT, id: 'kosong', text: ' \n ' },
      {
        id: 'm',
        type: 'mark',
        kind: 'highlight',
        areas: [
          { x: 1, y: 2, width: 3, height: 4 },
          { x: 5, y: 6, width: 7, height: 8 },
        ],
        color: '#ffe14d',
      },
      {
        id: 'g',
        type: 'image',
        asset: 'aset',
        x: 0,
        y: 0,
        width: 9,
        height: 9,
        angle: 0,
        opacity: 1,
      },
    ];
    const crop = { x: 10, y: 10, width: 100, height: 100 };
    const numbering = {
      place: 'top-left',
      start: 1,
      withTotal: false,
      skipFirst: false,
      size: 10,
      color: '#000000',
    } as const;
    const draft = { ...withItems(items, { rotate: 90, crop, page: 3 }), numbering };
    const [page] = toPages(draft, FONTS, new Map([['aset', 'file-1']]));
    expect(page).toMatchObject({ page: 3, rotate: 90, crop });
    expect(page?.objects.map(({ type }) => type)).toEqual([
      'text',
      'rect',
      'rect',
      'image',
      'text',
    ]);
    expect(page?.objects[0]).toMatchObject({ x: 1.23, text: 'HHH' });
    expect(page?.objects[1]).toMatchObject({ multiply: true });
    expect(page?.objects[3]).toMatchObject({ file_id: 'file-1' });
  });

  it('melewati sampul saat memberi nomor', () => {
    const numbering = { ...NEW_NUMBERING, withTotal: true, skipFirst: true };
    const numbers = (pages: number) => {
      const draft = { ...newDraft(Array.from({ length: pages }, () => PAGE)), numbering };
      return draft.sheets.map((_, index) => pageStamps(draft, index, FONTS)[0]?.text);
    };
    expect(numbers(3)).toEqual([undefined, '1 / 2', '2 / 2']);
    expect(numbers(1)).toEqual(['1 / 1']);
  });

  it('menyalin gambar ke halaman lain tanpa keluar dari tepinya', () => {
    const item: ImageItem = {
      id: 'g',
      type: 'image',
      asset: 'ttd',
      x: 500,
      y: 760,
      width: 100,
      height: 40,
      angle: 0,
      opacity: 1,
    };
    expect(placeOn(item, PAGE, PAGE)).toMatchObject({ x: 500, y: 760, width: 100, height: 40 });
    // Tetap di sudut kanan bawah di halaman mendatar, dan mengecil di halaman yang sangat sempit.
    expect(placeOn(item, PAGE, { width: 800, height: 600 })).toMatchObject({ x: 700, y: 560 });
    expect(placeOn(item, PAGE, { width: 50, height: 600 })).toMatchObject({
      x: 0,
      y: 580,
      width: 50,
      height: 20,
    });
  });

  it('membersihkan teks tempelan', () => {
    expect(cleanText('a\r\nb\tc\u0000d')).toBe('a\nb    cd');
    expect(cleanText('e\u0301')).toBe('é');
  });
});
