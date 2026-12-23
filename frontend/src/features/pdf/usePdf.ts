import { useEffect, useState } from 'react';
import type { Message } from '../../lib/i18n';
import type { PdfDocument, PdfSource } from './pdf';

export interface PdfState {
  document: PdfDocument | null;
  error: Message | null;
}

const LOADING: PdfState = { document: null, error: null };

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
        if (active) setResult({ source, state: { document, error: null } });
      } catch (error) {
        if (active) {
          setResult({ source, state: { document: null, error: pdf.describePdfError(error) } });
        }
      }
    })().catch(() => {
      if (active) {
        const error: Message = (t) => t.viewer.offline;
        setResult({ source, state: { document: null, error } });
      }
    });
    return () => {
      active = false;
      close?.();
    };
  }, [source]);

  return result && result.source === source ? result.state : LOADING;
}
