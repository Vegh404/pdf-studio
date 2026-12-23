import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { StrictMode } from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as api from '../../lib/api';
import { UploadPanel } from './UploadPanel';

vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof api>()),
  createJob: vi.fn(),
  getJob: vi.fn(),
  cancelJob: vi.fn(),
  deleteFile: vi.fn(),
  uploadFile: vi.fn(),
}));

// PDF.js membutuhkan kanvas dan web worker yang tidak ada di jsdom.
vi.mock('../pdf/usePdf', () => ({ usePdf: () => ({ document: null, error: null }) }));

const TOOL: api.Tool = {
  id: 'merge',
  name: { id: 'Gabung PDF', en: 'Merge PDF' },
  description: { id: '', en: '' },
  category: 'organize',
  status: 'upload_only',
  accepts: ['pdf'],
  multiple: true,
};
const LIMITS: api.Limits = {
  max_upload_bytes: 1024,
  max_files_per_job: 2,
  max_job_bytes: 4096,
  retention_minutes: 30,
  max_pages_per_job: 2000,
  max_output_files: 500,
  ocr_max_pages: 100,
  ocr_languages: ['eng', 'ind'],
};
// Jam server sengaja berbeda jauh dari jam perangkat.
const JOB: api.Job = {
  id: 'job-1',
  tool: 'merge',
  status: 'uploading',
  server_time: '2020-01-01T00:00:00Z',
  expires_at: '2020-01-01T00:30:00Z',
  error: null,
  progress: null,
  report: null,
};

const pdf = (name: string, size = 10) => new File(['x'.repeat(size)], name);
const choose = (...files: File[]) =>
  fireEvent.change(screen.getByTestId('file-input'), { target: { files } });
const open = () =>
  render(
    <StrictMode>
      <QueryClientProvider client={new QueryClient()}>
        <UploadPanel tool={TOOL} limits={LIMITS} />
      </QueryClientProvider>
    </StrictMode>,
  );

beforeEach(() => {
  vi.resetAllMocks();
  sessionStorage.clear();
  vi.mocked(api.createJob).mockResolvedValue({ ...JOB, status: 'created', expires_at: null });
  vi.mocked(api.getJob).mockResolvedValue({ job: JOB, files: [] });
  vi.mocked(api.cancelJob).mockResolvedValue(undefined);
  vi.mocked(api.deleteFile).mockResolvedValue(undefined);
  vi.mocked(api.uploadFile).mockImplementation(async (_, file) => ({
    job: JOB,
    file: {
      id: `id-${file.name}`,
      name: file.name,
      size_bytes: file.size,
      page_count: null,
      role: 'input',
    },
  }));
});

describe('panel unggah', () => {
  it('mengunggah ke satu job dan menghitung mundur menurut jam server', async () => {
    open();
    expect(screen.getByText(/dihapus otomatis 30 menit/)).toBeInTheDocument();
    choose(pdf('a.pdf'), pdf('b.pdf'));
    expect(await screen.findAllByText(/Terunggah/)).toHaveLength(2);
    expect(api.createJob).toHaveBeenCalledTimes(1);
    expect(vi.mocked(api.uploadFile).mock.calls.map(([, file]) => file.name)).toEqual([
      'a.pdf',
      'b.pdf',
    ]);
    expect(screen.getByText(/^(30:00|29:5\d)$/)).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Unduh a.pdf' })).toHaveAttribute(
      'href',
      '/api/jobs/job-1/download/id-a.pdf',
    );
    expect(screen.getByRole('button', { name: 'Pilih file' })).toBeDisabled();
  });

  it('menolak file yang salah tanpa menghubungi server', async () => {
    open();
    choose(pdf('a.exe'), pdf('besar.pdf', 2000), pdf('kosong.pdf', 0));
    expect(await screen.findByText(/hanya menerima .pdf/)).toBeInTheDocument();
    expect(screen.getByText(/melebihi batas 1 KB/)).toBeInTheDocument();
    expect(screen.getByText(/File ini kosong/)).toBeInTheDocument();
    expect(api.createJob).not.toHaveBeenCalled();
  });

  it('memberi tahu ketika jumlah file melebihi batas', async () => {
    open();
    choose(pdf('a.pdf'), pdf('b.pdf'), pdf('c.pdf'));
    expect(await screen.findByText(/1 file tidak ditambahkan/)).toBeInTheDocument();
    expect(await screen.findAllByText(/Terunggah/)).toHaveLength(2);
  });

  it('menampilkan penolakan server pada file yang bersangkutan lalu lanjut', async () => {
    vi.mocked(api.uploadFile).mockRejectedValueOnce(new api.ApiError('FILE_MISMATCH'));
    open();
    choose(pdf('palsu.pdf'), pdf('b.pdf'));
    expect(await screen.findByText(/Isi file tidak sesuai/)).toBeInTheDocument();
    expect(await screen.findByText(/Terunggah/)).toBeInTheDocument();
  });

  it('membatalkan unggahan yang sedang berjalan ketika dihapus', async () => {
    let signal: AbortSignal | undefined;
    vi.mocked(api.uploadFile).mockImplementationOnce(
      (_, __, progress, abort) =>
        new Promise((_, reject) => {
          signal = abort;
          progress(0.4);
          abort.addEventListener('abort', () => reject(new api.ApiError('ABORTED')));
        }),
    );
    open();
    choose(pdf('a.pdf'));
    expect(await screen.findByText(/Mengunggah 40%/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Hapus a.pdf' }));
    await waitFor(() => expect(screen.queryByText('a.pdf')).not.toBeInTheDocument());
    expect(signal?.aborted).toBe(true);
  });

  it('memulihkan job setelah halaman dimuat ulang, lalu mengosongkannya', async () => {
    sessionStorage.setItem('pdf-studio-job-merge', 'job-1');
    vi.mocked(api.getJob).mockResolvedValue({
      job: JOB,
      files: [{ id: 'f1', name: 'lama.pdf', size_bytes: 5, page_count: null, role: 'input' }],
    });
    open();
    expect(await screen.findByText('lama.pdf')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Batalkan dan kosongkan' }));
    await waitFor(() => expect(screen.queryByText('lama.pdf')).not.toBeInTheDocument());
    expect(api.cancelJob).toHaveBeenCalledWith('job-1');
    expect(sessionStorage.getItem('pdf-studio-job-merge')).toBeNull();
  });

  it('tidak menerima file baru sampai pengosongan selesai', async () => {
    let finish: () => void = () => undefined;
    const cancelled = new Promise<undefined>((resolve) => {
      finish = () => resolve(undefined);
    });
    vi.mocked(api.cancelJob).mockReturnValue(cancelled);
    open();
    choose(pdf('a.pdf'));
    expect(await screen.findByText(/Terunggah/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Batalkan dan kosongkan' }));
    choose(pdf('b.pdf'));
    expect(screen.queryByText('b.pdf')).not.toBeInTheDocument();
    await act(async () => finish());
    expect(screen.queryByText('a.pdf')).not.toBeInTheDocument();
    choose(pdf('b.pdf'));
    expect(await screen.findByText('b.pdf')).toBeInTheDocument();
  });

  it('menutup daftar file ketika waktu habis', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      open();
      choose(pdf('a.pdf'));
      expect(await screen.findByText(/Terunggah/)).toBeInTheDocument();
      await act(() => vi.advanceTimersByTimeAsync(30 * 60_000 + 1000));
      expect(screen.getByText('Masa simpan sudah habis.')).toBeInTheDocument();
      expect(screen.queryByText('a.pdf')).not.toBeInTheDocument();
    } finally {
      vi.useRealTimers();
    }
  });
});
