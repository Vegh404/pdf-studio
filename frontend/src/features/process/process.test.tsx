import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as api from '../../lib/api';
import { UploadPanel } from '../upload/UploadPanel';

vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof api>()),
  getJob: vi.fn(),
  startProcess: vi.fn(),
}));
// PDF.js membutuhkan kanvas dan web worker yang tidak ada di jsdom.
const PDF = { numPages: 4 };
vi.mock('../pdf/usePdf', () => ({
  usePdf: (source: unknown) => ({ document: source ? PDF : null, error: null }),
}));
vi.mock('../pdf/PageCanvas', () => ({ PageCanvas: () => null }));

const LIMITS: api.Limits = {
  max_upload_bytes: 1024,
  max_files_per_job: 20,
  max_job_bytes: 4096,
  retention_minutes: 30,
  max_pages_per_job: 2000,
  max_output_files: 3,
};
const JOB: api.Job = {
  id: 'job-1',
  tool: '',
  status: 'uploading',
  server_time: '2020-01-01T00:00:00Z',
  expires_at: '2020-01-01T00:30:00Z',
  error: null,
};
const file = (id: string, role: api.JobFile['role'], size_bytes = 1000): api.JobFile => ({
  id,
  name: `${id}.pdf`,
  size_bytes,
  page_count: 4,
  role,
});

/** Membuka tool dengan file yang sudah terunggah, seperti setelah halaman dimuat ulang. */
async function open(id: string, inputs = ['a']) {
  sessionStorage.setItem(`pdf-studio-job-${id}`, 'job-1');
  const files = inputs.map((name) => file(name, 'input'));
  vi.mocked(api.getJob).mockResolvedValue({ job: JOB, files });
  const tool: api.Tool = {
    id,
    name: id,
    description: '',
    category: 'organize',
    status: 'available',
    accepts: ['pdf'],
    multiple: id === 'merge',
  };
  render(
    <QueryClientProvider client={new QueryClient()}>
      <UploadPanel tool={tool} limits={LIMITS} />
    </QueryClientProvider>,
  );
  await screen.findByText(`${inputs[0]}.pdf`);
}

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const sent = async () => {
  await waitFor(() => expect(api.startProcess).toHaveBeenCalled());
  return vi.mocked(api.startProcess).mock.lastCall?.[1];
};

beforeEach(() => {
  vi.resetAllMocks();
  sessionStorage.clear();
  vi.mocked(api.startProcess).mockResolvedValue({ ...JOB, status: 'queued' });
});

describe('proses', () => {
  it('mengirim urutan gabungan sesuai daftar', async () => {
    await open('merge', ['a', 'b']);
    click('Gabungkan 2 PDF');
    expect(await sent()).toEqual({ tool: 'merge', file_ids: ['a', 'b'] });
    expect(await screen.findByText(/Menunggu giliran di server/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Hapus a.pdf' })).toBeDisabled();
  });

  it('meminta minimal dua file untuk digabung', async () => {
    await open('merge');
    expect(screen.getByRole('button', { name: 'Gabungkan PDF' })).toBeDisabled();
  });

  it('memvalidasi rentang sebelum memisah', async () => {
    await open('split');
    expect(screen.getByText(/menghasilkan 4 file. Batasnya 3 file/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('radio', { name: /Per rentang/ }));
    const input = screen.getByLabelText('Rentang halaman');
    fireEvent.change(input, { target: { value: '1-9' } });
    expect(screen.getByText(/hanya punya 4 halaman/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Pisahkan PDF' })).toBeDisabled();
    fireEvent.change(input, { target: { value: '1-3, 4' } });
    expect(screen.getByText('2 file dari 4 halaman')).toBeInTheDocument();
    click('Pisahkan PDF');
    const ranges = [
      { from: 1, to: 3 },
      { from: 4, to: 4 },
    ];
    expect(await sent()).toEqual({ tool: 'split', by: { mode: 'ranges', ranges } });
  });

  it('menyusun halaman: putar, gandakan, dan hapus', async () => {
    await open('organize');
    expect(screen.getByRole('button', { name: 'Simpan susunan' })).toBeDisabled();
    click('Putar halaman 1 ke kiri');
    click('Gandakan halaman 1');
    click('Hapus halaman 3');
    click('Simpan susunan');
    expect(await sent()).toEqual({
      tool: 'organize',
      pages: [
        { page: 1, rotate: 270 },
        { page: 1, rotate: 270 },
        { page: 2, rotate: 0 },
        { page: 4, rotate: 0 },
      ],
    });
  });

  it('menampilkan ukuran sebelum dan sesudah kompresi', async () => {
    await open('compress');
    expect(screen.getByText(/menurunkan kualitas gambar/)).toBeInTheDocument();
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'completed' },
      files: [file('a', 'input', 1000), file('kecil', 'output', 250)],
    });
    click('Kompres PDF');
    expect(await screen.findByText('75%', {}, { timeout: 3000 })).toBeInTheDocument();
    expect(await sent()).toEqual({ tool: 'compress', preset: 'balanced' });
    expect(screen.getByRole('link', { name: 'Unduh hasil' })).toHaveAttribute(
      'href',
      '/api/jobs/job-1/download/kecil',
    );
  });

  it('menampilkan alasan gagal dan mengizinkan mencoba lagi', async () => {
    await open('compress');
    const error = { code: 'NOT_SMALLER', message: 'Tidak bisa diperkecil lagi.' };
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'failed', error },
      files: [file('a', 'input')],
    });
    click('Kompres PDF');
    expect(
      await screen.findByText('Tidak bisa diperkecil lagi.', {}, { timeout: 3000 }),
    ).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Kompres PDF' })).toBeEnabled();
  });
});
