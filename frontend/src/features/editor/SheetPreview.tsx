import { PageCanvas } from '../pdf/PageCanvas';
import type { PdfDocument } from '../pdf/pdf';
import type { Fonts } from './fonts';
import { turnedSize } from './geometry';
import type { Draft } from './model';
import { PageLayer, type Pictures } from './Shapes';

export interface SheetPreviewProps {
  pdf: PdfDocument;
  draft: Draft;
  index: number;
  fonts: Fonts;
  pictures: Pictures;
  label: string;
  /** Kotak yang tersedia, dalam piksel CSS. */
  width: number;
  height: number;
}

/** Halaman asli beserta semua tambahannya, tanpa bisa diubah. */
export function SheetPreview(props: SheetPreviewProps) {
  const { pdf, draft, index, fonts, pictures, label, width, height } = props;
  const sheet = draft.sheets[index];
  if (!sheet) return null;
  const shown = turnedSize(sheet.size, sheet.rotate);
  const scale = Math.min(width / shown.width, height / shown.height);
  return (
    <span className="relative grid place-items-center">
      <PageCanvas
        document={pdf}
        page={sheet.page}
        rotate={sheet.rotate}
        width={width}
        height={height}
        label={label}
      />
      <PageLayer
        aria-hidden
        draft={draft}
        index={index}
        fonts={fonts}
        pictures={pictures}
        className="pointer-events-none absolute"
        style={{ width: shown.width * scale, height: shown.height * scale }}
      />
    </span>
  );
}
