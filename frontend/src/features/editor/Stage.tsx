import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';
import { useText } from '../../lib/i18n';
import { PageCanvas } from '../pdf/PageCanvas';
import type { PdfDocument } from '../pdf/pdf';
import type { Fonts } from './fonts';
import {
  areaBetween,
  clampArea,
  subtract,
  toBase,
  turn,
  turnedSize,
  type Area,
  type Box,
  type Point,
} from './geometry';
import { inkPoints, PageLayer, type Pictures } from './Shapes';
import { boxOf, canResize, moveItem, resizeItem, type Draft, type Item } from './model';

export type Gesture = 'select' | 'point' | 'area' | 'ink';

interface Props {
  pdf: PdfDocument;
  draft: Draft;
  index: number;
  fonts: Fonts;
  pictures: Pictures;
  /** Ukuran kotak yang tersedia, dalam piksel CSS. */
  room: { width: number; height: number };
  zoom: number;
  gesture: Gesture;
  ink: { color: string; width: number };
  selected: string | null;
  onSelect: (id: string | null) => void;
  /** `key` menyatukan satu geseran menjadi satu langkah undo. */
  onChange: (item: Item, key: string) => void;
  onPoint: (at: Point) => void;
  onArea: (area: Area) => void;
  onInk: (points: Point[]) => void;
}

type Active =
  | { kind: 'move' | 'resize'; item: Item; from: Point; key: string }
  | { kind: 'area'; from: Point; to: Point }
  | { kind: 'ink'; points: Point[] };

const HANDLE = 9;
/** Jarak minimal antartitik goresan, dalam point. */
const INK_STEP = 0.7;
/** Geseran yang lebih kecil dari ini dianggap ketukan, dalam piksel. */
const MIN_DRAG = 4;

function Outline(props: {
  box: Box;
  scale: number;
  onResize: ((event: PointerEvent) => void) | undefined;
}) {
  const { x, y, width, height, angle } = props.box;
  return (
    <g transform={`translate(${x} ${y}) rotate(${angle})`}>
      <rect
        width={width}
        height={height}
        vectorEffect="non-scaling-stroke"
        strokeWidth={2}
        strokeDasharray="5 3"
        className="pointer-events-none fill-none stroke-[#2446e8]"
      />
      {props.onResize && (
        <circle
          data-testid="resize"
          // Sedikit di luar kotak supaya tidak menutupi isinya.
          cx={width + HANDLE / props.scale}
          cy={height + HANDLE / props.scale}
          r={HANDLE / props.scale}
          vectorEffect="non-scaling-stroke"
          strokeWidth={2}
          className="cursor-nwse-resize touch-none fill-white stroke-[#2446e8]"
          onPointerDown={props.onResize}
        />
      )}
    </g>
  );
}

