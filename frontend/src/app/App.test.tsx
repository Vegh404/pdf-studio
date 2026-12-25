import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, it, vi } from 'vitest';
import themeScript from '../../public/theme.js?raw';
import { MASCOTS } from '../features/home/mascots';
import { COLOR_THEMES } from '../lib/theme';
import { AppRoutes } from './AppRoutes';

const TOOLS = {
  tools: [
    {
      id: 'merge',
      name: { id: 'Gabung PDF', en: 'Merge PDF' },
      description: { id: 'Satukan.', en: 'Combine.' },
      category: 'organize',
      status: 'upload_only',
      accepts: ['pdf'],
      multiple: true,
    },
    {
      id: 'docx-to-pdf',
      name: { id: 'Word ke PDF', en: 'Word to PDF' },
      description: { id: 'Ubah DOCX.', en: 'Convert DOCX.' },
      category: 'convert',
      status: 'coming_soon',
      accepts: ['docx'],
      multiple: false,
    },
  ],
  limits: {
    max_upload_bytes: 1024,
    max_files_per_job: 2,
    max_job_bytes: 4096,
    retention_minutes: 30,
  },
};

function open(path: string) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={[path]}>
        <AppRoutes />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

const respond = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });

describe('halaman tools', () => {
  it('menyaring tool dan hanya menautkan yang berfungsi', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => respond(TOOLS)),
    );
    open('/tools');
    expect(await screen.findByText('Gabung PDF')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Gabung PDF' })).toHaveAttribute(
      'href',
      '/tools/merge',
    );
    expect(screen.queryByRole('link', { name: 'Word ke PDF' })).not.toBeInTheDocument();

    fireEvent.change(screen.getByLabelText('Cari tool'), { target: { value: 'word' } });
    expect(screen.queryByText('Gabung PDF')).not.toBeInTheDocument();
    expect(screen.getByText('Word ke PDF')).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText('Cari tool'), { target: { value: 'xyz' } });
    expect(screen.getByText(/Tidak ada tool yang cocok/)).toBeInTheDocument();
  });

  it('menampilkan pesan API lalu pulih setelah dicoba lagi', async () => {
    const error = { error: { code: 'SERVICE_UNAVAILABLE', message: 'Pesan server.' } };
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValueOnce(respond(error, 503)).mockResolvedValueOnce(respond(TOOLS)),
    );
    open('/tools');
    expect(await screen.findByText(/Layanan sedang tidak tersedia/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Coba lagi' }));
    expect(await screen.findByText('Gabung PDF')).toBeInTheDocument();
  });

  it('menjelaskan ketika server tidak terjangkau', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('failed')));
    open('/tools');
    expect(await screen.findByText(/Server tidak dapat dihubungi/)).toBeInTheDocument();
  });
});

describe('kerangka aplikasi', () => {
  it('berganti bahasa tanpa memuat ulang dan mengingat pilihannya', async () => {
    const error = { error: { code: 'SERVICE_UNAVAILABLE', message: 'Pesan server.' } };
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValueOnce(respond(error, 503)).mockResolvedValueOnce(respond(TOOLS)),
    );
    open('/tools');
    expect(await screen.findByText(/Layanan sedang tidak tersedia/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'English' }));
    expect(screen.getByText(/The service is not available/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(await screen.findByRole('link', { name: 'Merge PDF' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'English' })).toHaveAttribute('aria-pressed', 'true');
    expect(document.documentElement.lang).toBe('en');
    expect(localStorage.getItem('pdf-studio-language')).toBe('en');
  });

  it('menyimpan pilihan tema', () => {
    open('/');
    fireEvent.click(screen.getByRole('button', { name: 'Gunakan tema gelap' }));
    expect(document.documentElement).toHaveClass('dark');
    expect(localStorage.getItem('pdf-studio-theme')).toBe('dark');
  });

  it('mengganti maskot setelah gambar tema gelap siap', () => {
    const { light, dark } = MASCOTS;
    MASCOTS.dark = '/gelap.webp';
    try {
      open('/');
      const visible = () => screen.getByRole('img', { name: /Maskot PDF Studio/ });
      fireEvent.load(visible());
      fireEvent.click(screen.getByRole('button', { name: 'Gunakan tema gelap' }));
      expect(visible()).toHaveAttribute('src', light);
      fireEvent.load(document.querySelector('img[src="/gelap.webp"]') as Element);
      expect(visible()).toHaveAttribute('src', '/gelap.webp');
      fireEvent.click(screen.getByRole('button', { name: 'Gunakan tema terang' }));
      expect(visible()).toHaveAttribute('src', light);
    } finally {
      MASCOTS.dark = dark;
    }
  });

  it('mengganti warna, mengingatnya, dan bisa dikembalikan', () => {
    open('/');
    const button = screen.getByRole('button', { name: 'Tema warna' });
    fireEvent.click(button);
    expect(screen.getByRole('radio', { name: 'Lavender Dream' })).toBeChecked();
    fireEvent.click(screen.getByRole('radio', { name: 'Ocean Breeze' }));
    expect(document.documentElement.dataset.color).toBe('ocean');
    expect(localStorage.getItem('pdf-studio-color')).toBe('ocean');

    fireEvent.click(screen.getByRole('button', { name: 'Reset' }));
    expect(screen.getByRole('radio', { name: 'Lavender Dream' })).toBeChecked();
    expect(document.documentElement.dataset.color).toBeUndefined();
    expect(localStorage.getItem('pdf-studio-color')).toBeNull();

    fireEvent.keyDown(screen.getByRole('radio', { name: 'Lavender Dream' }), { key: 'Escape' });
    expect(screen.queryByRole('radio')).not.toBeInTheDocument();
    expect(button).toHaveFocus();
    fireEvent.click(button);
    fireEvent.pointerDown(document.body);
    expect(screen.queryByRole('radio')).not.toBeInTheDocument();
  });

  it('memasang setiap warna tersimpan sebelum render dan mengabaikan nilai asing', () => {
    const root = document.documentElement;
    vi.stubGlobal('matchMedia', () => ({ matches: false }));
    for (const { id } of COLOR_THEMES.slice(1)) {
      localStorage.setItem('pdf-studio-color', id);
      new Function(themeScript)();
      expect(root.dataset.color).toBe(id);
    }
    delete root.dataset.color;
    localStorage.setItem('pdf-studio-color', 'toString');
    new Function(themeScript)();
    expect(root.dataset.color).toBeUndefined();
  });

  it('mengenalkan pembuatnya dalam dua bahasa', () => {
    open('/');
    fireEvent.click(screen.getByRole('link', { name: 'hwasalty' }));
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(/Mimpi kecil/);
    expect(screen.getByRole('link', { name: /Portofolio/ })).toHaveAttribute(
      'href',
      'https://hwasalty.com',
    );
    expect(screen.getByRole('link', { name: /GitHub/ })).toHaveAttribute(
      'href',
      'https://github.com/Vegh404',
    );
    expect(screen.getByRole('link', { name: /Instagram/ })).toHaveAttribute(
      'href',
      'https://www.instagram.com/hwasalty_',
    );
    fireEvent.click(screen.getByRole('button', { name: 'English' }));
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(/A little dream/);
  });

  it('menangani alamat yang tidak dikenal', () => {
    open('/tidak-ada');
    expect(screen.getByRole('heading', { name: 'Halaman tidak ditemukan' })).toBeInTheDocument();
  });
});
