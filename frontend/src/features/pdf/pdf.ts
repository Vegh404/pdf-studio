import {
  getDocument,
  GlobalWorkerOptions,
  PasswordException,
  PDFWorker,
  type PDFDocumentLoadingTask,
  type PDFDocumentProxy,
} from 'pdfjs-dist';
import workerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url';

GlobalWorkerOptions.workerSrc = workerUrl;

let worker: PDFWorker | undefined;

/** Satu web worker dipakai bersama, berapa pun jumlah dokumennya. */
const sharedWorker = () => (worker ??= new PDFWorker());

export type PdfDocument = PDFDocumentProxy;

/** File di perangkat, atau alamat unduhan milik job. */
export type PdfSource = File | string;

export async function openPdf(source: PdfSource): Promise<PDFDocumentLoadingTask> {
  const assets = {
    worker: sharedWorker(),
    cMapUrl: '/pdfjs/cmaps/',
    iccUrl: '/pdfjs/iccs/',
    standardFontDataUrl: '/pdfjs/standard_fonts/',
    wasmUrl: '/pdfjs/wasm/',
  };
  return typeof source === 'string'
    ? getDocument({ ...assets, url: source })
    : getDocument({ ...assets, data: await source.arrayBuffer() });
}

export const describePdfError = (error: unknown): string =>
  error instanceof PasswordException
    ? 'PDF ini terkunci password. Buka kuncinya dulu, lalu unggah lagi.'
    : 'Pratinjau tidak bisa dibuka. File mungkin rusak.';
