import { useEffect, useRef, useState, type PointerEvent } from 'react';
import { useText } from '../../lib/i18n';
import { areaAround, type Point } from './geometry';
import { inkPoints } from './Shapes';

const SIZE = { width: 480, height: 200 };
const PEN = 3.5;
const MARGIN = 6;
/** Cukup tajam untuk dicetak pada ukuran tanda tangan biasa. */
const DENSITY = 4;
const INKS = ['#111a36', '#1d3fbf'] as const;

/** Mengubah goresan menjadi PNG transparan yang dipotong pas di tepinya. */
async function toPicture(strokes: Point[][], color: string): Promise<File | null> {
  const area = areaAround(strokes.flat());
  const canvas = document.createElement('canvas');
  canvas.width = Math.ceil((area.width + MARGIN * 2) * DENSITY);
  canvas.height = Math.ceil((area.height + MARGIN * 2) * DENSITY);
  const pen = canvas.getContext('2d');
  if (!pen) return null;
  pen.scale(DENSITY, DENSITY);
  pen.translate(MARGIN - area.x, MARGIN - area.y);
  pen.strokeStyle = color;
  pen.lineWidth = PEN;
  pen.lineCap = 'round';
  pen.lineJoin = 'round';
  for (const [first, ...rest] of strokes) {
    if (!first) continue;
    pen.beginPath();
    pen.moveTo(first.x, first.y);
    if (rest.length === 0) pen.lineTo(first.x + 0.01, first.y);
    rest.forEach(({ x, y }) => pen.lineTo(x, y));
    pen.stroke();
  }
  const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'));
  return blob && new File([blob], 'signature.png', { type: 'image/png' });
}

interface Props {
  onDone: (file: File) => void;
  onUpload: () => void;
  onClose: () => void;
}

export function SignatureDialog({ onDone, onUpload, onClose }: Props) {
  const { editor } = useText();
  const dialog = useRef<HTMLDialogElement>(null);
  const [strokes, setStrokes] = useState<Point[][]>([]);
  const [drawing, setDrawing] = useState(false);
  const [color, setColor] = useState<string>(INKS[0]);

  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);

  const locate = (event: PointerEvent<SVGSVGElement>): Point => {
    const bounds = event.currentTarget.getBoundingClientRect();
    return {
      x: ((event.clientX - bounds.left) / bounds.width) * SIZE.width,
      y: ((event.clientY - bounds.top) / bounds.height) * SIZE.height,
    };
  };
  const button = 'min-h-11 cursor-pointer rounded-xl px-4 font-bold disabled:opacity-50';

  return (
    <dialog
      ref={dialog}
      aria-label={editor.signature.title}
      onClose={onClose}
      // Escape di sini tidak boleh ikut menutup editor.
      onKeyDown={(event) => event.stopPropagation()}
      className="m-auto w-[min(34rem,94vw)] rounded-2xl border border-line bg-surface p-5 text-ink backdrop:bg-black/60"
    >
      <h2 className="text-lg font-bold">{editor.signature.title}</h2>
      <p className="mt-1 text-sm text-muted">{editor.signature.hint}</p>
      <svg
        role="img"
        aria-label={editor.signature.pad}
        viewBox={`0 0 ${SIZE.width} ${SIZE.height}`}
        className="mt-4 w-full cursor-crosshair touch-none rounded-xl border-2 border-dashed border-line bg-white"
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId);
          const at = locate(event);
          setDrawing(true);
          setStrokes((current) => [...current, [at]]);
        }}
        onPointerMove={(event) => {
          if (!drawing) return;
          const at = locate(event);
          setStrokes((current) => [...current.slice(0, -1), [...(current.at(-1) ?? []), at]]);
        }}
        onPointerUp={() => setDrawing(false)}
        onPointerCancel={() => setDrawing(false)}
      >
        {strokes.map((stroke, index) => (
          <polyline
            key={index}
            points={inkPoints(stroke)}
            fill="none"
            stroke={color}
            strokeWidth={PEN}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        ))}
      </svg>
      <div className="mt-3 flex flex-wrap items-center gap-2">
        {INKS.map((ink, index) => (
          <button
            key={ink}
            type="button"
            aria-label={editor.signature.inks[index]}
            aria-pressed={ink === color}
            onClick={() => setColor(ink)}
            className={`grid size-11 cursor-pointer place-items-center rounded-lg border-2 ${
              ink === color ? 'border-brand' : 'border-transparent'
            }`}
          >
            <span
              className="size-6 rounded-full outline-1 outline-line"
              style={{ background: ink }}
            />
          </button>
        ))}
        <button
          type="button"
          disabled={strokes.length === 0}
          onClick={() => setStrokes([])}
          className={`${button} ml-auto text-muted hover:text-ink`}
        >
          {editor.signature.clear}
        </button>
        <button type="button" onClick={onUpload} className={`${button} text-brand hover:underline`}>
          {editor.signature.upload}
        </button>
      </div>
      <p className="mt-3 text-sm leading-relaxed text-muted">{editor.signature.note}</p>
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={() => dialog.current?.close()}
          className={`${button} text-muted hover:text-ink`}
        >
          {editor.signature.cancel}
        </button>
        <button
          type="button"
          disabled={strokes.length === 0}
          onClick={() => void toPicture(strokes, color).then((file) => file && onDone(file))}
          className={`${button} bg-brand text-on-brand`}
        >
          {editor.signature.use}
        </button>
      </div>
    </dialog>
  );
}
