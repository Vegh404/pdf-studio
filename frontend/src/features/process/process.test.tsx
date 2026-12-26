import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as api from '../../lib/api';
import { setLanguage } from '../../lib/i18n';
import type * as FontModule from '../editor/fonts';
import { UploadPanel } from '../upload/UploadPanel';

vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof api>()),
  getJob: vi.fn(),
  startProcess: vi.fn(),
}));
// PDF.js membutuhkan kanvas dan web worker yang tidak ada di jsdom.
const PDF = {
  numPages: 4,
  getPage: () => Promise.resolve({ getViewport: () => ({ width: 600, height: 800 }) }),
};
vi.mock('../editor/fonts', async (original) => {
  const fonts = await original<typeof FontModule>();
  const letters = new Map(Array.from({ length: 95 }, (_, index) => [index + 32, 0.5]));
  const metrics = new fonts.FontMetrics(letters);
  return {
    ...fonts,
    useFonts: () => ({
      fonts: { sans: metrics, 'sans-bold': metrics },
      failed: false,
      retry: () => undefined,
    }),
  };
});
const opened = vi.hoisted(() => ({ restricted: false }));
vi.mock('../pdf/usePdf', () => ({
  usePdf: (source: unknown) => ({ document: source ? PDF : null, error: null, ...opened }),
}));
vi.mock('../pdf/PageCanvas', () => ({ PageCanvas: () => null }));

const LIMITS: api.Limits = {
  max_upload_bytes: 1024,
  max_files_per_job: 20,
  max_job_bytes: 4096,
  retention_minutes: 30,
  max_pages_per_job: 2000,
  max_output_files: 3,
  ocr_max_pages: 100,
  ocr_languages: ['eng', 'ind'],
};
const JOB: api.Job = {
  id: 'job-1',
  tool: '',
  status: 'uploading',
  server_time: '2020-01-01T00:00:00Z',
  expires_at: '2020-01-01T00:30:00Z',
  error: null,
  progress: null,
  report: null,
};
const file = (id: string, role: api.JobFile['role'], size_bytes = 1000): api.JobFile => ({
  id,
  name: `${id}.pdf`,
  size_bytes,
  page_count: 4,
  role,
});

/** Membuka tool dengan file yang sudah terunggah, seperti setelah halaman dimuat ulang. */
async function open(id: string, inputs = ['a'], extension = 'pdf') {
  sessionStorage.setItem(`pdf-studio-job-${id}`, 'job-1');
  const files = inputs.map((name) => ({
    ...file(name, 'input'),
    name: `${name}.${extension}`,
  }));
  vi.mocked(api.getJob).mockResolvedValue({ job: JOB, files });
  const tool: api.Tool = {
    id,
    name: { id, en: id },
    description: { id: '', en: '' },
    category: 'organize',
    status: 'available',
    accepts: ['pdf'],
    multiple: id === 'merge' || id === 'image-to-pdf',
  };
  render(
    <MemoryRouter>
      <QueryClientProvider client={new QueryClient()}>
        <UploadPanel tool={tool} limits={LIMITS} />
      </QueryClientProvider>
    </MemoryRouter>,
  );
  await screen.findByText(`${inputs[0]}.${extension}`);
}

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const sent = async () => {
  await waitFor(() => expect(api.startProcess).toHaveBeenCalled());
  return vi.mocked(api.startProcess).mock.lastCall?.[1];
};

beforeEach(() => {
  opened.restricted = false;
  vi.resetAllMocks();
  sessionStorage.clear();
  vi.mocked(api.startProcess).mockResolvedValue({ ...JOB, status: 'queued' });
});

