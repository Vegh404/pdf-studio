import { Moon, Sun } from 'lucide-react';
import { useEffect } from 'react';
import { Link, NavLink, Outlet, useLocation } from 'react-router';
import { LANGUAGES, setLanguage, useLanguage, useText } from '../lib/i18n';
import { useTheme } from '../lib/theme';

/** Setiap nama bahasa ditulis dalam bahasanya sendiri, supaya selalu dikenali penuturnya. */
function LanguageSwitch() {
  const t = useText();
  const language = useLanguage();
  return (
    <div role="group" aria-label={t.layout.language} className="flex rounded-lg bg-line/60 p-1">
      {LANGUAGES.map(({ value, label, name }) => (
        <button
          key={value}
          type="button"
          lang={value}
          aria-label={name}
          aria-pressed={value === language}
          onClick={() => setLanguage(value)}
          className={`h-9 min-w-9 cursor-pointer rounded-md px-2 text-xs font-bold transition-colors ${
            value === language ? 'bg-surface text-ink shadow-card' : 'text-muted hover:text-ink'
          }`}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

export function Layout() {
  const t = useText();
  const nav = [
    { to: '/tools', label: t.layout.tools },
    { to: '/privacy', label: t.layout.privacy },
  ];
  const { dark, toggle } = useTheme();
  const { pathname } = useLocation();

  useEffect(() => {
    window.scrollTo(0, 0);
  }, [pathname]);

  return (
    <div className="flex min-h-dvh flex-col">
      <a
        href="#konten"
        className="sr-only z-20 rounded-lg bg-brand px-4 py-2 text-on-brand focus:not-sr-only focus:absolute focus:top-3 focus:left-3"
      >
        {t.layout.skip}
      </a>
      <header className="sticky top-0 z-10 border-b border-line bg-canvas/90 backdrop-blur">
        <div className="mx-auto flex h-16 max-w-6xl items-center gap-1 px-3 sm:gap-2 sm:px-6">
          <Link to="/" className="mr-auto flex items-center gap-2.5 font-extrabold tracking-tight">
            <img src="/icon.svg" alt="" className="size-8" />
            <span className="max-[480px]:sr-only">PDF Studio</span>
          </Link>
          <nav aria-label={t.layout.nav} className="flex sm:gap-1">
            {nav.map(({ to, label }) => (
              <NavLink
                key={to}
                to={to}
                className={({ isActive }) =>
                  `rounded-lg px-2 py-2.5 text-sm font-semibold sm:px-3 transition-colors ${
                    isActive ? 'bg-brand/10 text-brand' : 'text-muted hover:text-ink'
                  }`
                }
              >
                {label}
              </NavLink>
            ))}
          </nav>
          <LanguageSwitch />
          <button
            type="button"
            onClick={toggle}
            aria-label={dark ? t.layout.useLight : t.layout.useDark}
            className="grid size-11 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink"
          >
            {dark ? <Sun size={20} aria-hidden /> : <Moon size={20} aria-hidden />}
          </button>
        </div>
      </header>
      <main id="konten" className="mx-auto w-full max-w-6xl flex-1 overflow-x-clip px-4 sm:px-6">
        <Outlet />
      </main>
      <footer className="mt-20 border-t border-line">
        <div className="mx-auto flex max-w-6xl flex-wrap justify-between gap-3 px-4 py-8 text-sm text-muted sm:px-6">
          <p>PDF Studio</p>
          <Link to="/privacy" className="font-semibold hover:text-ink">
            {t.layout.privacyLong}
          </Link>
        </div>
      </footer>
    </div>
  );
}
