import { getLanguage, type Language, type Message } from './i18n';

export type ToolCategory = 'convert' | 'organize' | 'optimize' | 'edit' | 'ocr' | 'secure';

export type FileFormat = 'pdf' | 'docx' | 'xlsx' | 'pptx' | 'jpeg' | 'png';

export interface Tool {
  id: string;
  name: Record<Language, string>;
  description: Record<Language, string>;
  category: ToolCategory;
  status: 'available' | 'upload_only' | 'coming_soon';
  accepts: FileFormat[];
  multiple: boolean;
}

export interface Limits {
  max_upload_bytes: number;
  max_files_per_job: number;
  max_job_bytes: number;
  retention_minutes: number;
  max_pages_per_job: number;
  max_output_files: number;
  ocr_max_pages: number;
  /** Kode bahasa Tesseract yang terpasang. Kosong jika pekerja sedang tidak aktif. */
  ocr_languages: string[];
}

export interface ToolList {
  tools: Tool[];
  limits: Limits;
  /** Lavi bisa menjawab dengan AI. */
  assistant: boolean;
}

/** Angka di dalam pesan error. */
export interface ErrorParams {
  /** Urutan file yang bermasalah, dimulai dari 1. */
  file?: number;
  limit?: number;
}

export interface ErrorDetail {
  code: string;
  params?: ErrorParams | undefined;
}

/** Nomor halaman dimulai dari 1. */
export interface OcrReport {
  pages: number;
  /** Rata-rata keyakinan, 0 sampai 100. */
  confidence: number | null;
  low: number[];
  empty: number[];
  kept: number[];
  straightened: number[];
}

export interface Job {
  id: string;
  tool: string;
  status: string;
  expires_at: string | null;
  server_time: string;
  /** Persen; hanya untuk proses yang bisa mengukurnya. */
  progress: number | null;
  report: OcrReport | null;
  error: ErrorDetail | null;
}

export interface JobFile {
  id: string;
  name: string;
  size_bytes: number;
  page_count: number | null;
  role: 'input' | 'output' | 'archive';
}

export interface PageRange {
  from: number;
  to: number;
}

export type SplitBy =
  | { mode: 'every_page' }
  | { mode: 'ranges' | 'extract'; ranges: PageRange[] }
  | { mode: 'chunks'; size: number };

export type CompressPreset = 'light' | 'balanced' | 'high';

export type NumberFormat = 'auto' | 'indonesian' | 'english';
export type PageSize = 'fit' | 'a4';
export type ImageFormat = 'jpeg' | 'png';

interface Placed {
  x: number;
  y: number;
}

/** Koordinat dalam point dari kiri atas halaman asli, sebelum diputar editor. */
export type EditObject =
  | (Placed & {
      type: 'text';
      angle: number;
      text: string;
      size: number;
      font: 'sans' | 'serif' | 'mono';
      bold: boolean;
      color: string;
      opacity: number;
    })
  | (Placed & {
      type: 'image';
      angle: number;
      width: number;
      height: number;
      file_id: string;
      opacity: number;
    })
  | (Placed & { type: 'rect'; width: number; height: number; color: string; multiply: boolean })
  | { type: 'ink'; strokes: [number, number][][]; width: number; color: string; opacity: number };

export interface PageEdit {
  page: number;
  rotate: number;
  crop?: Placed & { width: number; height: number };
  objects: EditObject[];
}

export type ProcessOptions =
  | { tool: 'edit' | 'sign' | 'watermark' | 'page-numbers'; pages: PageEdit[] }
  | { tool: 'repair' }
  | { tool: 'lock' | 'unlock'; password: string }
  | { tool: 'ocr'; languages: string[] }
  | { tool: 'merge'; file_ids: string[] }
  | { tool: 'split'; by: SplitBy }
  | { tool: 'organize'; pages: { page: number; rotate: number }[] }
  | { tool: 'compress'; preset: CompressPreset }
  | { tool: 'docx-to-pdf' | 'xlsx-to-pdf' | 'pptx-to-pdf' | 'pdf-to-docx' | 'pdf-to-pptx' }
  | { tool: 'pdf-to-xlsx'; numbers: NumberFormat }
  | { tool: 'image-to-pdf'; file_ids: string[]; page_size: PageSize }
  | { tool: 'pdf-to-image'; format: ImageFormat; dpi: number; ranges: PageRange[] };

