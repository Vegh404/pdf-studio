import type { RenderTask } from 'pdfjs-dist';
import { useEffect, useRef, useState } from 'react';
import { useText } from '../../lib/i18n';
import type { PdfDocument } from './pdf';

interface Props {
  document: PdfDocument;
  page: number;
  /** Putaran tambahan searah jarum jam. */
  rotate?: number;
  /** Ukuran kotak maksimal dalam piksel CSS; halaman selalu tampil utuh di dalamnya. */
  width: number;
  height: number;
  /** Perbesaran di atas ukuran pas. */
  zoom?: number;
  label: string;
}

/** Batas sisi kanvas; di atas ini beberapa browser menampilkan kanvas kosong. */
const MAX_CANVAS_SIDE = 4096;

/** Menggambar satu halaman, tetapi baru setelah mendekati area yang terlihat. */
export function PageCanvas({
  document: pdf,
  page,
  rotate = 0,
  width,
  height,
  zoom = 1,
  label,
}: Props) {
  const t = useText();
  const holder = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const [visible, setVisible] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const element = holder.current;
    if (!element) return;
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry?.isIntersecting) setVisible(true);
      },
      { rootMargin: '200px' },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!visible) return;
    let active = true;
    let task: RenderTask | undefined;
    void (async () => {
      const source = await pdf.getPage(page);
      const target = canvas.current;
      if (!active || !target) return;
      const rotation = (source.rotate + rotate) % 360;
      const natural = source.getViewport({ scale: 1, rotation });
      const fit = Math.min(width / natural.width, height / natural.height) * zoom;
      const longest = Math.max(natural.width, natural.height) * fit;
      const density = Math.min(window.devicePixelRatio || 1, MAX_CANVAS_SIDE / longest);
      const viewport = source.getViewport({ scale: fit * density, rotation });
      // Digambar di kanvas terpisah supaya tampilan lama tidak berkedip kosong.
      const buffer = document.createElement('canvas');
      buffer.width = Math.max(1, Math.floor(viewport.width));
      buffer.height = Math.max(1, Math.floor(viewport.height));
      task = source.render({ canvas: buffer, viewport });
      await task.promise;
      if (!active) return;
      target.width = buffer.width;
      target.height = buffer.height;
      target.style.width = `${natural.width * fit}px`;
      target.style.height = `${natural.height * fit}px`;
      target.getContext('2d')?.drawImage(buffer, 0, 0);
      setFailed(false);
    })().catch(() => {
      if (active) setFailed(true);
    });
    return () => {
      active = false;
      task?.cancel();
    };
  }, [visible, pdf, page, rotate, width, height, zoom]);

  return (
    <div
      ref={holder}
      className="grid shrink-0 place-items-center"
      style={{ minWidth: width, minHeight: height }}
    >
      {failed ? (
        <span className="p-2 text-center text-xs text-muted">{t.viewer.pageFailed}</span>
      ) : (
        <canvas
          ref={canvas}
          role="img"
          aria-label={label}
          width={0}
          height={0}
          className="bg-white shadow-card outline-1 outline-line"
        />
      )}
    </div>
  );
}
