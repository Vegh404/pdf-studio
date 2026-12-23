export type ToolCategory = 'convert' | 'organize' | 'optimize' | 'edit' | 'ocr';

export interface Tool {
  id: string;
  name: string;
  description: string;
  category: ToolCategory;
  status: 'available' | 'coming_soon';
}

export interface ToolList {
  tools: Tool[];
  limits: { max_upload_bytes: number; max_files_per_job: number; retention_minutes: number };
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

export async function apiGet<T>(path: string, signal?: AbortSignal): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, { signal, headers: { accept: 'application/json' } });
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new ApiError('NETWORK_ERROR', 'Server tidak dapat dihubungi. Periksa koneksi Anda.');
  }
  const body: unknown = await response.json().catch(() => null);
  if (!response.ok || body === null) {
    const detail = (body as ErrorPayload | null)?.error;
    throw new ApiError(
      detail?.code ?? 'UNEXPECTED_RESPONSE',
      detail?.message ?? 'Server memberi jawaban yang tidak dikenali. Coba lagi sebentar lagi.',
      detail?.request_id,
    );
  }
  return body as T;
}
