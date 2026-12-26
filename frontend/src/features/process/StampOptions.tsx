import { ChevronLeft, ChevronRight } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { useText } from '../../lib/i18n';
import { useFonts } from '../editor/fonts';
import type { Size } from '../editor/geometry';
import { NumberingFields, WatermarkFields } from '../editor/Inspector';
import {
  cleanText,
  NEW_NUMBERING,
  NEW_WATERMARK,
  newDraft,
  toPages,
  unsupportedCharacters,
  usedFonts,
  type Draft,
} from '../editor/model';
import { SheetPreview } from '../editor/SheetPreview';
import type { PdfDocument } from '../pdf/pdf';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';
import { WithPages } from './WithPages';

const PREVIEW = { width: 264, height: 360 };
const NO_PICTURES = new Map<string, { url: string }>();

interface StampProps extends Pick<OptionsProps, 'disabled' | 'onRun'> {
  tool: 'watermark' | 'page-numbers';
  pdf: PdfDocument;
  sizes: Size[];
  stamp: Partial<Draft>;
  /** Belum ada yang bisa ditambahkan. */
  empty?: boolean;
  notes: string[];
  run: string;
  children: ReactNode;
}

/** Tambahan yang sama untuk semua halaman, dengan pratinjau yang langsung mengikuti isian. */
function Stamp(props: StampProps) {
  const { tool, pdf, sizes, stamp, empty = false, notes, run, disabled, onRun, children } = props;
  const t = useText();
  const [blank] = useState(() => newDraft(sizes));
  const [index, setIndex] = useState(0);
  const draft: Draft = { ...blank, ...stamp };
  const ids = usedFonts(draft);
  const { fonts, failed, retry } = useFonts(ids);
  const unsupported = unsupportedCharacters(draft, fonts);
  const ready = !empty && unsupported.length === 0 && ids.every((id) => fonts[id]);
  const count = sizes.length;
  const step =
    'grid size-11 cursor-pointer place-items-center rounded-lg text-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40';

  return (
    <>
      <div className="grid gap-6 sm:grid-cols-[auto_1fr]">
        <div>
          <SheetPreview
            pdf={pdf}
            draft={draft}
            index={index}
            fonts={fonts}
            pictures={NO_PICTURES}
            label={t.viewer.page(index + 1)}
            {...PREVIEW}
          />
          {count > 1 && (
            <div className="mt-2 flex items-center justify-center gap-2">
              <button
                type="button"
                aria-label={t.viewer.previous}
                disabled={index === 0}
                onClick={() => setIndex(index - 1)}
                className={step}
              >
                <ChevronLeft size={20} aria-hidden />
              </button>
              <span aria-live="polite" className="text-sm font-semibold tabular-nums">
                {index + 1} / {count}
              </span>
              <button
                type="button"
                aria-label={t.viewer.next}
                disabled={index === count - 1}
                onClick={() => setIndex(index + 1)}
                className={step}
              >
                <ChevronRight size={20} aria-hidden />
              </button>
            </div>
          )}
        </div>
        <fieldset disabled={disabled} className="min-w-0">
          {children}
        </fieldset>
      </div>
      {unsupported.length > 0 && (
        <p role="alert" className="mt-4 font-semibold text-danger">
          {t.editor.unsupported(unsupported.slice(0, 5).join(' '))}
        </p>
      )}
      {failed && (
        <p role="alert" className="mt-4 font-semibold text-danger">
          {t.editor.fontsFailed}{' '}
          <button
            type="button"
            onClick={retry}
            className="cursor-pointer font-bold text-brand underline"
          >
            {t.tools.retry}
          </button>
        </p>
      )}
      <Notes title={t.office.notesTitle} items={notes} />
      <RunButton
        disabled={disabled || !ready}
        onClick={() => onRun({ tool, pages: toPages(draft, fonts, new Map()) })}
      >
        {run}
      </RunButton>
    </>
  );
}

export function WatermarkOptions({ pdf, ...rest }: OptionsProps) {
  const t = useText();
  const [value, setValue] = useState({ ...NEW_WATERMARK, text: t.watermark.examples[0] ?? '' });
  return (
    <WithPages pdf={pdf}>
      {(ready, sizes) => (
        <Stamp
          {...rest}
          tool="watermark"
          pdf={ready}
          sizes={sizes}
          stamp={{ watermark: value }}
          empty={!value.text.trim()}
          notes={t.watermark.notes}
          run={t.watermark.run}
        >
          <div
            role="group"
            aria-label={t.watermark.examplesLabel}
            className="mb-3 flex flex-wrap gap-2"
          >
            {t.watermark.examples.map((text) => (
              <button
                key={text}
                type="button"
                aria-pressed={text === value.text}
                onClick={() => setValue({ ...value, text })}
                className={`min-h-11 cursor-pointer rounded-xl border-2 px-3 text-sm font-semibold ${
                  text === value.text ? 'border-brand bg-brand/8' : 'border-line'
                }`}
              >
                {text}
              </button>
            ))}
          </div>
          <WatermarkFields
            value={value}
            onChange={(next) => setValue({ ...next, text: cleanText(next.text) })}
          />
        </Stamp>
      )}
    </WithPages>
  );
}

export function PageNumberOptions({ pdf, ...rest }: OptionsProps) {
  const t = useText();
  const [value, setValue] = useState(NEW_NUMBERING);
  return (
    <WithPages pdf={pdf}>
      {(ready, sizes) => (
        <Stamp
          {...rest}
          tool="page-numbers"
          pdf={ready}
          sizes={sizes}
          stamp={{ numbering: value }}
          notes={t.pageNumbers.notes}
          run={t.pageNumbers.run}
        >
          <NumberingFields value={value} onChange={setValue} />
        </Stamp>
      )}
    </WithPages>
  );
}