export function Stage(props: Props) {
  const { pdf, draft, index, fonts, pictures, room, zoom, gesture, ink, selected } = props;
  const t = useText();
  const surface = useRef<SVGSVGElement>(null);
  const [active, setActive] = useState<Active | null>(null);
  const sheet = draft.sheets[index];

  const selection = useRef<SVGGElement>(null);
  useEffect(() => {
    // Objek baru langsung bisa digeser dengan tombol panah.
    if (selected && document.activeElement === document.body) selection.current?.focus();
  }, [selected]);

  if (!sheet) return null;
  const { size, rotate } = sheet;
  const shown = turnedSize(size, rotate);
  const scale = Math.min(room.width / shown.width, room.height / shown.height) * zoom;

  const locate = (event: PointerEvent): Point => {
    const bounds = surface.current?.getBoundingClientRect();
    if (!bounds) return { x: 0, y: 0 };
    const x = ((event.clientX - bounds.left) / bounds.width) * shown.width;
    const y = ((event.clientY - bounds.top) / bounds.height) * shown.height;
    return toBase({ x, y }, size, rotate);
  };
  const capture = (event: PointerEvent) => surface.current?.setPointerCapture(event.pointerId);

  const grab = (event: PointerEvent, item: Item, kind: 'move' | 'resize') => {
    if (gesture !== 'select' || event.button !== 0) return;
    event.stopPropagation();
    capture(event);
    props.onSelect(item.id);
    setActive({ kind, item, from: locate(event), key: crypto.randomUUID() });
  };

  const onPointerDown = (event: PointerEvent) => {
    if (event.button !== 0 || !event.isPrimary) return;
    const at = locate(event);
    if (gesture === 'select') {
      props.onSelect(null);
      return;
    }
    // Tanpa ini fokus berpindah setelah kotak teks baru sempat mendapatkannya.
    event.preventDefault();
    if (gesture === 'point') {
      props.onPoint(at);
      return;
    }
    capture(event);
    setActive(
      gesture === 'ink' ? { kind: 'ink', points: [at] } : { kind: 'area', from: at, to: at },
    );
  };

  const onPointerMove = (event: PointerEvent) => {
    if (!active) return;
    const at = locate(event);
    if (active.kind === 'area') {
      setActive({ ...active, to: at });
    } else if (active.kind === 'ink') {
      const last = active.points.at(-1);
      if (last && Math.hypot(at.x - last.x, at.y - last.y) < INK_STEP) return;
      setActive({ ...active, points: [...active.points, at] });
    } else {
      const { item, from, key } = active;
      const by = subtract(at, from);
      if (Math.hypot(by.x, by.y) * scale < MIN_DRAG) return;
      if (active.kind === 'move') {
        props.onChange(moveItem(item, by), key);
      } else {
        const box = boxOf(item, fonts);
        const local = turn(by, -box.angle);
        const corner = { x: box.width + local.x, y: box.height + local.y };
        props.onChange(resizeItem(item, corner, fonts), key);
      }
    }
  };

  const onPointerUp = () => {
    if (active?.kind === 'ink') props.onInk(active.points);
    if (active?.kind === 'area') {
      const area = clampArea(areaBetween(active.from, active.to), size);
      if (Math.max(area.width, area.height) * scale >= MIN_DRAG) props.onArea(area);
    }
    setActive(null);
  };

  const onItemKey = (event: KeyboardEvent, item: Item) => {
    const step = event.shiftKey ? 10 : 1;
    const moves: Partial<Record<string, Point>> = {
      ArrowLeft: { x: -step, y: 0 },
      ArrowRight: { x: step, y: 0 },
      ArrowUp: { x: 0, y: -step },
      ArrowDown: { x: 0, y: step },
    };
    const by = moves[event.key];
    if (!by) return;
    event.preventDefault();
    event.stopPropagation();
    props.onChange(moveItem(item, turn(by, -rotate)), `keys-${item.id}`);
  };

  const chosen = sheet.items.find(({ id }) => id === selected);
  const [width, height] = [shown.width * scale, shown.height * scale];
  return (
    <div className="relative shrink-0" style={{ width, height }}>
      <PageCanvas
        document={pdf}
        page={sheet.page}
        rotate={rotate}
        width={width}
        height={height}
        label={t.viewer.pageOf(index + 1, draft.sheets.length)}
      />
      <PageLayer
        ref={surface}
        draft={draft}
        index={index}
        fonts={fonts}
        pictures={pictures}
        data-testid="stage"
        className={`absolute inset-0 size-full select-none ${
          gesture === 'select' ? '' : 'touch-none cursor-crosshair'
        }`}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={() => setActive(null)}
        wrap={(item, shape) => {
          const box = boxOf(item, fonts);
          return (
            <g
              ref={item.id === selected ? selection : undefined}
              role="button"
              tabIndex={gesture === 'select' ? 0 : -1}
              aria-label={t.editor.item[item.type]}
              aria-pressed={item.id === selected}
              className={`outline-none ${
                gesture === 'select' ? 'cursor-move touch-none' : 'pointer-events-none'
              }`}
              onFocus={() => props.onSelect(item.id)}
              onKeyDown={(event) => onItemKey(event, item)}
              onPointerDown={(event) => grab(event, item, 'move')}
            >
              {shape}
              {/* Memudahkan mengenai huruf tipis dan garis pendek. */}
              {item.type === 'ink' ? (
                <polyline
                  points={inkPoints(item.points)}
                  fill="none"
                  stroke="transparent"
                  strokeWidth={Math.max(item.width, 14 / scale)}
                  strokeLinecap="round"
                />
              ) : (
                <rect
                  width={box.width}
                  height={box.height}
                  transform={`translate(${box.x} ${box.y}) rotate(${box.angle})`}
                  fill="transparent"
                />
              )}
            </g>
          );
        }}
      >
        {chosen && gesture === 'select' && (
          <Outline
            box={boxOf(chosen, fonts)}
            scale={scale}
            onResize={canResize(chosen) ? (event) => grab(event, chosen, 'resize') : undefined}
          />
        )}
        {active?.kind === 'area' && (
          <rect
            {...areaBetween(active.from, active.to)}
            vectorEffect="non-scaling-stroke"
            strokeWidth={2}
            className="fill-[#2446e8]/15 stroke-[#2446e8]"
          />
        )}
        {active?.kind === 'ink' && (
          <polyline
            points={inkPoints(active.points)}
            fill="none"
            stroke={ink.color}
            strokeWidth={ink.width}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        )}
      </PageLayer>
    </div>
  );
}
