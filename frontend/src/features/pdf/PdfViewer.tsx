import { ChevronLeft, ChevronRight, Maximize, X, ZoomIn, ZoomOut } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { useText } from '../../lib/i18n';
import { formatSize } from '../upload/files';
import { PageCanvas } from './PageCanvas';
import type { PdfSource } from './pdf';
import { usePdf } from './usePdf';

interface Props {
  name: string;
  size: number;
  source: PdfSource;
  onClose: () => void;
}

const ZOOMS = [1, 1.25, 1.5, 2, 3, 4];
const POINTS_TO_MM = 25.4 / 72;

function Control(props: {
  label: string;
  disabled?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={props.label}
      title={props.label}
      disabled={props.disabled}
      onClick={props.onClick}
      className="grid size-11 cursor-pointer place-items-center rounded-lg text-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
    >
      {props.children}
    </button>
  );
}

export function PdfViewer({ name, size, source, onClose }: Props) {
  const t = useText();
  const dialog = useRef<HTMLDialogElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  const strip = useRef<HTMLOListElement>(null);
  const { document: pdf, error } = usePdf(source);
  const [page, setPage] = useState(1);
  const [zoom, setZoom] = useState(0);
  const [box, setBox] = useState({ width: 0, height: 0 });
  const [paper, setPaper] = useState<string | null>(null);
  const count = pdf?.numPages ?? 0;

  useEffect(() => {
    // Tanpa close() saat dibersihkan: event close-nya akan ikut menutup pratinjau yang baru dibuka.
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);

  useEffect(() => {
    const element = stage.current;
    if (!element) return;
    const observer = new ResizeObserver(() =>
      setBox({ width: element.clientWidth - 32, height: element.clientHeight - 32 }),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    let active = true;
    pdf
      ?.getPage(page)
      .then((current) => {
        const { width, height } = current.getViewport({ scale: 1 });
        const mm = (points: number) => Math.round(points * POINTS_TO_MM);
        if (active) setPaper(`${mm(width)} × ${mm(height)} mm`);
      })
      .catch(() => {
        if (active) setPaper(null);
      });
    return () => {
      active = false;
    };
  }, [pdf, page]);

  const go = (next: number) => {
    const target = Math.min(Math.max(next, 1), Math.max(count, 1));
    setPage(target);
    strip.current?.children[target - 1]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.target instanceof HTMLInputElement) return;
    if (event.key === 'ArrowRight' || event.key === 'PageDown') go(page + 1);
    else if (event.key === 'ArrowLeft' || event.key === 'PageUp') go(page - 1);
    else return;
    event.preventDefault();
  };

  return (
    <dialog
      ref={dialog}
      aria-label={t.common.preview(name)}
      onClose={onClose}
      onKeyDown={onKeyDown}
      className="m-auto h-[94dvh] max-h-none w-[min(72rem,96vw)] max-w-none overflow-hidden rounded-2xl border border-line bg-canvas text-ink backdrop:bg-black/60"
    >
      <div className="flex h-full flex-col">
        <header className="flex items-center gap-3 border-b border-line bg-surface py-2 pr-2 pl-5">
          <div className="mr-auto min-w-0">
            <h2 className="truncate font-bold">{name}</h2>
            <p className="truncate text-sm text-muted">
              {[formatSize(size, t), count > 0 && t.common.pages(count), paper]
                .filter(Boolean)
                .join(' · ')}
            </p>
          </div>
          <Control label={t.viewer.close} onClick={() => dialog.current?.close()}>
            <X size={20} aria-hidden />
          </Control>
        </header>

        <div className="flex min-h-0 flex-1 flex-col-reverse sm:flex-row">
          {pdf && (
            <ol
              ref={strip}
              aria-label={t.viewer.pageList}
              className="flex shrink-0 gap-2 overflow-auto border-line bg-surface p-3 max-sm:border-t sm:w-36 sm:flex-col sm:border-r"
            >
              {Array.from({ length: count }, (_, index) => index + 1).map((number) => (
                <li key={number} className="shrink-0">
                  <button
                    type="button"
                    aria-label={t.viewer.openPage(number)}
                    aria-current={number === page ? 'page' : undefined}
                    onClick={() => go(number)}
                    className={`flex cursor-pointer flex-col items-center gap-1 rounded-lg border-2 p-1.5 text-xs font-semibold sm:w-full ${
                      number === page ? 'border-brand bg-brand/10' : 'border-transparent'
                    }`}
                  >
                    <PageCanvas
                      document={pdf}
                      page={number}
                      width={72}
                      height={84}
                      label={t.viewer.page(number)}
                    />
                    {number}
                  </button>
                </li>
              ))}
            </ol>
          )}
          <div ref={stage} className="min-h-0 min-w-0 flex-1 overflow-auto">
            {/* Lebar mengikuti isi supaya halaman yang diperbesar bisa digulir ke semua sisi. */}
            <div className="grid min-h-full w-max min-w-full place-items-center p-4">
              {error ? (
                <p role="alert" className="max-w-xs text-center">
                  {error(t)}
                </p>
              ) : pdf && box.width > 0 ? (
                <PageCanvas
                  document={pdf}
                  page={page}
                  width={box.width}
                  height={box.height}
                  zoom={ZOOMS[zoom]}
                  label={t.viewer.pageOf(page, count)}
                />
              ) : (
                <p role="status" className="text-muted">
                  {t.viewer.opening}
                </p>
              )}
            </div>
          </div>
        </div>

        {pdf && (
          <footer className="flex flex-wrap items-center justify-center gap-x-4 border-t border-line bg-surface px-3 py-1">
            <div className="flex items-center">
              <Control label={t.viewer.previous} disabled={page <= 1} onClick={() => go(page - 1)}>
                <ChevronLeft size={20} aria-hidden />
              </Control>
              <label className="flex items-center gap-2 text-sm font-semibold tabular-nums">
                <span className="sr-only">{t.viewer.pageNumber}</span>
                <input
                  type="number"
                  min={1}
                  max={count}
                  value={page}
                  onChange={(event) => {
                    if (event.target.valueAsNumber >= 1) go(event.target.valueAsNumber);
                  }}
                  className="h-9 w-16 rounded-lg border border-line bg-canvas text-center"
                />
                / {count}
              </label>
              <Control label={t.viewer.next} disabled={page >= count} onClick={() => go(page + 1)}>
                <ChevronRight size={20} aria-hidden />
              </Control>
            </div>
            <div className="flex items-center">
              <Control
                label={t.viewer.zoomOut}
                disabled={zoom === 0}
                onClick={() => setZoom(zoom - 1)}
              >
                <ZoomOut size={20} aria-hidden />
              </Control>
              <span className="w-14 text-center text-sm font-semibold tabular-nums">
                {Math.round((ZOOMS[zoom] ?? 1) * 100)}%
              </span>
              <Control
                label={t.viewer.zoomIn}
                disabled={zoom === ZOOMS.length - 1}
                onClick={() => setZoom(zoom + 1)}
              >
                <ZoomIn size={20} aria-hidden />
              </Control>
              <Control label={t.viewer.fit} disabled={zoom === 0} onClick={() => setZoom(0)}>
                <Maximize size={18} aria-hidden />
              </Control>
            </div>
          </footer>
        )}
      </div>
    </dialog>
  );
}
