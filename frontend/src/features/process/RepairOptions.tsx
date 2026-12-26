import { useText } from '../../lib/i18n';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

/** Tanpa pratinjau, karena file yang rusak belum tentu bisa dibuka browser. */
export function RepairOptions({ disabled, onRun }: Pick<OptionsProps, 'disabled' | 'onRun'>) {
  const t = useText();
  return (
    <>
      <p className="text-lg font-bold">{t.repair.ready}</p>
      <Notes title={t.office.notesTitle} items={t.repair.notes} />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'repair' })}>
        {t.repair.run}
      </RunButton>
    </>
  );
}
