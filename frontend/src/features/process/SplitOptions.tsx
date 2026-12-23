import { useState } from 'react';
import type { PageRange, SplitBy } from '../../lib/api';
import { PageCanvas } from '../pdf/PageCanvas';
import { Choice } from './Choice';
import { chunkRanges, countPages, parseRanges, rangeLabel } from './pageRanges';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

type Mode = SplitBy['mode'];

const MODES: { value: Mode; title: string; detail: string }[] = [
  { value: 'every_page', title: 'Setiap halaman', detail: 'Satu file untuk setiap halaman.' },
  { value: 'ranges', title: 'Per rentang', detail: 'Setiap rentang menjadi satu file.' },
  {
    value: 'extract',
    title: 'Ambil halaman tertentu',
    detail: 'Halaman pilihan digabung menjadi satu file.',
  },
  { value: 'chunks', title: 'Per kelompok', detail: 'Bagi rata dengan jumlah halaman tetap.' },
];

const PREVIEW_LIMIT = 24;

interface Plan {
  by: SplitBy;
  /** Halaman di setiap file hasil. */
  files: PageRange[][];
}

export function SplitOptions({ pdf, limits, disabled, onRun }: OptionsProps) {
  const [mode, setMode] = useState<Mode>('every_page');
  const [text, setText] = useState('');
  const [size, setSize] = useState('2');
  const pages = pdf?.numPages ?? 0;

  const plan = (): Plan | string => {
    if (mode === 'every_page' || mode === 'chunks') {
      const each = mode === 'chunks' ? Number(size) : 1;
      if (!Number.isInteger(each) || each < 1) return 'Isi jumlah halaman per file, minimal 1.';
      const files = chunkRanges(pages, each).map((range) => [range]);
      if (files.length > limits.max_output_files) {
        return `Pembagian ini menghasilkan ${files.length} file. Batasnya ${limits.max_output_files} file, jadi perbesar kelompoknya.`;
      }
      return { by: mode === 'chunks' ? { mode, size: each } : { mode }, files };
    }
    const { ranges, error } = parseRanges(text, pages);
    if (error !== undefined) return error;
    return { by: { mode, ranges }, files: mode === 'extract' ? [ranges] : ranges.map((r) => [r]) };
  };

  const result = pdf ? plan() : null;
  const error = typeof result === 'string' ? result : null;
  const ready = result !== null && typeof result !== 'string' ? result : null;
  const needsText = mode === 'ranges' || mode === 'extract';
  const field = 'mt-2 h-12 rounded-xl border border-line bg-canvas px-4 font-semibold';

  return (
    <>
      <Choice
        legend="Cara memisah"
        name="cara-pisah"
        value={mode}
        options={MODES}
        disabled={disabled}
        onChange={setMode}
      />
      {needsText && (
        <label className="mt-5 block font-semibold">
          {mode === 'ranges' ? 'Rentang halaman' : 'Halaman yang diambil'}
          <input
            value={text}
            disabled={disabled}
            onChange={(event) => setText(event.target.value)}
            placeholder={mode === 'ranges' ? '1-5, 6-10' : '1, 3, 5-8'}
            aria-describedby="hasil-pisah"
            aria-invalid={text !== '' && error !== null}
            className={`${field} block w-full`}
          />
        </label>
      )}
      {mode === 'chunks' && (
        <label className="mt-5 block font-semibold">
          Halaman per file
          <input
            type="number"
            min={1}
            value={size}
            disabled={disabled}
            onChange={(event) => setSize(event.target.value)}
            aria-describedby="hasil-pisah"
            className={`${field} block w-32`}
          />
        </label>
      )}

      <div id="hasil-pisah" className="mt-5">
        {error && (
          <p className={needsText && text === '' ? 'text-sm text-muted' : 'text-sm text-organize'}>
            {error}
          </p>
        )}
        {ready && pdf && (
          <>
            <p className="text-sm font-semibold">
              {ready.files.length} file dari {pages} halaman
            </p>
            <ol className="mt-3 flex gap-3 overflow-x-auto pb-2" aria-label="Pratinjau hasil">
              {ready.files.slice(0, PREVIEW_LIMIT).map((ranges, index) => (
                <li
                  key={index}
                  className="flex w-28 shrink-0 flex-col items-center gap-2 rounded-xl border border-line p-2 text-center text-xs"
                >
                  <PageCanvas
                    document={pdf}
                    page={ranges[0]?.from ?? 1}
                    width={88}
                    height={100}
                    label={`Halaman pertama file ${index + 1}`}
                  />
                  <span
                    className="w-full truncate font-semibold"
                    title={ranges.map(rangeLabel).join(', ')}
                  >
                    Hal. {ranges.map(rangeLabel).join(', ')}
                  </span>
                  <span className="text-muted">{countPages(ranges)} halaman</span>
                </li>
              ))}
            </ol>
            {ready.files.length > PREVIEW_LIMIT && (
              <p className="mt-1 text-sm text-muted">
                dan {ready.files.length - PREVIEW_LIMIT} file lainnya
              </p>
            )}
          </>
        )}
      </div>
      <RunButton
        disabled={disabled || !ready}
        onClick={() => ready && onRun({ tool: 'split', by: ready.by })}
      >
        Pisahkan PDF
      </RunButton>
    </>
  );
}
