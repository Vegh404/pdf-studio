import { useEffect, useState, type ReactNode } from 'react';
import { useText } from '../../lib/i18n';
import type { Size } from '../editor/geometry';
import type { PdfDocument } from '../pdf/pdf';

async function readSizes(pdf: PdfDocument): Promise<Size[]> {
  const sizes: Size[] = [];
  for (let page = 1; page <= pdf.numPages; page += 1) {
    const { width, height } = (await pdf.getPage(page)).getViewport({ scale: 1 });
    sizes.push({ width, height });
  }
  return sizes;
}

interface Props {
  pdf: PdfDocument | null;
  children: (pdf: PdfDocument, sizes: Size[]) => ReactNode;
}

/** Menunggu ukuran setiap halaman, karena posisi objek dihitung dari sana. */
export function WithPages({ pdf, children }: Props) {
  const t = useText();
  const [sizes, setSizes] = useState<Size[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (!pdf) return;
    let active = true;
    readSizes(pdf).then(
      (found) => active && setSizes(found),
      () => active && setFailed(true),
    );
    return () => {
      active = false;
    };
  }, [pdf]);

  if (failed) {
    return (
      <p role="alert" className="font-semibold text-danger">
        {t.viewer.broken}
      </p>
    );
  }
  if (!pdf || !sizes) {
    return (
      <p role="status" className="text-muted">
        {t.process.reading}
      </p>
    );
  }
  return children(pdf, sizes);
}
