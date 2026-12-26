import { Gauge, Globe, HeartHandshake, ShieldCheck } from 'lucide-react';
import type { ReactNode } from 'react';
import { useText } from '../lib/i18n';

/** Foto pribadi tidak ikut di repo; tanpa file itu halaman tampil tanpa foto. */
const [portrait] = Object.values(
  import.meta.glob<string>('../assets/hwasalty.webp', { eager: true, import: 'default' }),
);

const VALUE_STYLES = [
  { icon: HeartHandshake, tint: 'bg-ocr/12 text-ocr' },
  { icon: ShieldCheck, tint: 'bg-organize/12 text-organize' },
  { icon: Gauge, tint: 'bg-convert/12 text-convert' },
];

/** Logo merek tidak tersedia di Lucide, jadi bentuknya ditulis di sini (viewBox 24). */
const PROFILES = [
  {
    name: 'GitHub',
    handle: 'Vegh404',
    url: 'https://github.com/Vegh404',
    path: 'M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12',
  },
  {
    name: 'Instagram',
    handle: 'hwasalty_',
    url: 'https://www.instagram.com/hwasalty_',
    path: 'M7 0h10a7 7 0 0 1 7 7v10a7 7 0 0 1-7 7H7a7 7 0 0 1-7-7V7a7 7 0 0 1 7-7Zm0 2.2A4.8 4.8 0 0 0 2.2 7v10A4.8 4.8 0 0 0 7 21.8h10a4.8 4.8 0 0 0 4.8-4.8V7A4.8 4.8 0 0 0 17 2.2ZM12 5.8a6.2 6.2 0 1 1 0 12.4 6.2 6.2 0 0 1 0-12.4Zm0 2.2a4 4 0 1 0 0 8 4 4 0 0 0 0-8Zm6.4-3.8a1.4 1.4 0 1 1 0 2.8 1.4 1.4 0 0 1 0-2.8Z',
  },
];

function ProfileLink(props: { icon: ReactNode; name: string; handle: string; url: string }) {
  const t = useText();
  return (
    <li>
      <a
        href={props.url}
        target="_blank"
        rel="noreferrer"
        className="inline-flex min-h-12 items-center gap-3 rounded-full border border-line bg-surface px-5 font-semibold transition-colors hover:border-brand hover:text-brand"
      >
        {props.icon}
        {props.name} <span className="font-normal text-muted">{props.handle}</span>
        <span className="sr-only">{t.about.newTab}</span>
      </a>
    </li>
  );
}

export function AboutPage() {
  const t = useText();
  return (
    <article className="glass mx-auto mt-10 max-w-4xl rounded-3xl p-6 sm:p-10 xl:max-2xl:max-w-3xl [.beside-admirer>&]:xl:mr-0">
      <div className={portrait && 'items-center gap-8 md:grid md:grid-cols-[1fr_20rem]'}>
        <div>
          <h1 className="title-gradient w-fit pb-1 text-4xl leading-tight font-extrabold tracking-tight text-balance sm:text-5xl">
            {t.about.title}
          </h1>
          <p className="mt-4 text-xl font-bold">
            {t.about.hello} <span className="text-brand">Hwasalty</span>.
          </p>
          <div className="mt-4 space-y-4 text-lg leading-relaxed">
            {t.about.story.map((paragraph) => (
              <p key={paragraph}>{paragraph}</p>
            ))}
          </div>
        </div>
        {portrait && (
          <img
            src={portrait}
            alt={t.about.portrait}
            width={720}
            height={658}
            className="mx-auto mt-6 h-auto w-72 md:mt-0 md:w-full"
          />
        )}
      </div>

      <h2 className="mt-10 text-2xl font-extrabold tracking-tight">{t.about.valuesTitle}</h2>
      <ul className="mt-4 grid gap-4 md:grid-cols-3">
        {t.about.values.map(({ title, body }, index) => {
          const style = VALUE_STYLES[index];
          return (
            <li key={title} className="rounded-2xl border border-line bg-surface p-5">
              {style && (
                <span className={`grid size-11 place-items-center rounded-xl ${style.tint}`}>
                  <style.icon size={22} aria-hidden />
                </span>
              )}
              <h3 className="mt-3 font-bold">{title}</h3>
              <p className="mt-1 leading-relaxed text-muted">{body}</p>
            </li>
          );
        })}
      </ul>

      <div className="mt-8 space-y-4 text-lg leading-relaxed">
        {t.about.closing.map((paragraph) => (
          <p key={paragraph}>{paragraph}</p>
        ))}
        <p className="font-bold">{t.about.motto}</p>
      </div>
      <p className="mt-4 -rotate-2 font-hand text-4xl text-brand">— Hwasalty</p>

      <div className="mt-10 rounded-2xl border border-line bg-surface p-5">
        <h2 className="font-bold">{t.about.artTitle}</h2>
        <p className="mt-1 leading-relaxed text-muted">{t.about.art}</p>
      </div>

      <h2 className="mt-10 text-lg font-bold">{t.about.findMe}</h2>
      <ul className="mt-3 flex flex-wrap gap-3">
        <ProfileLink
          icon={<Globe size={20} aria-hidden />}
          name={t.about.portfolio}
          handle="hwasalty.com"
          url="https://hwasalty.com"
        />
        {PROFILES.map(({ path, ...profile }) => (
          <ProfileLink
            key={profile.name}
            {...profile}
            icon={
              <svg viewBox="0 0 24 24" className="size-5 fill-current" aria-hidden>
                <path d={path} fillRule="evenodd" />
              </svg>
            }
          />
        ))}
      </ul>
    </article>
  );
}
