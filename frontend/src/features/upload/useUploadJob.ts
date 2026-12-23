import { useCallback, useEffect, useRef, useState } from 'react';
import {
  ApiError,
  cancelJob,
  createJob,
  deleteFile,
  errorMessage,
  getJob,
  uploadFile,
  type Job,
  type JobFile,
  type Limits,
  type Tool,
} from '../../lib/api';
import type { Dictionary, Message } from '../../lib/i18n';
import { checkFile, maxFiles } from './files';

export interface UploadItem {
  key: string;
  name: string;
  size: number;
  state: 'waiting' | 'uploading' | 'done' | 'failed';
  progress: number;
  fileId?: string;
  /** Tidak ada setelah halaman dimuat ulang; isinya lalu diambil dari server. */
  file?: File;
  error?: Message;
}

const ENDED = new Set(['JOB_EXPIRED', 'JOB_CANCELLED', 'NOT_FOUND']);

const fromServer = (file: JobFile): UploadItem => ({
  key: file.id,
  name: file.name,
  size: file.size_bytes,
  state: 'done',
  progress: 1,
  fileId: file.id,
});

/** Batas waktu menurut jam perangkat, dikoreksi dengan selisih jam server. */
const localDeadline = (job: Job) =>
  job.expires_at === null
    ? null
    : Date.now() + (Date.parse(job.expires_at) - Date.parse(job.server_time));

function remember(key: string, jobId: string | null) {
  try {
    if (jobId) sessionStorage.setItem(key, jobId);
    else sessionStorage.removeItem(key);
  } catch {
    // Tanpa penyimpanan, job tetap jalan tetapi tidak pulih setelah halaman dimuat ulang.
  }
}

function recall(key: string): string | null {
  try {
    return sessionStorage.getItem(key);
  } catch {
    return null;
  }
}

