import { useState } from 'react';
import type { CompressPreset } from '../../lib/api';
import { useText } from '../../lib/i18n';
import { Choice } from './Choice';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

const PRESETS: CompressPreset[] = ['light', 'balanced', 'high'];

export function CompressOptions({ disabled, onRun }: OptionsProps) {
  const t = useText();
  const [preset, setPreset] = useState<CompressPreset>('balanced');
  return (
    <>
      <Choice
        legend={t.compress.legend}
        name="preset"
        value={preset}
        options={PRESETS}
        texts={t.compress.presets}
        disabled={disabled}
        onChange={setPreset}
      />
      {preset !== 'light' && (
        <p className="mt-4 rounded-xl bg-edit/12 px-4 py-3 text-sm leading-relaxed">
          {t.compress.lossy}
        </p>
      )}
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'compress', preset })}>
        {t.compress.run}
      </RunButton>
    </>
  );
}
