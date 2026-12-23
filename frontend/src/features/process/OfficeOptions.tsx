import { useState } from 'react';
import { Link } from 'react-router';
import type { NumberFormat } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { Choice } from './Choice';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

const OFFICE_TO_PDF = ['docx-to-pdf', 'xlsx-to-pdf', 'pptx-to-pdf'] as const;
type OfficeTool = (typeof OFFICE_TO_PDF)[number];

export const isOfficeToPdf = (toolId: string): toolId is OfficeTool =>
  (OFFICE_TO_PDF as readonly string[]).includes(toolId);

export function OfficeToPdf({
  toolId,
  disabled,
  onRun,
}: Pick<OptionsProps, 'disabled' | 'onRun'> & { toolId: OfficeTool }) {
  const { office } = useText();
  return (
    <>
      <h2 className="font-bold">{office.ready}</h2>
      <Notes title={office.notesTitle} items={office.toPdfNotes[toolId]} />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: toolId })}>
        {office.toPdf}
      </RunButton>
    </>
  );
}

/** Hasil rekonstruksi tidak selalu cocok; ini jalan keluar yang mempertahankan tampilan. */
function PictureAlternative() {
  const { office } = useText();
  return (
    <p className="mt-4 text-sm leading-relaxed text-muted">
      {office.exactQuestion}{' '}
      <Link
        to="/tools/pdf-to-image"
        className="font-semibold text-brand underline underline-offset-2"
      >
        {office.exactLink}
      </Link>{' '}
      {office.exactNote}
    </p>
  );
}

export function PdfToWord({ disabled, onRun }: OptionsProps) {
  const { office } = useText();
  return (
    <>
      <h2 className="font-bold">{office.word.title}</h2>
      <Notes title={office.notIdentical} items={office.word.notes} />
      <PictureAlternative />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'pdf-to-docx' })}>
        {office.word.run}
      </RunButton>
    </>
  );
}

export function PdfToPowerPoint({ disabled, onRun }: OptionsProps) {
  const { office } = useText();
  return (
    <>
      <h2 className="font-bold">{office.powerpoint.title}</h2>
      <Notes title={office.notIdentical} items={office.powerpoint.notes} />
      <PictureAlternative />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'pdf-to-pptx' })}>
        {office.powerpoint.run}
      </RunButton>
    </>
  );
}

const NUMBERS: NumberFormat[] = ['auto', 'indonesian', 'english'];

export function PdfToExcel({ disabled, onRun }: OptionsProps) {
  const { excel } = useText().office;
  const [numbers, setNumbers] = useState<NumberFormat>('auto');
  return (
    <>
      <Choice
        legend={excel.numbersLegend}
        name="angka"
        value={numbers}
        options={NUMBERS}
        texts={excel.numbers}
        disabled={disabled}
        onChange={setNumbers}
      />
      <Notes title={excel.title} items={excel.notes} />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'pdf-to-xlsx', numbers })}>
        {excel.run}
      </RunButton>
    </>
  );
}
