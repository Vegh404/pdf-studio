import { useEffect, useState } from 'react';
import type { Message } from '../../lib/i18n';
import type { PdfDocument, PdfSource } from './pdf';

export interface PdfState {
  document: PdfDocument | null;
  error: Message | null;
  /** Bisa dibaca, tetapi dibatasi pemiliknya. */
  restricted: boolean;
}

const LOADING: PdfState = { document: null, error: null, restricted: false };

/** Membuka PDF di browser. PDF.js baru diunduh saat pertama kali dibutuhkan. */
export function usePdf(source: PdfSource | null): PdfState {
  const [result, setResult] = useState<{ source: PdfSource; state: PdfState } | null>(null);

  useEffect(() => {
    if (source === null) return;
    let active = true;
    let close: (() => void) | undefined;
    void (async () => {
      const pdf = await import('./pdf');
      try {
        const task = await pdf.openPdf(source);
        close = () => void task.destroy();
        if (!active) return close();
        const document = await task.promise;
        // Izin hanya ada pada dokumen terenkripsi.
        const restricted = (await document.getPermissions()) !== null;
        if (active) setResult({ source, state: { document, error: null, restricted } });
      } catch (error) {
        if (active) {
          setResult({ source, state: { ...LOADING, error: pdf.describePdfError(error) } });
        }
      }
    })().catch(() => {
      if (active) {
        const error: Message = (t) => t.viewer.offline;
        setResult({ source, state: { ...LOADING, error } });
      }
    });
    return () => {
      active = false;
      close?.();
    };
  }, [source]);

  return result && result.source === source ? result.state : LOADING;
}
