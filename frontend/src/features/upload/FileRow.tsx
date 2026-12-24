import { Download, Eye, X } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { downloadUrl } from '../../lib/api';
import { useText, type Dictionary } from '../../lib/i18n';
import { ImageViewer } from '../pdf/ImageViewer';
import { PageCanvas } from '../pdf/PageCanvas';
import type { PdfSource } from '../pdf/pdf';
import { PdfViewer } from '../pdf/PdfViewer';
import { usePdf } from '../pdf/usePdf';
import { formatSize, isImage } from './files';
import type { UploadItem } from './useUploadJob';

interface Props {
  item: UploadItem;
  jobId: string | null;
  /** Kosong untuk file yang tidak bisa dipratinjau. */
  source: PdfSource | null;
  handle: ReactNode;
  disabled: boolean;
  onRemove: () => void;
}

function statusText({ state, progress, error }: UploadItem, t: Dictionary): string {
  switch (state) {
    case 'waiting':
      return t.upload.waiting;
    case 'uploading':
      return progress < 1 ? t.upload.uploading(Math.round(progress * 100)) : t.upload.checking;
    case 'done':
      return t.upload.done;
    case 'failed':
      return error?.(t) ?? t.upload.failed;
  }
}

const ICON_BUTTON =
  'grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink disabled:cursor-not-allowed disabled:opacity-40';

/** Alamat gambar untuk pratinjau: dari file di perangkat, atau dari server setelah dimuat ulang. */
function usePicture(item: UploadItem, jobId: string | null): string | null {
  const { file, fileId, name, state } = item;
  const shown = state === 'done' && isImage(name);
  const [local, setLocal] = useState<string | null>(null);
  useEffect(() => {
    if (!shown || !file) return;
    const url = URL.createObjectURL(file);
    // eslint-disable-next-line react-hooks/set-state-in-effect -- alamatnya harus dicabut lagi
    setLocal(url);
    return () => {
      URL.revokeObjectURL(url);
      setLocal(null);
    };
  }, [shown, file]);
  if (!shown) return null;
  if (file) return local;
  return jobId && fileId ? downloadUrl(jobId, fileId) : null;
}

export function FileRow({ item, jobId, source, handle, disabled, onRemove }: Props) {
  const t = useText();
  const [opened, setOpened] = useState(false);
  const { document: pdf, error: unreadable } = usePdf(source);
  const picture = usePicture(item, jobId);
  const failed = item.state === 'failed' || unreadable !== null;
  const details = [
    formatSize(item.size, t),
    pdf && t.common.pages(pdf.numPages),
    unreadable?.(t) ?? statusText(item, t),
  ];
  return (
    <div className="px-3 py-3 sm:px-5">
      <div className="flex items-center gap-1">
        {handle}
        {(source || picture) && (
          <span className="mr-2 grid h-14 w-11 shrink-0 place-items-center overflow-hidden rounded bg-line/50">
            {pdf && <PageCanvas document={pdf} page={1} width={44} height={56} label="" />}
            {picture && <img src={picture} alt="" className="size-full object-cover" />}
          </span>
        )}
        <div className="mr-auto min-w-0">
          <p className="truncate font-semibold" title={item.name}>
            {item.name}
          </p>
          <p className={`text-sm ${failed ? 'text-danger' : 'text-muted'}`}>
            {details.filter(Boolean).join(' · ')}
          </p>
        </div>
        {((source && pdf) || picture) && (
          <button
            type="button"
            onClick={() => setOpened(true)}
            aria-label={t.common.preview(item.name)}
            className={ICON_BUTTON}
          >
            <Eye size={18} aria-hidden />
          </button>
        )}
        {jobId && item.fileId && (
          <a
            href={downloadUrl(jobId, item.fileId)}
            download={item.name}
            aria-label={t.common.download(item.name)}
            className={`${ICON_BUTTON} max-sm:hidden`}
          >
            <Download size={18} aria-hidden />
          </a>
        )}
        <button
          type="button"
          disabled={disabled}
          onClick={onRemove}
          aria-label={t.common.remove(item.name)}
          className={ICON_BUTTON}
        >
          <X size={18} aria-hidden />
        </button>
      </div>
      {item.state === 'uploading' && (
        <div
          role="progressbar"
          aria-label={t.upload.progress(item.name)}
          aria-valuenow={Math.round(item.progress * 100)}
          aria-valuemin={0}
          aria-valuemax={100}
          className="mt-2 h-1.5 overflow-hidden rounded-full bg-line"
        >
          <div
            className="h-full origin-left rounded-full bg-brand transition-transform"
            style={{ transform: `scaleX(${item.progress})` }}
          />
        </div>
      )}
      {opened && picture && (
        <ImageViewer
          name={item.name}
          size={item.size}
          source={picture}
          onClose={() => setOpened(false)}
        />
      )}
      {opened && source && (
        <PdfViewer
          name={item.name}
          size={item.size}
          source={source}
          onClose={() => setOpened(false)}
        />
      )}
    </div>
  );
}