export interface Stats {
  /** Urut dari hari terlama. */
  days: { date: string; files: number }[];
  files: number;
  conversions: number;
  edits: number;
  /** 0 sampai 1. Kosong jika belum ada proses yang selesai. */
  success_rate: number | null;
}

export class ApiError extends Error implements ErrorDetail {
  readonly code: string;
  readonly params: ErrorParams | undefined;
  readonly requestId: string | undefined;

  constructor(code: string, params?: ErrorParams, requestId?: string) {
    super(code);
    this.name = 'ApiError';
    this.code = code;
    this.params = params;
    this.requestId = requestId;
  }
}

/** Pesan disusun dari kode, bukan dari teks server, supaya bisa tampil dalam semua bahasa. */
export const errorMessage =
  (error: unknown): Message =>
  ({ errors }) => {
    const { code, params = {} } = (error ?? {}) as Partial<ErrorDetail>;
    const codes: Partial<Record<string, (params: ErrorParams) => string>> = errors.codes;
    const message = (code && codes[code]?.(params)) || errors.unknown;
    return params.file ? errors.inFile(params.file, message) : message;
  };

interface ErrorPayload {
  error?: { code?: string; params?: ErrorParams; request_id?: string };
}

function toApiError(body: unknown): ApiError {
  const detail = (body as ErrorPayload | null)?.error;
  return new ApiError(detail?.code ?? 'UNEXPECTED_RESPONSE', detail?.params, detail?.request_id);
}

async function request<T>(path: string, init: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, init);
  } catch (error) {
    if (init.signal?.aborted) throw error;
    throw new ApiError('NETWORK_ERROR');
  }
  if (response.status === 204) return undefined as T;
  const body: unknown = await response.json().catch(() => null);
  if (!response.ok || body === null) throw toApiError(body);
  return body as T;
}

export const apiGet = <T>(path: string, signal?: AbortSignal) => request<T>(path, { signal });

export const apiSend = <T>(method: 'POST' | 'PUT', path: string, body: unknown) =>
  request<T>(path, {
    method,
    // Bahasa menentukan nama file hasil.
    headers: { 'content-type': 'application/json', 'accept-language': getLanguage() },
    body: JSON.stringify(body),
  });

export interface ChatExchange {
  question: string;
  answer: string;
}

export const askAssistant = (question: string, history: ChatExchange[]) =>
  apiSend<{ answer: string }>('POST', '/chat', { question, history });

export const createJob = (tool: string) => apiSend<Job>('POST', '/jobs', { tool });

export const startProcess = (jobId: string, options: ProcessOptions) =>
  apiSend<Job>('POST', `/jobs/${jobId}/process`, options);

export interface JobDetail {
  job: Job;
  files: JobFile[];
}

export const getJob = (jobId: string) => request<JobDetail>(`/jobs/${jobId}`, {});

export const cancelJob = (jobId: string) =>
  request<undefined>(`/jobs/${jobId}`, { method: 'DELETE' });

export const deleteFile = (jobId: string, fileId: string) =>
  request<undefined>(`/jobs/${jobId}/files/${fileId}`, { method: 'DELETE' });

export const downloadUrl = (jobId: string, fileId: string) =>
  `/api/jobs/${jobId}/download/${fileId}`;

/** Memakai XMLHttpRequest karena fetch belum melaporkan progress unggahan. */
export function uploadFile(
  jobId: string,
  file: File,
  onProgress: (fraction: number) => void,
  signal: AbortSignal,
  /** `images` untuk gambar yang disisipkan editor. */
  target: 'files' | 'images' = 'files',
): Promise<{ job: Job; file: JobFile }> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    const form = new FormData();
    form.append('file', file);
    xhr.open('POST', `/api/jobs/${jobId}/${target}`);
    xhr.responseType = 'json';
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) onProgress(event.loaded / event.total);
    };
    xhr.onload = () => {
      if (xhr.status === 201 && xhr.response) resolve(xhr.response);
      else reject(toApiError(xhr.response));
    };
    xhr.onerror = () => reject(new ApiError('NETWORK_ERROR'));
    xhr.onabort = () => reject(new ApiError('ABORTED'));
    if (signal.aborted) {
      reject(new ApiError('ABORTED'));
      return;
    }
    signal.addEventListener('abort', () => xhr.abort(), { once: true });
    xhr.send(form);
  });
}