/** Mengelola satu job unggahan. File dikirim bergantian supaya urutannya sesuai pilihan. */
export function useUploadJob(tool: Tool, limits: Limits) {
  const storageKey = `pdf-studio-job-${tool.id}`;
  const [items, setItems] = useState<UploadItem[]>([]);
  const [jobId, setJobId] = useState<string | null>(null);
  const [deadline, setDeadline] = useState<number | null>(null);
  const [expired, setExpired] = useState(false);
  const [notice, setNotice] = useState<Message | null>(null);
  const [restoring, setRestoring] = useState(() => recall(storageKey) !== null);

  const [clearing, setClearing] = useState(false);

  const jobRef = useRef<string | null>(null);
  const queue = useRef<Promise<void>>(Promise.resolve());
  const uploads = useRef(new Map<string, AbortController>());
  const session = useRef(0);

  const patch = useCallback((key: string, change: Partial<UploadItem>) => {
    setItems((current) =>
      current.map((item) => (item.key === key ? { ...item, ...change } : item)),
    );
  }, []);

  const adopt = useCallback(
    (id: string | null) => {
      jobRef.current = id;
      setJobId(id);
      remember(storageKey, id);
    },
    [storageKey],
  );

  const stopUploads = useCallback(() => {
    session.current += 1;
    uploads.current.forEach((controller) => controller.abort());
    uploads.current.clear();
  }, []);

  const expire = useCallback(() => {
    stopUploads();
    adopt(null);
    setItems([]);
    setDeadline(null);
    setExpired(true);
  }, [adopt, stopUploads]);

  useEffect(() => {
    const saved = recall(storageKey);
    let active = true;
    if (saved) {
      getJob(saved)
        .then(({ job, files }) => {
          if (!active) return;
          adopt(job.id);
          setDeadline(localDeadline(job));
          setItems(files.filter((file) => file.role === 'input').map(fromServer));
        })
        .catch((error: unknown) => {
          if (!active) return;
          if (error instanceof ApiError && ENDED.has(error.code)) {
            remember(storageKey, null);
            if (error.code === 'JOB_EXPIRED') setExpired(true);
          } else {
            setNotice(() => errorMessage(error));
          }
        })
        .finally(() => {
          if (active) setRestoring(false);
        });
    }
    return () => {
      active = false;
      stopUploads();
    };
  }, [adopt, stopUploads, storageKey]);

  const send = async (key: string, file: File, controller: AbortController, run: number) => {
    if (controller.signal.aborted) return;
    try {
      if (!jobRef.current) {
        const job = await createJob(tool.id);
        if (run !== session.current) {
          void cancelJob(job.id).catch(() => undefined);
          return;
        }
        adopt(job.id);
      }
      const id = jobRef.current;
      if (!id) return;
      patch(key, { state: 'uploading' });
      const result = await uploadFile(
        id,
        file,
        (progress) => patch(key, { progress }),
        controller.signal,
      );
      if (run !== session.current) return;
      patch(key, { state: 'done', progress: 1, fileId: result.file.id });
      setDeadline((current) => current ?? localDeadline(result.job));
    } catch (error) {
      if (run !== session.current || controller.signal.aborted) return;
      if (error instanceof ApiError && error.code === 'JOB_EXPIRED') expire();
      else patch(key, { state: 'failed', error: errorMessage(error) });
    } finally {
      uploads.current.delete(key);
    }
  };

  const add = (files: File[]) => {
    setExpired(false);
    setNotice(null);
    const max = maxFiles(tool, limits);
    const used = items.filter((item) => item.state !== 'failed').length;
    let room = max - used;
    let skipped = 0;
    const added: UploadItem[] = [];
    const run = session.current;
    for (const file of files) {
      const key = crypto.randomUUID();
      const item = { key, name: file.name, size: file.size, progress: 0, file };
      const error = checkFile(file, tool, limits);
      if (error) {
        added.push({ ...item, state: 'failed', error });
      } else if (room <= 0) {
        skipped += 1;
      } else {
        room -= 1;
        added.push({ ...item, state: 'waiting' });
        const controller = new AbortController();
        uploads.current.set(key, controller);
        queue.current = queue.current.then(() => send(key, file, controller, run));
      }
    }
    if (skipped > 0) {
      setNotice(() => (t: Dictionary) => t.upload.skipped(skipped, max));
    }
    setItems((current) => [...current, ...added]);
  };

  const remove = async (item: UploadItem) => {
    setNotice(null);
    uploads.current.get(item.key)?.abort();
    if (item.fileId && jobRef.current) {
      try {
        await deleteFile(jobRef.current, item.fileId);
      } catch (error) {
        if (error instanceof ApiError && error.code === 'JOB_EXPIRED') {
          expire();
          return;
        }
        if (!(error instanceof ApiError && error.code === 'NOT_FOUND')) {
          setNotice(() => errorMessage(error));
          return;
        }
      }
    }
    setItems((current) => current.filter(({ key }) => key !== item.key));
  };

  const move = (from: number, to: number) =>
    setItems((current) => {
      const next = [...current];
      next.splice(to, 0, ...next.splice(from, 1));
      return next;
    });

  const reset = async () => {
    const id = jobRef.current;
    stopUploads();
    // Unggahannya sudah dihentikan, jadi tidak boleh tertinggal seolah masih berjalan.
    setItems((current) => current.filter(({ state }) => state === 'done' || state === 'failed'));
    if (id) {
      setClearing(true);
      try {
        await cancelJob(id);
      } catch (error) {
        if (!(error instanceof ApiError && ENDED.has(error.code))) {
          setNotice(() => errorMessage(error));
          return;
        }
      } finally {
        setClearing(false);
      }
    }
    adopt(null);
    setItems([]);
    setDeadline(null);
    setNotice(null);
  };

  return {
    items,
    jobId,
    deadline,
    expired,
    notice,
    /** Job sedang dipulihkan atau dikosongkan; file baru akan ikut hilang. */
    settling: restoring || clearing,
    add,
    remove,
    move,
    reset,
    expire,
  };
}
