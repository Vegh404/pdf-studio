import type { ComponentType } from 'react';
import { ApiError, errorMessage, type Limits, type ProcessOptions } from '../../lib/api';
import { useText, type Message } from '../../lib/i18n';
import type { PdfDocument, PdfSource } from '../pdf/pdf';
import { usePdf } from '../pdf/usePdf';
import type { UploadItem } from '../upload/useUploadJob';
import { CompressOptions } from './CompressOptions';
import { EditOptions, SignOptions } from './EditOptions';
import { ImagesToPdf, PdfToImages } from './ImageOptions';
import { OcrOptions } from './OcrOptions';
import {
  isOfficeToPdf,
  OfficeToPdf,
  PdfToExcel,
  PdfToPowerPoint,
  PdfToWord,
} from './OfficeOptions';
import { OrganizeOptions } from './OrganizeOptions';
import { LockOptions, UnlockOptions } from './PasswordOptions';
import { RepairOptions } from './RepairOptions';
import { RunButton } from './RunButton';
import { Working } from './Working';
import { SplitOptions } from './SplitOptions';
import { PageNumberOptions, WatermarkOptions } from './StampOptions';

export interface OptionsProps {
  pdf: PdfDocument | null;
  name: string;
  jobId: string | null;
  limits: Limits;
  disabled: boolean;
  completed: ProcessOptions | null;
  onRun: (options: ProcessOptions) => void;
}

const FORMS: Record<string, ComponentType<OptionsProps>> = {
  split: SplitOptions,
  organize: OrganizeOptions,
  compress: CompressOptions,
  'pdf-to-docx': PdfToWord,
  'pdf-to-xlsx': PdfToExcel,
  'pdf-to-pptx': PdfToPowerPoint,
  'pdf-to-image': PdfToImages,
  edit: EditOptions,
  sign: SignOptions,
  watermark: WatermarkOptions,
  'page-numbers': PageNumberOptions,
  lock: LockOptions,
};

interface Props {
  toolId: string;
  jobId: string | null;
  limits: Limits;
  items: UploadItem[];
  sourceOf: (item: UploadItem) => PdfSource | null;
  busy: boolean;
  queued: boolean;
  progress: number | null;
  error: Message | null;
  completed: ProcessOptions | null;
  onRun: (options: ProcessOptions) => void;
}

function MergeAction({
  items,
  disabled,
  onRun,
}: Pick<OptionsProps, 'disabled' | 'onRun'> & { items: UploadItem[] }) {
  const t = useText();
  const ids = items.flatMap((item) => (item.fileId ? [item.fileId] : []));
  // Menggabungkan sebagian file diam-diam akan mengejutkan, jadi semuanya harus siap dulu.
  const unfinished = items.some(({ state }) => state === 'waiting' || state === 'uploading');
  return (
    <>
      <p className="text-muted">{ids.length < 2 ? t.merge.needTwo : t.merge.order}</p>
      <RunButton
        disabled={disabled || unfinished || ids.length < 2}
        onClick={() => onRun({ tool: 'merge', file_ids: ids })}
      >
        {ids.length < 2 ? t.merge.run : t.merge.runCount(ids.length)}
      </RunButton>
    </>
  );
}

function SingleFile({
  toolId,
  item,
  sourceOf,
  ...rest
}: Omit<OptionsProps, 'pdf' | 'name'> & {
  toolId: string;
  item: UploadItem;
  sourceOf: Props['sourceOf'];
}) {
  const t = useText();
  const { document: pdf, error: unreadable, restricted } = usePdf(sourceOf(item));
  // Server menolak file seperti ini, jadi diberitahukan sebelum pengguna sempat menyuntingnya.
  const error = restricted ? errorMessage(new ApiError('PASSWORD_PROTECTED')) : unreadable;
  const Form = FORMS[toolId];
  if (error) {
    return (
      <p role="alert" className="font-semibold text-danger">
        {error(t)}
      </p>
    );
  }
  if (!pdf || !Form) {
    return (
      <p role="status" className="text-muted">
        {t.process.reading}
      </p>
    );
  }
  return <Form pdf={pdf} name={item.name} {...rest} />;
}

export function ProcessPanel(props: Props) {
  const t = useText();
  const {
    toolId,
    jobId,
    limits,
    items,
    sourceOf,
    busy,
    queued,
    progress,
    error,
    completed,
    onRun,
  } = props;
  const uploaded = items.filter((item) => item.state === 'done');
  const [first] = uploaded;
  if (!first) return null;
  return (
    <section
      aria-label={t.process.settings}
      className="mt-6 rounded-2xl border border-line bg-surface p-5 shadow-card"
    >
      {toolId === 'merge' ? (
        <MergeAction items={items} disabled={busy} onRun={onRun} />
      ) : toolId === 'image-to-pdf' ? (
        <ImagesToPdf items={items} disabled={busy} onRun={onRun} />
      ) : isOfficeToPdf(toolId) ? (
        <OfficeToPdf toolId={toolId} disabled={busy} onRun={onRun} />
      ) : toolId === 'ocr' ? (
        <OcrOptions limits={limits} disabled={busy} onRun={onRun} />
      ) : toolId === 'repair' ? (
        <RepairOptions disabled={busy} onRun={onRun} />
      ) : toolId === 'unlock' ? (
        <UnlockOptions disabled={busy} onRun={onRun} />
      ) : (
        <SingleFile
          key={first.key}
          toolId={toolId}
          jobId={jobId}
          item={first}
          sourceOf={sourceOf}
          limits={limits}
          disabled={busy}
          completed={completed}
          onRun={onRun}
        />
      )}
      {busy && <Working queued={queued} progress={progress} />}
      {!busy && error && (
        <p role="alert" className="mt-4 font-semibold text-danger">
          {error(t)}
        </p>
      )}
    </section>
  );
}
