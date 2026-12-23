import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { MemoryRouter, Route, Routes } from 'react-router';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import AdminPage from '../../pages/AdminPage';

const SIGNED_OUT: [number, unknown] = [401, { error: { code: 'NOT_SIGNED_IN' } }];
const OVERVIEW = {
  usage: {
    totals: { jobs: 9, completed: 6, failed: 1, cancelled: 1, expired: 1, files: 8 },
    days: [{ date: '2026-03-01', completed: 6, failed: 1 }],
    tools: [{ tool: 'merge', jobs: 9, completed: 6, failed: 1 }],
  },
  now: { queued: 0, processing: 2, stored: 3, database_bytes: 1024, database_version: '18.1' },
  storage_bytes: 2048,
  cleanup: 'degraded',
  processing: 'down',
  ocr_languages: [],
};
const SETTINGS = {
  max_upload_mb: 20,
  max_upload_mb_limit: 50,
  retention_minutes: 30,
  retention_minutes_min: 5,
  retention_minutes_max: 30,
};

let replies: Record<string, [number, unknown]>;
const calls: [string, string, unknown][] = [];

beforeEach(() => {
  calls.length = 0;
  replies = {
    'GET /me': [200, { username: 'budi', role: 'admin' }],
    'GET /overview?days=7': [200, OVERVIEW],
    'GET /settings': [200, SETTINGS],
  };
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init: RequestInit = {}) => {
      const path = url.replace('/api/admin', '');
      const method = init.method ?? 'GET';
      calls.push([method, path, init.body ? JSON.parse(String(init.body)) : null]);
      const [status, body] = replies[`${method} ${path}`] ?? [
        404,
        { error: { code: 'NOT_FOUND' } },
      ];
      return new Response(status === 204 ? null : JSON.stringify(body), { status });
    }),
  );
});

function open(path = '/admin') {
  render(
    <MemoryRouter initialEntries={[path]}>
      <Routes>
        <Route path="/admin/:tab?" element={<AdminPage />} />
      </Routes>
    </MemoryRouter>,
  );
}

describe('admin', () => {
  it('tidak meminta data apa pun sebelum login berhasil', async () => {
    replies['GET /me'] = SIGNED_OUT;
    replies['POST /login'] = [401, { error: { code: 'INVALID_LOGIN' } }];
    open();
    fireEvent.change(await screen.findByLabelText('Nama akun'), { target: { value: 'budi' } });
    fireEvent.change(screen.getByLabelText('Password'), { target: { value: 'salah' } });
    fireEvent.click(screen.getByRole('button', { name: 'Masuk' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('Nama akun atau password salah.');
    expect(screen.getByLabelText('Password')).toHaveValue('');
    expect(calls.some(([, path]) => path.startsWith('/overview'))).toBe(false);

    fireEvent.change(screen.getByLabelText('Password'), { target: { value: 'benar' } });
    replies['POST /login'] = [204, null];
    replies['GET /me'] = [200, { username: 'budi', role: 'admin' }];
    fireEvent.click(screen.getByRole('button', { name: 'Masuk' }));
    expect(await screen.findByRole('heading', { name: 'Dashboard admin' })).toBeInTheDocument();
  });

  it('menampilkan angka server dan kondisi pekerja apa adanya', async () => {
    open();
    const total = await screen.findByText('Total pekerjaan');
    expect(total.parentElement).toHaveTextContent('9');
    expect(screen.getByText('Mati')).toBeInTheDocument();
    expect(screen.getByText('Tertunda')).toBeInTheDocument();
    expect(screen.getByText('Tidak ada')).toBeInTheDocument();
  });

  it('menutup data begitu sesi habis', async () => {
    open();
    await screen.findByText('Total pekerjaan');
    replies['GET /overview?days=30'] = SIGNED_OUT;
    fireEvent.click(screen.getByRole('button', { name: '30 hari' }));
    expect(await screen.findByRole('heading', { name: 'Masuk admin' })).toBeInTheDocument();
    expect(screen.queryByText('Total pekerjaan')).not.toBeInTheDocument();
  });

  it('mengirim filter pekerjaan ke server', async () => {
    const page = { items: [], total: 0, page_size: 25 };
    replies['GET /jobs?page=1'] = [200, page];
    replies['GET /jobs?state=failed&page=1'] = [200, page];
    open('/admin/jobs');
    expect(await screen.findByText('Tidak ada pekerjaan yang cocok.')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Status'), { target: { value: 'failed' } });
    await waitFor(() =>
      expect(calls.map(([, path]) => path)).toContain('/jobs?state=failed&page=1'),
    );
  });

  it('menyimpan batas unggahan dan masa simpan', async () => {
    replies['PUT /settings'] = [200, { ...SETTINGS, max_upload_mb: 10 }];
    open('/admin/settings');
    const input = await screen.findByLabelText(/Ukuran maksimal/);
    expect(input).toHaveAttribute('max', '50');
    fireEvent.change(input, { target: { value: '10' } });
    fireEvent.click(screen.getByRole('button', { name: 'Simpan' }));
    expect(await screen.findByText('Pengaturan tersimpan.')).toBeInTheDocument();
    expect(calls).toContainEqual([
      'PUT',
      '/settings',
      { max_upload_mb: 10, retention_minutes: 30 },
    ]);
  });

  it('tidak memberi tombol simpan kepada akun yang hanya melihat', async () => {
    replies['GET /me'] = [200, { username: 'tamu', role: 'viewer' }];
    open('/admin/settings');
    expect(await screen.findByText(/hanya boleh melihat pengaturan/)).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Simpan' })).not.toBeInTheDocument();
    const form = screen.getByRole('button', { name: 'Ganti password' }).closest('form');
    expect(within(form as HTMLElement).getByLabelText('Password sekarang')).toBeEnabled();
  });
});
