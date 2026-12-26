import { Heart, Menu, Moon, Sun, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link, Outlet, useLocation } from 'react-router';
import { LANGUAGES, setLanguage, useLanguage, useText } from '../lib/i18n';
import { ColorThemePicker } from './ColorThemePicker';
import { ErrorBoundary } from './ErrorBoundary';
import { Admirer, Scene } from './Scene';
import { Chat } from '../features/chat/Chat';
import { ADMIRER, SCENE } from '../lib/mascots';
import { useOnline } from '../lib/online';
import { useTheme } from '../lib/theme';
import { usePageMeta } from '../lib/usePageMeta';

/** Setiap nama bahasa ditulis dalam bahasanya sendiri, supaya selalu dikenali penuturnya. */
export function LanguageSwitch() {
  const t = useText();
  const language = useLanguage();
  return (
    <div
      role="group"
      aria-label={t.layout.language}
      className="flex rounded-full border border-line bg-glass p-1"
    >
      {LANGUAGES.map(({ value, label, name }) => (
        <button
          key={value}
          type="button"
          lang={value}
          aria-label={name}
          aria-pressed={value === language}
          onClick={() => setLanguage(value)}
          className={`h-9 min-w-9 cursor-pointer rounded-full px-2 text-xs font-bold transition-colors ${
            value === language ? 'bg-brand text-on-brand' : 'text-muted hover:text-ink'
          }`}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

export function ThemeSwitch() {
  const t = useText();
  const { dark, toggle } = useTheme();
  const part = (on: boolean) =>
    `grid size-9 place-items-center rounded-full transition-colors ${
      on ? 'bg-brand text-on-brand' : 'text-muted max-sm:hidden'
    }`;
  return (
    <button
      type="button"
      onClick={toggle}
      aria-label={dark ? t.layout.useLight : t.layout.useDark}
      className="flex cursor-pointer rounded-full border border-line bg-glass p-1"
    >
      <span className={part(!dark)}>
        <Sun size={17} aria-hidden />
      </span>
      <span className={part(dark)}>
        <Moon size={17} aria-hidden />
      </span>
    </button>
  );
}

const LINKS = [
  { key: 'home', to: '/' },
  { key: 'convert', to: '/tools?category=convert' },
  { key: 'edit', to: '/tools/edit' },
  { key: 'merge', to: '/tools/merge' },
  { key: 'split', to: '/tools/split' },
  { key: 'compress', to: '/tools/compress' },
  { key: 'ocr', to: '/tools/ocr' },
  { key: 'tools', to: '/tools' },
  { key: 'about', to: '/about' },
] as const;

export function Layout() {
  const t = useText();
  const { pathname, search, key } = useLocation();
  const [menuAt, setMenuAt] = useState<string | null>(null);
  // Menu tertutup sendiri begitu berpindah halaman.
  const open = menuAt === key;
  const address = pathname + (search === '?category=convert' ? search : '');
  const home = pathname === '/';
  const scene = SCENE.light !== undefined && /^\/tools(\/|$)/.test(pathname);
  const admired = ADMIRER !== undefined && pathname === '/about';
  const online = useOnline();
  usePageMeta(pathname);

  useEffect(() => {
    window.scrollTo(0, 0);
  }, [pathname]);

  return (
    <div className="flex min-h-dvh flex-col">
      {scene && <Scene />}
      {admired && <Admirer />}
      <a
        href="#konten"
        className="sr-only z-30 rounded-lg bg-brand px-4 py-2 text-on-brand focus:not-sr-only focus:absolute focus:top-3 focus:left-3"
      >
        {t.layout.skip}
      </a>
      <header
        className="sticky top-0 z-20 border-b border-line/70 bg-glass backdrop-blur-md"
        onKeyDown={(event) => event.key === 'Escape' && setMenuAt(null)}
      >
        <div className="relative mx-auto flex h-16 max-w-[1600px] items-center gap-2 px-3 sm:gap-3 sm:px-6">
          <Link to="/" className="flex items-center gap-2.5 text-xl font-extrabold tracking-tight">
            <img src="/icon.svg" alt="" className="size-10" />
            <span className="max-[430px]:sr-only">
              PDF <span className="text-brand">Studio</span>
            </span>
          </Link>
          <nav
            id="menu"
            aria-label={t.layout.nav}
            className={`${open ? 'flex' : 'hidden'} absolute inset-x-0 top-full flex-col gap-1 border-b border-line bg-surface p-4 shadow-card xl:static xl:ml-5 xl:flex xl:flex-row xl:border-0 xl:bg-transparent xl:p-0 xl:shadow-none`}
          >
            {LINKS.map(({ key: name, to }) => (
              <Link
                key={name}
                to={to}
                aria-current={address === to ? 'page' : undefined}
                className={`rounded-full px-3.5 py-2.5 text-sm font-semibold transition-colors ${
                  address === to
                    ? 'bg-brand text-on-brand'
                    : 'text-ink hover:bg-brand/10 hover:text-brand'
                }`}
              >
                {t.layout.links[name]}
              </Link>
            ))}
          </nav>
          <div className="ml-auto flex items-center gap-2">
            <LanguageSwitch />
            <ThemeSwitch />
            <ColorThemePicker />
            <button
              type="button"
              aria-label={t.layout.menu}
              aria-expanded={open}
              aria-controls="menu"
              onClick={() => setMenuAt(open ? null : key)}
              className="grid size-11 cursor-pointer place-items-center rounded-full xl:hidden"
            >
              {open ? <X size={22} aria-hidden /> : <Menu size={22} aria-hidden />}
            </button>
          </div>
        </div>
      </header>
      {!online && (
        <p role="status" className="bg-warn/25 px-4 py-3 text-center text-sm font-semibold">
          {t.layout.offline}
        </p>
      )}
      <main
        id="konten"
        className={`mx-auto w-full flex-1 overflow-x-clip px-4 sm:px-6 ${home ? 'max-w-[1600px]' : scene || admired ? 'max-w-6xl xl:max-w-[1600px]' : 'max-w-6xl'}`}
      >
        <ErrorBoundary key={pathname}>
          {/* Di halaman bergambar, sisi kanan milik Lavi. */}
          <div
            className={`page-enter ${scene ? 'xl:max-w-[62%]' : admired ? 'beside-admirer' : ''}`}
          >
            <Outlet />
          </div>
        </ErrorBoundary>
      </main>
      <footer className="mt-16 border-t border-line/70 bg-glass">
        <div className="mx-auto flex max-w-[1600px] flex-wrap items-center justify-between gap-x-6 gap-y-3 px-4 pt-6 pb-24 text-sm sm:px-6 lg:pr-40 lg:pb-6">
          <p className="flex items-center gap-1.5 font-semibold">
            © {new Date().getFullYear()}
            <Link to="/about" className="py-2 hover:text-brand hover:underline">
              hwasalty
            </Link>
            <Heart size={14} aria-hidden className="fill-ocr text-ocr" />
          </p>
          <Link to="/privacy" className="py-2 font-semibold text-muted hover:text-ink">
            {t.layout.privacyLong}
          </Link>
        </div>
      </footer>
      <Chat />
    </div>
  );
}
