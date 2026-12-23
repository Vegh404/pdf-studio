import { ArrowRight, Star } from 'lucide-react';
import type { CSSProperties } from 'react';
import { Link } from 'react-router';
import compress from '../../assets/icons/compress.svg';
import convert from '../../assets/icons/convert.svg';
import edit from '../../assets/icons/edit.svg';
import merge from '../../assets/icons/merge.svg';
import ocr from '../../assets/icons/ocr.svg';
import split from '../../assets/icons/split.svg';
import { useText } from '../../lib/i18n';

const POPULAR = [
  { key: 'convert', to: '/tools?category=convert', icon: convert, tone: '#2f6bff' },
  { key: 'edit', to: '/tools/edit', icon: edit, tone: '#8b3dff' },
  { key: 'merge', to: '/tools/merge', icon: merge, tone: '#16a34a' },
  { key: 'split', to: '/tools/split', icon: split, tone: '#f58207' },
  { key: 'compress', to: '/tools/compress', icon: compress, tone: '#0ea5b7' },
  { key: 'ocr', to: '/tools/ocr', icon: ocr, tone: '#f0388b' },
] as const;

export function PopularTools() {
  const t = useText();
  return (
    <section
      id="populer"
      aria-labelledby="judul-populer"
      className="glass relative z-1 scroll-mt-20 rounded-3xl p-4 sm:p-6"
    >
      <div className="mb-4 flex items-center gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-full bg-brand text-on-brand">
          <Star size={17} aria-hidden className="fill-current" />
        </span>
        <div className="mr-auto">
          <h2 id="judul-populer" className="text-lg leading-tight font-bold">
            {t.home.popularTitle}
          </h2>
          <p className="text-sm text-muted">{t.home.popularIntro}</p>
        </div>
        <Link
          to="/tools"
          className="inline-flex min-h-11 shrink-0 items-center gap-1.5 text-sm font-bold text-brand hover:underline"
        >
          {t.home.viewAll} <ArrowRight size={16} aria-hidden />
        </Link>
      </div>
      <ul className="grid grid-cols-2 gap-2.5 sm:gap-4 md:grid-cols-3 xl:grid-cols-6">
        {POPULAR.map(({ key, to, icon, tone }) => (
          <li
            key={key}
            className="tone-card relative rounded-2xl p-3.5 sm:p-4"
            style={{ '--tone': tone } as CSSProperties}
          >
            <img src={icon} alt="" className="size-10 sm:size-11" />
            <h3 className="mt-2 font-bold">
              <Link to={to} className="after:absolute after:inset-0 after:rounded-2xl">
                {t.home.popular[key].name}
              </Link>
            </h3>
            <p className="mt-0.5 text-[0.8rem] leading-snug text-muted sm:pr-8">
              {t.home.popular[key].body}
            </p>
            <span
              aria-hidden
              className="absolute top-4 right-3 grid size-8 place-items-center rounded-full text-white sm:top-auto sm:bottom-4"
              style={{ background: tone }}
            >
              <ArrowRight size={16} />
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
