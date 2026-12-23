import { Download, X } from 'lucide-react';
import { downloadUrl } from '../../lib/api';
import { formatSize } from './files';
import type { UploadItem } from './useUploadJob';

interface Props {
  item: UploadItem;
  jobId: string | null;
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
  'grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink';

export function FileRow({ item, jobId, onRemove }: Props) {
  const failed = item.state === 'failed';
  return (
    <li className="px-5 py-3">
      <div className="flex items-center gap-2">
        <div className="mr-auto min-w-0">
          <p className="truncate font-semibold" title={item.name}>
            {item.name}
          </p>
          <p className={`text-sm ${failed ? 'text-organize' : 'text-muted'}`}>
            {formatSize(item.size)} · {statusText(item)}
          </p>
        </div>
        {jobId && item.fileId && (
          <a
            href={downloadUrl(jobId, item.fileId)}
            download
            aria-label={`Unduh ${item.name}`}
            className={ICON_BUTTON}
          >
            <Download size={18} aria-hidden />
          </a>
        )}
        <button
          type="button"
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
    </li>
  );
}