describe('proses', () => {
  it('mengirim urutan gabungan sesuai daftar', async () => {
    await open('merge', ['a', 'b']);
    // Status ditanyakan ulang setiap detik; server sungguhan tetap menjawab "queued".
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'queued' },
      files: [file('a', 'input'), file('b', 'input')],
    });
    click('Gabungkan 2 PDF');
    expect(await sent()).toEqual({ tool: 'merge', file_ids: ['a', 'b'] });
    expect(await screen.findByText(/Menunggu giliran di server/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Hapus a.pdf' })).toBeDisabled();
  });

  it('menampilkan pilihan, hasil, dan kegagalan dalam bahasa Inggris', async () => {
    setLanguage('en');
    await open('split');
    expect(screen.getByText(/would create 4 files. The limit is 3/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('radio', { name: /By range/ }));
    fireEvent.change(screen.getByLabelText('Page ranges'), { target: { value: '1-4' } });
    expect(screen.getByText('1 file from 4 pages')).toBeInTheDocument();
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'failed', error: { code: 'PAGE_OUT_OF_RANGE', params: { limit: 3 } } },
      files: [file('a', 'input')],
    });
    click('Split PDF');
    expect(await screen.findByText(/only has 3 pages/, {}, { timeout: 3000 })).toBeInTheDocument();
    // Pesan yang sudah tampil ikut berganti.
    act(() => setLanguage('id'));
    expect(screen.getByText(/hanya punya 3 halaman/)).toBeInTheDocument();
  });

  it('meminta minimal dua file untuk digabung', async () => {
    await open('merge');
    expect(screen.getByRole('button', { name: 'Gabungkan PDF' })).toBeDisabled();
  });

  it('memberi tahu file yang dibatasi pemiliknya sebelum mulai bekerja', async () => {
    opened.restricted = true;
    await open('edit');
    expect(screen.getByText(/dibatasi pemiliknya/)).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /editor/i })).not.toBeInTheDocument();
  });

  it('memasang watermark di semua halaman', async () => {
    await open('watermark');
    const input = await screen.findByLabelText('Isi teks');
    fireEvent.change(input, { target: { value: '  ' } });
    expect(screen.getByRole('button', { name: 'Pasang watermark' })).toBeDisabled();
    fireEvent.change(input, { target: { value: '你' } });
    expect(screen.getByText(/belum didukung font editor: 你/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Pasang watermark' })).toBeDisabled();
    click('DRAF');
    click('Pasang watermark');
    const options = await sent();
    expect(options).toMatchObject({ tool: 'watermark' });
    expect(options).toHaveProperty('pages.length', 4);
    expect(options).toHaveProperty('pages.3.objects.0.text', 'DRAF');
  });

  it('memberi nomor mulai dari halaman kedua', async () => {
    await open('page-numbers');
    fireEvent.click(await screen.findByLabelText('Lewati halaman pertama (sampul)'));
    fireEvent.change(screen.getByLabelText('Mulai dari'), { target: { value: '5' } });
    click('Pasang nomor halaman');
    const options = await sent();
    expect(options).toMatchObject({ tool: 'page-numbers' });
    expect(options).toHaveProperty('pages.0.objects', []);
    expect(options).toHaveProperty('pages.1.objects.0.text', '5');
    expect(options).toHaveProperty('pages.3.objects.0.text', '7');
  });

  it('menawarkan tanda tangan dengan keterangan bahwa itu gambar', async () => {
    await open('sign');
    expect(await screen.findByRole('button', { name: 'Buat tanda tangan' })).toBeEnabled();
    expect(screen.getByText(/bukan tanda tangan digital bersertifikat/)).toBeInTheDocument();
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
    const error = { code: 'NOT_SMALLER' };
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'failed', error },
      files: [file('a', 'input')],
    });
    click('Kompres PDF');
    expect(
      await screen.findByText(/tidak bisa diperkecil lagi/, {}, { timeout: 3000 }),
    ).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Kompres PDF' })).toBeEnabled();
  });

  it('mengubah dokumen Office tanpa menunggu pratinjau PDF', async () => {
    await open('docx-to-pdf', ['surat'], 'docx');
    expect(screen.getByText(/Makro tidak dijalankan/)).toBeInTheDocument();
    click('Ubah ke PDF');
    expect(await sent()).toEqual({ tool: 'docx-to-pdf' });
  });

  it('menjelaskan batasan dan menawarkan ekspor gambar', async () => {
    await open('pdf-to-docx');
    expect(screen.getByText(/tidak identik 100%/)).toBeInTheDocument();
    expect(screen.getByRole('link', { name: /sebagai gambar/ })).toHaveAttribute(
      'href',
      '/tools/pdf-to-image',
    );
    expect(screen.getByText(/bukan dokumen Office editable/)).toBeInTheDocument();
    click('Ubah ke Word');
    expect(await sent()).toEqual({ tool: 'pdf-to-docx' });
  });

  it('mengirim gaya angka untuk Excel', async () => {
    await open('pdf-to-xlsx');
    fireEvent.click(screen.getByRole('radio', { name: /Indonesia/ }));
    click('Ubah ke Excel');
    expect(await sent()).toEqual({ tool: 'pdf-to-xlsx', numbers: 'indonesian' });
  });

  it('mengirim urutan gambar dan ukuran halaman', async () => {
    await open('image-to-pdf', ['x', 'y'], 'png');
    expect(screen.getByRole('button', { name: 'Geser x.png' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('radio', { name: /Kertas A4/ }));
    click('Jadikan PDF 2 halaman');
    expect(await sent()).toEqual({ tool: 'image-to-pdf', file_ids: ['x', 'y'], page_size: 'a4' });
  });

  it('membatasi jumlah gambar yang diekspor', async () => {
    await open('pdf-to-image');
    const run = screen.getByRole('button', { name: 'Ekspor gambar' });
    // Dokumen 4 halaman, batas server 3 file.
    expect(run).toBeDisabled();
    fireEvent.change(screen.getByRole('textbox'), { target: { value: '2-3' } });
    fireEvent.click(screen.getByRole('radio', { name: /Cetak/ }));
    fireEvent.click(run);
    expect(await sent()).toEqual({
      tool: 'pdf-to-image',
      format: 'jpeg',
      dpi: 300,
      ranges: [{ from: 2, to: 3 }],
    });
  });

  it('menyarankan bahasa OCR sesuai antarmuka dan mengirim pilihannya', async () => {
    await open('ocr');
    expect(screen.getByRole('checkbox', { name: 'Indonesia' })).toBeChecked();
    const english = screen.getByRole('checkbox', { name: 'Inggris' });
    expect(english).not.toBeChecked();
    fireEvent.click(english);
    click('Kenali teks');
    expect(await sent()).toEqual({ tool: 'ocr', languages: ['ind', 'eng'] });
  });

  it('menampilkan kemajuan lalu mutu OCR apa adanya', async () => {
    await open('ocr');
    const working: api.Job = { ...JOB, status: 'processing', progress: 40 };
    vi.mocked(api.startProcess).mockResolvedValue(working);
    vi.mocked(api.getJob).mockResolvedValue({ job: working, files: [file('a', 'input')] });
    const report = {
      pages: 6,
      confidence: 61,
      low: [1, 2, 3],
      empty: [5],
      kept: [],
      straightened: [],
    };
    click('Kenali teks');
    expect(await screen.findByText('Memproses dokumen… 40%')).toBeInTheDocument();
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'completed', report },
      files: [file('hasil', 'output')],
    });
    expect(await screen.findByText(/rata-rata 61%/, {}, { timeout: 3000 })).toHaveTextContent(
      'Banyak kata yang mungkin salah.',
    );
    expect(screen.getByText(/Halaman 1–3: sulit dibaca/)).toBeInTheDocument();
    expect(screen.getByText(/Halaman 5: kosong/)).toBeInTheDocument();
    expect(screen.queryByText(/sudah punya teks, jadi/)).toBeNull();
  });

  it('mengunci hanya dengan password yang diulang dengan benar', async () => {
    await open('lock');
    const fill = (label: string, value: string) =>
      fireEvent.change(screen.getByLabelText(label), { target: { value } });
    const run = () => screen.getByRole('button', { name: 'Kunci PDF' });
    expect(run()).toBeDisabled();
    fill('Password baru', 'abc');
    expect(screen.getByText(/Minimal 4 karakter/)).toBeInTheDocument();
    fill('Password baru', 'kucing');
    fill('Ulangi password', 'kucink');
    expect(screen.getByText('Kedua password tidak sama.')).toBeInTheDocument();
    expect(run()).toBeDisabled();
    fill('Ulangi password', 'kucing');
    expect(screen.getByLabelText('Password baru')).toHaveAttribute('type', 'password');
    fireEvent.click(screen.getByRole('checkbox', { name: 'Tampilkan password' }));
    expect(screen.getByLabelText('Password baru')).toHaveAttribute('type', 'text');
    fireEvent.click(run());
    expect(await sent()).toEqual({ tool: 'lock', password: 'kucing' });
  });

  it('membuka kunci dan memperbaiki file yang tidak bisa dibaca browser', async () => {
    opened.restricted = true;
    await open('unlock');
    fireEvent.change(screen.getByLabelText('Password PDF ini'), { target: { value: '1' } });
    click('Buka kunci PDF');
    expect(await sent()).toEqual({ tool: 'unlock', password: '1' });
  });

  it('melaporkan halaman yang tidak terselamatkan', async () => {
    await open('repair');
    vi.mocked(api.getJob).mockResolvedValue({
      job: {
        ...JOB,
        status: 'completed',
        report: { pages: 4, confidence: null, low: [], empty: [3, 4], kept: [], straightened: [] },
      },
      files: [file('a', 'input'), file('a-diperbaiki', 'output')],
    });
    click('Perbaiki PDF');
    expect(await sent()).toEqual({ tool: 'repair' });
    expect(
      await screen.findByText('2 dari 4 halaman berisi.', {}, { timeout: 3000 }),
    ).toBeInTheDocument();
    expect(screen.getByText(/Halaman 3–4: kosong/)).toBeInTheDocument();
    expect(screen.queryByText(/Keyakinan/)).toBeNull();
  });

  it('memberi tahu jika layanan OCR sedang tidak aktif', async () => {
    const languages = LIMITS.ocr_languages;
    LIMITS.ocr_languages = [];
    try {
      await open('ocr');
      expect(screen.getByText(/OCR sedang tidak aktif/)).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Kenali teks' })).toBeNull();
    } finally {
      LIMITS.ocr_languages = languages;
    }
  });

  it('tidak menawarkan pratinjau untuk hasil Office', async () => {
    await open('pdf-to-docx');
    vi.mocked(api.getJob).mockResolvedValue({
      job: { ...JOB, status: 'completed' },
      files: [{ ...file('hasil', 'output'), name: 'hasil.docx', page_count: null }],
    });
    vi.mocked(api.startProcess).mockResolvedValue({ ...JOB, status: 'processing' });
    click('Ubah ke Word');
    expect(await screen.findByText('hasil.docx', {}, { timeout: 3000 })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Pratinjau hasil.docx' })).toBeNull();
    expect(screen.getByText(/Disusun ulang dari PDF/)).toBeInTheDocument();
  });
});
