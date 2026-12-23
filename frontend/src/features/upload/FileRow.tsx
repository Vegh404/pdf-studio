import { Download, Eye, X } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { downloadUrl } from '../../lib/api';
import { PageCanvas } from '../pdf/PageCanvas';
import type { PdfSource } from '../pdf/pdf';
import { PdfViewer } from '../pdf/PdfViewer';
import { usePdf } from '../pdf/usePdf';
import { formatSize } from './files';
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

function statusText({ state, progress, error }: UploadItem): string {
  switch (state) {
    case 'waiting':
      return 'Menunggu giliran';
    case 'uploading':
      return progress < 1 ? `Mengunggah ${Math.round(progress * 100)}%` : 'Memeriksa file';
    case 'done':
      return 'Terunggah';
    case 'failed':
      return error ?? 'Gagal diunggah';
  }
}

const ICON_BUTTON =
  'grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink disabled:cursor-not-allowed disabled:opacity-40';

export function FileRow({ item, jobId, source, handle, disabled, onRemove }: Props) {
  const [opened, setOpened] = useState(false);
  const { document: pdf, error: unreadable } = usePdf(source);
  const failed = item.state === 'failed' || unreadable !== null;
  const details = [
    formatSize(item.size),
    pdf && `${pdf.numPages} halaman`,
    unreadable ?? statusText(item),
  ];
  return (
    <div className="px-3 py-3 sm:px-5">
      <div className="flex items-center gap-1">
        {handle}
        {source && (
          <span className="mr-2 grid h-14 w-11 shrink-0 place-items-center overflow-hidden rounded bg-line/50">
            {pdf && <PageCanvas document={pdf} page={1} width={44} height={56} label="" />}
          </span>
        )}
        <div className="mr-auto min-w-0">
          <p className="truncate font-semibold" title={item.name}>
            {item.name}
          </p>
          <p className={`text-sm ${failed ? 'text-organize' : 'text-muted'}`}>
            {details.filter(Boolean).join(' · ')}
          </p>
        </div>
        {source && pdf && (
          <button
            type="button"
            onClick={() => setOpened(true)}
            aria-label={`Pratinjau ${item.name}`}
            className={ICON_BUTTON}
          >
            <Eye size={18} aria-hidden />
          </button>
        )}
        {jobId && item.fileId && (
          <a
            href={downloadUrl(jobId, item.fileId)}
            download
            aria-label={`Unduh ${item.name}`}
            className={`${ICON_BUTTON} max-sm:hidden`}
          >
            <Download size={18} aria-hidden />
          </a>
        )}
        <button
          type="button"
          disabled={disabled}
          onClick={onRemove}
          aria-label={`Hapus ${item.name}`}
          className={ICON_BUTTON}
        >
          <X size={18} aria-hidden />
        </button>
      </div>
      {item.state === 'uploading' && (
        <div
          role="progressbar"
          aria-label={`Progress ${item.name}`}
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
