import { apiGet, apiSend } from '../../lib/api';

export interface Me {
  username: string;
  role: 'admin' | 'viewer';
}

export type Health = 'up' | 'degraded' | 'down';

export interface Overview {
  usage: {
    totals: Record<'jobs' | 'completed' | 'failed' | 'cancelled' | 'expired' | 'files', number>;
    days: { date: string; completed: number; failed: number }[];
    tools: { tool: string; jobs: number; completed: number; failed: number }[];
  };
  now: {
    queued: number;
    processing: number;
    stored: number;
    database_bytes: number;
    database_version: string;
  };
  storage_bytes: number;
  cleanup: Health;
  processing: Health;
  ocr_languages: string[];
}

export interface Page<T> {
  items: T[];
  total: number;
  page_size: number;
}

export interface JobRow {
  id: string;
  tool: string;
  state: string;
  created_at: string;
  duration_ms: number | null;
  files: number;
  bytes: number;
  error_code: string | null;
  cleaned_at: string | null;
}

export interface Errors {
  processing: { code: string; tool: string; count: number; last_at: string }[];
  cleanup: {
    job_id: string;
    attempts: number;
    detail: string | null;
    next_attempt_at: string | null;
  }[];
}

interface Limits {
  max_upload_mb: number;
  retention_minutes: number;
}

export interface Activity {
  id: number;
  username: string | null;
  action: string;
  metadata: { before?: Limits; after?: Limits };
  created_at: string;
}

export interface Settings extends Limits {
  max_upload_mb_limit: number;
  retention_minutes_min: number;
  retention_minutes_max: number;
}

export const adminGet = <T>(path: string, signal?: AbortSignal) =>
  apiGet<T>(`/admin${path}`, signal);

export const login = (username: string, password: string) =>
  apiSend<undefined>('POST', '/admin/login', { username, password });

export const logout = () => apiSend<undefined>('POST', '/admin/logout', {});

export const changePassword = (current: string, next: string) =>
  apiSend<undefined>('POST', '/admin/password', { current, new: next });

export const saveSettings = (limits: Limits) => apiSend<Settings>('PUT', '/admin/settings', limits);
