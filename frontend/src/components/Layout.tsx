import { Moon, Sun } from 'lucide-react';
import { useEffect } from 'react';
import { Link, NavLink, Outlet, useLocation } from 'react-router';
import { useTheme } from '../lib/theme';

const NAV = [
  { to: '/tools', label: 'Tools' },
  { to: '/privasi', label: 'Privasi' },
];

export function Layout() {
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
        Langsung ke konten
      </a>
      <header className="sticky top-0 z-10 border-b border-line bg-canvas/90 backdrop-blur">
        <div className="mx-auto flex h-16 max-w-6xl items-center gap-2 px-4 sm:px-6">
          <Link to="/" className="mr-auto flex items-center gap-2.5 font-extrabold tracking-tight">
            <img src="/icon.svg" alt="" className="size-8" />
            <span className="hidden min-[360px]:inline">PDF Studio</span>
          </Link>
          <nav aria-label="Utama" className="flex gap-1">
            {NAV.map(({ to, label }) => (
              <NavLink
                key={to}
                to={to}
                className={({ isActive }) =>
                  `rounded-lg px-3 py-2.5 text-sm font-semibold transition-colors ${
                    isActive ? 'bg-brand/10 text-brand' : 'text-muted hover:text-ink'
                  }`
                }
              >
                {label}
              </NavLink>
            ))}
          </nav>
          <button
            type="button"
            onClick={toggle}
            aria-label={dark ? 'Gunakan tema terang' : 'Gunakan tema gelap'}
            className="grid size-11 cursor-pointer place-items-center rounded-lg text-muted transition-colors hover:text-ink"
          >
            {dark ? <Sun size={20} aria-hidden /> : <Moon size={20} aria-hidden />}
          </button>
        </div>
      </header>
      <main id="konten" className="mx-auto w-full max-w-6xl flex-1 px-4 sm:px-6">
        <Outlet />
      </main>
      <footer className="mt-20 border-t border-line">
        <div className="mx-auto flex max-w-6xl flex-wrap justify-between gap-3 px-4 py-8 text-sm text-muted sm:px-6">
          <p>PDF Studio</p>
          <Link to="/privasi" className="font-semibold hover:text-ink">
            Privasi dan masa simpan file
          </Link>
        </div>
      </footer>
    </div>
  );
}
