import { useEffect } from 'react';
import { useLanguage } from './i18n';
import { pageAddress, PAGES } from './pages';

const content = (name: string) => document.querySelector<HTMLMetaElement>(`meta[name="${name}"]`);

/** Menyamakan judul dan keterangan halaman dengan alamat yang sedang dibuka. */
export function usePageMeta(pathname: string) {
  const language = useLanguage();
  useEffect(() => {
    const path = pathname.replace(/(.)\/+$/, '$1');
    const page = PAGES[path]?.[language];
    document.title = page?.title ?? 'PDF Studio';
    if (page) content('description')?.setAttribute('content', page.description);
    document
      .querySelector('link[rel="canonical"]')
      ?.setAttribute('href', window.location.origin + pageAddress(path, language));

    // Halaman yang tidak dikenal tetap berstatus 200, jadi mesin pencari diberi tahu di sini.
    const robots = content('robots');
    if (page) robots?.remove();
    else if (!robots) {
      const meta = document.createElement('meta');
      meta.name = 'robots';
      meta.content = 'noindex';
      document.head.append(meta);
    }
  }, [pathname, language]);
}
