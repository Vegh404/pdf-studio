import { X } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { useText } from '../../lib/i18n';
import { formatSize } from '../upload/files';

interface Props {
  name: string;
  size: number;
  source: string;
  onClose: () => void;
}

export function ImageViewer({ name, size, source, onClose }: Props) {
  const t = useText();
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);
  return (
    <dialog
      ref={dialog}
      aria-label={t.common.preview(name)}
      onClose={onClose}
      className="m-auto max-h-[94dvh] w-[min(64rem,96vw)] max-w-none overflow-hidden rounded-2xl border border-line bg-canvas text-ink backdrop:bg-black/60"
    >
      <header className="flex items-center gap-3 border-b border-line bg-surface py-2 pr-2 pl-5">
        <div className="mr-auto min-w-0">
          <h2 className="truncate font-bold">{name}</h2>
          <p className="text-sm text-muted">{formatSize(size, t)}</p>
        </div>
        <button
          type="button"
          aria-label={t.viewer.close}
          onClick={() => dialog.current?.close()}
          className="grid size-11 cursor-pointer place-items-center rounded-lg text-muted hover:text-ink"
        >
          <X size={20} aria-hidden />
        </button>
      </header>
      <div className="grid place-items-center p-4">
        <img src={source} alt={name} className="max-h-[80dvh] max-w-full bg-white object-contain" />
      </div>
    </dialog>
  );
}
