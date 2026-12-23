import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { HomePage } from '../../pages/HomePage';
import { remember } from '../upload/session';

const tool = (id: string) => ({
  id,
  name: { id, en: id },
  description: { id: '', en: '' },
  category: 'organize',
  status: 'available',
  accepts: ['pdf'],
  multiple: false,
});
const EMPTY = { days: [], files: 0, conversions: 0, edits: 0, success_rate: null };
const LIMITS = { retention_minutes: 10 };

const job = (status: string, minutes: number, roles: string[]) => ({
  job: {
    id: `job-${status}`,
    status,
    server_time: '2026-03-01T00:00:00Z',
    expires_at: new Date(Date.UTC(2026, 2, 1, 0, minutes)).toISOString(),
  },
  files: roles.map((role) => ({ id: `f-${role}`, role, name: `${status}-${role}.pdf` })),
});

function open(replies: Record<string, [unknown, number?]>) {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) => {
      const [body, status = 200] = replies[url] ?? [null, 500];
      return new Response(JSON.stringify(body), { status });
    }),
  );
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <MemoryRouter>
        <HomePage />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

afterEach(() => sessionStorage.clear());

describe('beranda', () => {
  it('memakai masa simpan dari server dan tidak mengarang statistik', async () => {
    open({ '/api/tools': [{ tools: [], limits: LIMITS }], '/api/stats': [EMPTY] });
    expect(await screen.findByText('dalam 10 menit')).toBeInTheDocument();
    expect(await screen.findByText(/Belum ada file yang diproses/)).toBeInTheDocument();
    expect(screen.queryByRole('table')).not.toBeInTheDocument();
    expect(screen.getByText(/Belum ada dokumen/)).toBeInTheDocument();
  });

  it('mengaku gagal jika statistik tidak bisa dimuat', async () => {
    open({ '/api/tools': [{ tools: [], limits: LIMITS }] });
    expect(await screen.findByText('Statistik belum bisa dimuat.')).toBeInTheDocument();
  });

  it('hanya menampilkan dokumen tab ini yang masih berlaku', async () => {
    for (const id of ['merge', 'split', 'ocr', 'edit']) remember(id, id);
    open({
      '/api/tools': [
        { tools: ['merge', 'split', 'ocr', 'edit', 'compress'].map(tool), limits: LIMITS },
      ],
      '/api/stats': [EMPTY],
      '/api/jobs/merge': [job('completed', 12, ['input', 'output'])],
      '/api/jobs/split': [job('uploading', 25, ['input'])],
      '/api/jobs/ocr': [{ error: { code: 'JOB_EXPIRED' } }, 410],
      '/api/jobs/edit': [job('completed', -1, ['output'])],
    });
    const download = await screen.findByRole('link', { name: 'Unduh completed-output.pdf' });
    expect(download).toHaveAttribute('href', '/api/jobs/job-completed/download/f-output');
    expect(screen.getByRole('link', { name: 'Lanjutkan uploading-input.pdf' })).toHaveAttribute(
      'href',
      '/tools/split',
    );
    expect(screen.getAllByText(/menit lagi/).map((node) => node.textContent)).toEqual([
      '25 menit lagi',
      '12 menit lagi',
    ]);
  });
});
