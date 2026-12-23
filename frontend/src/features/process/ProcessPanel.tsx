import { LoaderCircle } from 'lucide-react';
import type { ComponentType } from 'react';
import type { Limits, ProcessOptions } from '../../lib/api';
import type { PdfDocument, PdfSource } from '../pdf/pdf';
import { usePdf } from '../pdf/usePdf';
import type { UploadItem } from '../upload/useUploadJob';
import { CompressOptions } from './CompressOptions';
import { ImagesToPdf, PdfToImages } from './ImageOptions';
import {
  OFFICE_TO_PDF,
  OfficeToPdf,
  PdfToExcel,
  PdfToPowerPoint,
  PdfToWord,
} from './OfficeOptions';
import { OrganizeOptions } from './OrganizeOptions';
import { RunButton } from './RunButton';
import { SplitOptions } from './SplitOptions';

export interface OptionsProps {
  pdf: PdfDocument | null;
  limits: Limits;
  disabled: boolean;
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
};

interface Props {
  toolId: string;
  limits: Limits;
  items: UploadItem[];
  sourceOf: (item: UploadItem) => PdfSource | null;
  busy: boolean;
  queued: boolean;
  error: string | undefined;
  onRun: (options: ProcessOptions) => void;
}

function MergeAction({
  items,
  disabled,
  onRun,
}: Omit<OptionsProps, 'pdf' | 'limits'> & { items: UploadItem[] }) {
  const ids = items.flatMap((item) => (item.fileId ? [item.fileId] : []));
  // Menggabungkan sebagian file diam-diam akan mengejutkan, jadi semuanya harus siap dulu.
  const unfinished = items.some(({ state }) => state === 'waiting' || state === 'uploading');
  return (
    <>
      <p className="text-muted">
        {ids.length < 2
          ? 'Tambahkan minimal dua PDF untuk digabung.'
          : 'Halaman digabung dari file paling atas ke paling bawah. Geser file untuk mengubah urutannya.'}
      </p>
      <RunButton
        disabled={disabled || unfinished || ids.length < 2}
        onClick={() => onRun({ tool: 'merge', file_ids: ids })}
      >
        {ids.length < 2 ? 'Gabungkan PDF' : `Gabungkan ${ids.length} PDF`}
      </RunButton>
    </>
  );
}

function SingleFile({
  toolId,
  item,
  sourceOf,
  ...rest
}: Omit<OptionsProps, 'pdf'> & {
  toolId: string;
  item: UploadItem;
  sourceOf: Props['sourceOf'];
}) {
  const { document: pdf, error } = usePdf(sourceOf(item));
  const Form = FORMS[toolId];
  if (error) {
    return (
      <p role="alert" className="font-semibold text-organize">
        {error}
      </p>
    );
  }
  if (!pdf || !Form) {
    return (
      <p role="status" className="text-muted">
        Membaca halaman…
      </p>
    );
  }
  return <Form pdf={pdf} {...rest} />;
}

export function ProcessPanel(props: Props) {
  const { toolId, limits, items, sourceOf, busy, queued, error, onRun } = props;
  const uploaded = items.filter((item) => item.state === 'done');
  const [first] = uploaded;
  if (!first) return null;
  return (
    <section
      aria-label="Pengaturan proses"
      className="mt-6 rounded-2xl border border-line bg-surface p-5 shadow-card"
    >
      {toolId === 'merge' ? (
        <MergeAction items={items} disabled={busy} onRun={onRun} />
      ) : toolId === 'image-to-pdf' ? (
        <ImagesToPdf items={items} disabled={busy} onRun={onRun} />
      ) : toolId in OFFICE_TO_PDF ? (
        <OfficeToPdf toolId={toolId} disabled={busy} onRun={onRun} />
      ) : (
        <SingleFile
          key={first.key}
          toolId={toolId}
          item={first}
          sourceOf={sourceOf}
          limits={limits}
          disabled={busy}
          onRun={onRun}
        />
      )}
      {busy && (
        <p role="status" className="mt-4 flex items-center gap-2 font-semibold">
          <LoaderCircle size={18} aria-hidden className="animate-spin motion-reduce:animate-none" />
          {queued ? 'Menunggu giliran di server…' : 'Memproses dokumen…'}
        </p>
      )}
      {!busy && error && (
        <p role="alert" className="mt-4 font-semibold text-organize">
          {error}
        </p>
      )}
    </section>
  );
}
