import { Copy, RotateCcw, RotateCw, Trash2 } from 'lucide-react';
import { useRef, useState, type ReactNode } from 'react';
import { SortableArea, SortableItem } from '../../components/Sortable';
import { useText } from '../../lib/i18n';
import { PageCanvas } from '../pdf/PageCanvas';
import type { PdfDocument } from '../pdf/pdf';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

interface Sheet {
  id: string;
  page: number;
  rotate: number;
}

const original = (pages: number): Sheet[] =>
  Array.from({ length: pages }, (_, index) => ({
    id: `asli-${index + 1}`,
    page: index + 1,
    rotate: 0,
  }));

function Action(props: {
  label: string;
  disabled: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={props.label}
      title={props.label}
      disabled={props.disabled}
      onClick={props.onClick}
      className="grid size-9 cursor-pointer place-items-center rounded-lg text-muted hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
    >
      {props.children}
    </button>
  );
}

export function OrganizeOptions(props: OptionsProps) {
  if (!props.pdf) return null;
  return <Board {...props} pdf={props.pdf} />;
}

function Board({ pdf, limits, disabled, onRun }: OptionsProps & { pdf: PdfDocument }) {
  const t = useText();
  const [sheets, setSheets] = useState(() => original(pdf.numPages));
  const copies = useRef(0);
  const changed =
    sheets.length !== pdf.numPages ||
    sheets.some((sheet, index) => sheet.page !== index + 1 || sheet.rotate !== 0);
  const full = sheets.length >= limits.max_pages_per_job;

  const turn = (degrees: number, id?: string) =>
    setSheets((current) =>
      current.map((sheet) =>
        id === undefined || sheet.id === id
          ? { ...sheet, rotate: (sheet.rotate + degrees) % 360 }
          : sheet,
      ),
    );
  const duplicate = (index: number) =>
    setSheets((current) => {
      const sheet = current[index];
      if (!sheet) return current;
      copies.current += 1;
      const copy = { ...sheet, id: `salinan-${copies.current}` };
      return current.toSpliced(index + 1, 0, copy);
    });
  const move = (from: number, to: number) =>
    setSheets((current) => {
      const next = [...current];
      next.splice(to, 0, ...next.splice(from, 1));
      return next;
    });
  const textButton =
    'min-h-11 cursor-pointer text-sm font-bold text-brand hover:underline disabled:cursor-not-allowed disabled:opacity-40';

  return (
    <>
      <div className="flex flex-wrap items-center gap-x-5">
        <h2 className="mr-auto font-bold">
          {t.common.pages(sheets.length)}
          {sheets.length !== pdf.numPages && (
            <span className="font-normal text-muted">{t.organize.from(pdf.numPages)}</span>
          )}
        </h2>
        <button type="button" disabled={disabled} onClick={() => turn(90)} className={textButton}>
          {t.organize.rotateAll}
        </button>
        <button
          type="button"
          disabled={disabled || !changed}
          onClick={() => setSheets(original(pdf.numPages))}
          className={textButton}
        >
          {t.organize.restore}
        </button>
      </div>
      <SortableArea ids={sheets.map(({ id }) => id)} onMove={move}>
        <ol
          aria-label={t.organize.order}
          className="mt-3 grid grid-cols-[repeat(auto-fill,minmax(9.5rem,1fr))] gap-3"
        >
          {sheets.map((sheet, index) => (
            <SortableItem
              key={sheet.id}
              id={sheet.id}
              label={t.organize.item(sheet.page, index + 1)}
              disabled={disabled}
              className="rounded-xl border border-line p-2"
            >
              {(handle) => (
                <>
                  <div className="flex items-center justify-between">
                    {handle}
                    <span className="ml-auto pr-2 text-sm font-semibold">
                      {t.organize.pageShort(sheet.page)}
                    </span>
                  </div>
                  <div className="grid place-items-center py-1">
                    <PageCanvas
                      document={pdf}
                      page={sheet.page}
                      rotate={sheet.rotate}
                      width={124}
                      height={140}
                      label={t.organize.rotated(sheet.page, sheet.rotate)}
                    />
                  </div>
                  <div className="flex justify-between">
                    <Action
                      label={t.organize.rotateLeft(sheet.page)}
                      disabled={disabled}
                      onClick={() => turn(270, sheet.id)}
                    >
                      <RotateCcw size={17} aria-hidden />
                    </Action>
                    <Action
                      label={t.organize.rotateRight(sheet.page)}
                      disabled={disabled}
                      onClick={() => turn(90, sheet.id)}
                    >
                      <RotateCw size={17} aria-hidden />
                    </Action>
                    <Action
                      label={t.organize.duplicate(sheet.page)}
                      disabled={disabled || full}
                      onClick={() => duplicate(index)}
                    >
                      <Copy size={17} aria-hidden />
                    </Action>
                    <Action
                      label={t.organize.remove(sheet.page)}
                      disabled={disabled || sheets.length === 1}
                      onClick={() => setSheets(sheets.filter(({ id }) => id !== sheet.id))}
                    >
                      <Trash2 size={17} aria-hidden />
                    </Action>
                  </div>
                </>
              )}
            </SortableItem>
          ))}
        </ol>
      </SortableArea>
      <RunButton
        disabled={disabled || !changed}
        onClick={() =>
          onRun({ tool: 'organize', pages: sheets.map(({ page, rotate }) => ({ page, rotate })) })
        }
      >
        {t.organize.run}
      </RunButton>
    </>
  );
}
