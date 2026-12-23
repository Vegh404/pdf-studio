import { useState } from 'react';
import type { ImageFormat, PageSize } from '../../lib/api';
import { useText } from '../../lib/i18n';
import type { UploadItem } from '../upload/useUploadJob';
import { Choice } from './Choice';
import { countPages, parseRanges } from './pageRanges';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

const SIZES: PageSize[] = ['fit', 'a4'];

export function ImagesToPdf({
  items,
  disabled,
  onRun,
}: Pick<OptionsProps, 'disabled' | 'onRun'> & { items: UploadItem[] }) {
  const t = useText();
  const [size, setSize] = useState<PageSize>('fit');
  const ids = items.flatMap((item) => (item.fileId ? [item.fileId] : []));
  const unfinished = items.some(({ state }) => state === 'waiting' || state === 'uploading');
  return (
    <>
      <Choice
        legend={t.images.sizeLegend}
        name="ukuran-halaman"
        value={size}
        options={SIZES}
        texts={t.images.sizes}
        disabled={disabled}
        onChange={setSize}
      />
      {ids.length > 1 && <p className="mt-4 text-sm text-muted">{t.images.order}</p>}
      <RunButton
        disabled={disabled || unfinished || ids.length === 0}
        onClick={() => onRun({ tool: 'image-to-pdf', file_ids: ids, page_size: size })}
      >
        {ids.length > 1 ? t.images.toPdfCount(ids.length) : t.images.toPdf}
      </RunButton>
    </>
  );
}

const FORMATS: ImageFormat[] = ['jpeg', 'png'];
type Dpi = '96' | '150' | '300';
const RESOLUTIONS: Dpi[] = ['96', '150', '300'];

export function PdfToImages({ pdf, limits, disabled, onRun }: OptionsProps) {
  const t = useText();
  const [format, setFormat] = useState<ImageFormat>('jpeg');
  const [dpi, setDpi] = useState<Dpi>('150');
  const [text, setText] = useState('');
  const pages = pdf?.numPages ?? 0;
  const parsed = text.trim() === '' ? { ranges: [], error: undefined } : parseRanges(text, pages);
  const count = parsed.ranges?.length ? countPages(parsed.ranges) : pages;
  const error =
    parsed.error?.(t) ??
    (count > limits.max_output_files ? t.images.tooMany(limits.max_output_files) : null);
  return (
    <div className="space-y-6">
      <Choice
        legend={t.images.formatLegend}
        name="format"
        value={format}
        options={FORMATS}
        texts={t.images.formats}
        disabled={disabled}
        onChange={setFormat}
      />
      <Choice
        legend={t.images.resolutionLegend}
        name="resolusi"
        value={dpi}
        options={RESOLUTIONS}
        texts={t.images.resolutions}
        disabled={disabled}
        onChange={setDpi}
      />
      <label className="block font-semibold">
        {t.images.pagesLabel}
        <input
          value={text}
          disabled={disabled}
          onChange={(event) => setText(event.target.value)}
          placeholder="1, 3, 5-8"
          aria-describedby="hasil-gambar"
          aria-invalid={error !== null}
          className="mt-2 block h-12 w-full rounded-xl border border-line bg-canvas px-4 font-semibold"
        />
      </label>
      <p id="hasil-gambar" className={`text-sm ${error ? 'text-organize' : 'text-muted'}`}>
        {error ?? t.images.summary(count, pages)} {t.images.notEditable}
      </p>
      <RunButton
        disabled={disabled || error !== null}
        onClick={() =>
          parsed.ranges &&
          onRun({ tool: 'pdf-to-image', format, dpi: Number(dpi), ranges: parsed.ranges })
        }
      >
        {t.images.run}
      </RunButton>
    </div>
  );
}
