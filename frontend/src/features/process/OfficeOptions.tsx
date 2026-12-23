import { useState } from 'react';
import { Link } from 'react-router';
import type { NumberFormat, ProcessOptions } from '../../lib/api';
import { Choice } from './Choice';
import { Notes } from './Notes';
import type { OptionsProps } from './ProcessPanel';
import { RunButton } from './RunButton';

interface ToPdf {
  notes: string[];
  options: ProcessOptions;
}

export const OFFICE_TO_PDF: Record<string, ToPdf> = {
  'docx-to-pdf': {
    options: { tool: 'docx-to-pdf' },
    notes: [
      'Font yang tidak tersedia di server diganti font serupa, jadi pemisahan baris dan halaman bisa bergeser.',
      'Makro tidak dijalankan. Gambar yang hanya ditautkan dari internet tidak ikut tampil.',
    ],
  },
  'xlsx-to-pdf': {
    options: { tool: 'xlsx-to-pdf' },
    notes: [
      'Setiap lembar dicetak menurut area cetak dan ukuran kertas di file Excel. Tabel lebar bisa terbagi ke beberapa halaman.',
      'Makro dan tautan ke file lain tidak dijalankan.',
    ],
  },
  'pptx-to-pdf': {
    options: { tool: 'pptx-to-pdf' },
    notes: [
      'Setiap slide menjadi satu halaman. Animasi, transisi, audio, dan video tidak ikut.',
      'Font yang tidak tersedia di server diganti font serupa.',
    ],
  },
};

export function OfficeToPdf({
  toolId,
  disabled,
  onRun,
}: Pick<OptionsProps, 'disabled' | 'onRun'> & { toolId: string }) {
  const tool = OFFICE_TO_PDF[toolId];
  if (!tool) return null;
  return (
    <>
      <h2 className="font-bold">Siap diubah ke PDF</h2>
      <Notes title="Yang perlu diketahui" items={tool.notes} />
      <RunButton disabled={disabled} onClick={() => onRun(tool.options)}>
        Ubah ke PDF
      </RunButton>
    </>
  );
}

/** Hasil rekonstruksi tidak selalu cocok; ini jalan keluar yang mempertahankan tampilan. */
function PictureAlternative() {
  return (
    <p className="mt-4 text-sm leading-relaxed text-muted">
      Butuh tampilan yang sama persis?{' '}
      <Link
        to="/tools/pdf-to-image"
        className="font-semibold text-brand underline underline-offset-2"
      >
        Ekspor halaman sebagai gambar
      </Link>{' '}
      (bukan dokumen Office editable).
    </p>
  );
}

const SCAN_NOTE =
  'Halaman hasil scan tidak punya teks. Dokumen yang seluruhnya hasil scan ditolak dan perlu OCR lebih dulu.';

export function PdfToWord({ disabled, onRun }: OptionsProps) {
  return (
    <>
      <h2 className="font-bold">Susun ulang menjadi Word</h2>
      <Notes
        title="Hasilnya bisa diedit, tetapi tidak identik 100%"
        items={[
          'Judul, paragraf, tabel, dan gambar disusun ulang dari posisinya di PDF.',
          'Tata letak rumit, tabel tanpa garis, catatan kaki, rumus, dan bentuk vektor bisa bergeser atau hilang.',
          'Dokumen dua kolom diurutkan menjadi satu kolom.',
          SCAN_NOTE,
        ]}
      />
      <PictureAlternative />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'pdf-to-docx' })}>
        Ubah ke Word
      </RunButton>
    </>
  );
}

export function PdfToPowerPoint({ disabled, onRun }: OptionsProps) {
  return (
    <>
      <h2 className="font-bold">Susun ulang menjadi PowerPoint</h2>
      <Notes
        title="Hasilnya bisa diedit, tetapi tidak identik 100%"
        items={[
          'Setiap halaman menjadi satu slide berisi kotak teks, tabel, dan gambar yang bisa digeser.',
          'Grafik dan bentuk vektor yang rumit tidak ikut. Animasi dan tema asli tidak tersimpan di PDF.',
          SCAN_NOTE,
        ]}
      />
      <PictureAlternative />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'pdf-to-pptx' })}>
        Ubah ke PowerPoint
      </RunButton>
    </>
  );
}

const NUMBERS: { value: NumberFormat; title: string; detail: string }[] = [
  {
    value: 'auto',
    title: 'Deteksi otomatis',
    detail: 'Angka yang bisa berarti dua hal, misalnya 1.200, dibiarkan sebagai teks.',
  },
  {
    value: 'indonesian',
    title: 'Indonesia',
    detail: 'Titik untuk ribuan, koma untuk desimal: 1.234,56.',
  },
  {
    value: 'english',
    title: 'Inggris',
    detail: 'Koma untuk ribuan, titik untuk desimal: 1,234.56.',
  },
];

export function PdfToExcel({ disabled, onRun }: OptionsProps) {
  const [numbers, setNumbers] = useState<NumberFormat>('auto');
  return (
    <>
      <Choice
        legend="Penulisan angka di dokumen"
        name="angka"
        value={numbers}
        options={NUMBERS}
        disabled={disabled}
        onChange={setNumbers}
      />
      <Notes
        title="Hanya tabel yang dipindahkan"
        items={[
          'Setiap halaman yang berisi tabel menjadi satu lembar. Teks di luar tabel tidak ikut.',
          'PDF hanya menyimpan hasil hitungan, jadi rumus aslinya tidak bisa dikembalikan.',
          'Tabel tanpa garis ditebak dari kolom yang sejajar. Periksa lagi hasilnya sebelum dipakai.',
          SCAN_NOTE,
        ]}
      />
      <RunButton disabled={disabled} onClick={() => onRun({ tool: 'pdf-to-xlsx', numbers })}>
        Ubah ke Excel
      </RunButton>
    </>
  );
}
