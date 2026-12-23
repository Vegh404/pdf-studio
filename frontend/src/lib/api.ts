export type ToolCategory = 'convert' | 'organize' | 'optimize' | 'edit' | 'ocr';

export type FileFormat = 'pdf' | 'docx' | 'xlsx' | 'pptx' | 'jpeg' | 'png';

export interface Tool {
  id: string;
  name: string;
  description: string;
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
}

export interface ToolList {
  tools: Tool[];
  limits: Limits;
}

export interface Job {
  id: string;
  tool: string;
  status: string;
  expires_at: string | null;
  server_time: string;
}

export interface JobFile {
  id: string;
  name: string;
  size_bytes: number;
  role: 'input' | 'output' | 'archive';
}

export class ApiError extends Error {
  readonly code: string;
  readonly requestId: string | undefined;

  constructor(code: string, message: string, requestId?: string) {
    super(message);
    this.name = 'ApiError';
    this.code = code;
    this.requestId = requestId;
  }
}

interface ErrorPayload {
  error?: { code?: string; message?: string; request_id?: string };
}

const NETWORK_MESSAGE = 'Server tidak dapat dihubungi. Periksa koneksi Anda.';

function toApiError(body: unknown): ApiError {
  const detail = (body as ErrorPayload | null)?.error;
  return new ApiError(
    detail?.code ?? 'UNEXPECTED_RESPONSE',
    detail?.message ?? 'Server memberi jawaban yang tidak dikenali. Coba lagi sebentar lagi.',
    detail?.request_id,
  );
}

async function request<T>(path: string, init: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, init);
  } catch (error) {
    if (init.signal?.aborted) throw error;
    throw new ApiError('NETWORK_ERROR', NETWORK_MESSAGE);
  }
  if (response.status === 204) return undefined as T;
  const body: unknown = await response.json().catch(() => null);
  if (!response.ok || body === null) throw toApiError(body);
  return body as T;
}

export const apiGet = <T>(path: string, signal?: AbortSignal) => request<T>(path, { signal });

export const createJob = (tool: string) =>
  request<Job>('/jobs', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ tool }),
  });

export const getJob = (jobId: string) =>
  request<{ job: Job; files: JobFile[] }>(`/jobs/${jobId}`, {});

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
): Promise<{ job: Job; file: JobFile }> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    const form = new FormData();
    form.append('file', file);
    xhr.open('POST', `/api/jobs/${jobId}/files`);
    xhr.responseType = 'json';
    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) onProgress(event.loaded / event.total);
    };
    xhr.onload = () => {
      if (xhr.status === 201 && xhr.response) resolve(xhr.response);
      else reject(toApiError(xhr.response));
    };
    xhr.onerror = () => reject(new ApiError('NETWORK_ERROR', NETWORK_MESSAGE));
    xhr.onabort = () => reject(new ApiError('ABORTED', 'Unggahan dibatalkan.'));
    if (signal.aborted) {
      reject(new ApiError('ABORTED', 'Unggahan dibatalkan.'));
      return;
    }
    signal.addEventListener('abort', () => xhr.abort(), { once: true });
    xhr.send(form);
  });
}
