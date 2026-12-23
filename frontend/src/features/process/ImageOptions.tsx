import { useState } from 'react';
import type { ImageFormat, PageSize } from '../../lib/api';
import type { UploadItem } from '../upload/useUploadJob';
import { Choice } from './Choice';
import { countPages, parseRanges } from './pageRanges';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

const SIZES: { value: PageSize; title: string; detail: string }[] = [
  {
    value: 'fit',
    title: 'Ikuti gambar',
    detail: 'Halaman seukuran bentuk gambar, tanpa tepi putih.',
  },
  {
    value: 'a4',
    title: 'Kertas A4',
    detail: 'Tegak atau mendatar mengikuti gambar, dengan margin untuk dicetak.',
  },
];

export function ImagesToPdf({
  items,
  disabled,
  onRun,
}: Pick<OptionsProps, 'disabled' | 'onRun'> & { items: UploadItem[] }) {
  const [size, setSize] = useState<PageSize>('fit');
  const ids = items.flatMap((item) => (item.fileId ? [item.fileId] : []));
  const unfinished = items.some(({ state }) => state === 'waiting' || state === 'uploading');
  return (
    <>
      <Choice
        legend="Ukuran halaman"
        name="ukuran-halaman"
        value={size}
        options={SIZES}
        disabled={disabled}
        onChange={setSize}
      />
      {ids.length > 1 && (
        <p className="mt-4 text-sm text-muted">
          Satu gambar menjadi satu halaman, dari file paling atas ke paling bawah. Geser file untuk
          mengubah urutannya.
        </p>
      )}
      <RunButton
        disabled={disabled || unfinished || ids.length === 0}
        onClick={() => onRun({ tool: 'image-to-pdf', file_ids: ids, page_size: size })}
      >
        {ids.length > 1 ? `Jadikan PDF ${ids.length} halaman` : 'Jadikan PDF'}
      </RunButton>
    </>
  );
}

const FORMATS: { value: ImageFormat; title: string; detail: string }[] = [
  { value: 'jpeg', title: 'JPG', detail: 'File lebih kecil. Cocok untuk foto dan berbagi.' },
  { value: 'png', title: 'PNG', detail: 'Tanpa kompresi yang merusak. Teks tetap tajam.' },
];
type Dpi = '96' | '150' | '300';
const RESOLUTIONS: { value: Dpi; title: string; detail: string }[] = [
  { value: '96', title: 'Layar', detail: '96 dpi. Ringan untuk dikirim.' },
  { value: '150', title: 'Standar', detail: '150 dpi. Nyaman dibaca saat diperbesar.' },
  { value: '300', title: 'Cetak', detail: '300 dpi. File paling besar.' },
];

export function PdfToImages({ pdf, limits, disabled, onRun }: OptionsProps) {
  const [format, setFormat] = useState<ImageFormat>('jpeg');
  const [dpi, setDpi] = useState<Dpi>('150');
  const [text, setText] = useState('');
  const pages = pdf?.numPages ?? 0;
  const parsed = text.trim() === '' ? { ranges: [], error: undefined } : parseRanges(text, pages);
  const count = parsed.ranges?.length ? countPages(parsed.ranges) : pages;
  const error =
    parsed.error ??
    (count > limits.max_output_files
      ? `Paling banyak ${limits.max_output_files} halaman sekali ekspor. Isi halaman yang diperlukan saja.`
      : null);
  return (
    <div className="space-y-6">
      <Choice
        legend="Format gambar"
        name="format"
        value={format}
        options={FORMATS}
        disabled={disabled}
        onChange={setFormat}
      />
      <Choice
        legend="Resolusi"
        name="resolusi"
        value={dpi}
        options={RESOLUTIONS}
        disabled={disabled}
        onChange={setDpi}
      />
      <label className="block font-semibold">
        Halaman (kosongkan untuk semua)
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
        {error ?? `${count} dari ${pages} halaman akan menjadi gambar.`} Hasilnya gambar, bukan
        dokumen Office editable.
      </p>
      <RunButton
        disabled={disabled || error !== null}
        onClick={() =>
          parsed.ranges &&
          onRun({ tool: 'pdf-to-image', format, dpi: Number(dpi), ranges: parsed.ranges })
        }
      >
        Ekspor gambar
      </RunButton>
    </div>
  );
}
