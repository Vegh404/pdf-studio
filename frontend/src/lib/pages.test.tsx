import { act, render } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { setLanguage } from './i18n';
import { id } from './i18n/id';
import { PAGES } from './pages';
import { usePageMeta } from './usePageMeta';

function Page({ path }: { path: string }) {
  usePageMeta(path);
  return null;
}

describe('keterangan halaman', () => {
  beforeEach(() => {
    document.head.innerHTML = '<meta name="description" content="" />';
  });

  it('ada untuk setiap tool, unik, dan muat di hasil pencarian', () => {
    const tools = Object.keys(id.chat.links).filter(
      (name) => !['tools', 'convert', 'about', 'privacy'].includes(name),
    );
    expect(Object.keys(PAGES).filter((path) => path.startsWith('/tools/'))).toEqual(
      expect.arrayContaining(tools.map((name) => `/tools/${name}`)),
    );
    const texts = Object.values(PAGES).flatMap((page) => [page.id, page.en]);
    expect(new Set(texts.map(({ title }) => title)).size).toBe(texts.length);
    expect(texts.filter(({ title }) => title.length > 65)).toEqual([]);
    expect(texts.filter(({ description }) => description.length > 160)).toEqual([]);
    expect(Object.keys(PAGES).filter((path) => path.includes('admin'))).toEqual([]);
  });

  it('mengikuti halaman dan bahasa, dan menyembunyikan halaman yang tidak dikenal', () => {
    const robots = () => document.querySelector('meta[name="robots"]')?.getAttribute('content');
    const { rerender } = render(<Page path="/tools/merge/" />);
    expect(document.title).toBe('Gabung PDF Online Gratis | PDF Studio');
    act(() => setLanguage('en'));
    expect(document.title).toBe('Merge PDF Online Free | PDF Studio');
    rerender(<Page path="/tidak-ada" />);
    expect([document.title, robots()]).toEqual(['PDF Studio', 'noindex']);
    rerender(<Page path="/" />);
    expect(robots()).toBeUndefined();
  });
});
