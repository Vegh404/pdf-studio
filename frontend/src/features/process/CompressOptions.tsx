import { useState } from 'react';
import type { CompressPreset } from '../../lib/api';
import { Choice } from './Choice';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

const PRESETS: { value: CompressPreset; title: string; detail: string }[] = [
  {
    value: 'light',
    title: 'Ringan',
    detail: 'Kualitas tetap sama. Cocok untuk dokumen teks; hasil scan jarang mengecil.',
  },
  {
    value: 'balanced',
    title: 'Seimbang',
    detail: 'Gambar disesuaikan ke 150 dpi. Tetap nyaman dibaca dan dicetak.',
  },
  {
    value: 'high',
    title: 'Tinggi',
    detail: 'Gambar disesuaikan ke 96 dpi. File paling kecil, detail gambar berkurang.',
  },
];

export function CompressOptions({ disabled, onRun }: OptionsProps) {
  const [preset, setPreset] = useState<CompressPreset>('balanced');
  return (
    <>
      <Choice
        legend="Tingkat kompresi"
        name="preset"
        value={preset}
        options={PRESETS}
        disabled={disabled}
        onChange={setPreset}
      />
      {preset !== 'light' && (
        <p className="mt-4 rounded-xl bg-edit/12 px-4 py-3 text-sm leading-relaxed">
          Preset ini menurunkan kualitas gambar dan tidak bisa dibalik dari file hasil. Simpan file
          asli Anda.
        </p>
      )}
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'compress', preset })}>
        Kompres PDF
      </RunButton>
    </>
  );
}
