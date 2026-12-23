import { motion } from 'framer-motion';
import { ArrowRight } from 'lucide-react';
import { Link } from 'react-router';
import { useText } from '../lib/i18n';

const GROUPS = [
  { key: 'organize', color: 'text-organize' },
  { key: 'convert', color: 'text-convert' },
  { key: 'optimize', color: 'text-optimize' },
  { key: 'edit', color: 'text-edit' },
] as const;

const SHEETS = [
  { rotate: -11, x: -58, color: 'bg-convert' },
  { rotate: 9, x: 62, color: 'bg-edit' },
  { rotate: -2, x: 0, color: 'bg-organize' },
];

/** Ilustrasi lembar dokumen. Murni dekoratif. */
function PaperStack() {
  return (
    <div aria-hidden className="relative mx-auto h-72 w-full max-w-sm sm:h-80">
      {SHEETS.map(({ rotate, x, color }, index) => (
        <motion.div
          key={color}
          initial={{ y: 32, rotate: 0, x: 0 }}
          animate={{ y: 0, rotate, x }}
          transition={{ type: 'spring', stiffness: 90, damping: 16, delay: index * 0.08 }}
          className="absolute inset-x-0 top-4 mx-auto h-60 w-44 rounded-2xl border border-line bg-surface p-5 shadow-card sm:h-68 sm:w-50"
        >
          <div className={`h-16 rounded-lg ${color}`} />
          <div className="mt-5 h-2.5 w-4/5 rounded-full bg-ink/25" />
          <div className="mt-3 h-2 rounded-full bg-line" />
          <div className="mt-2.5 h-2 rounded-full bg-line" />
          <div className="mt-2.5 h-2 w-3/5 rounded-full bg-line" />
        </motion.div>
      ))}
    </div>
  );
}

export function HomePage() {
  const t = useText();
  return (
    <>
      <section className="grid items-center gap-10 py-14 md:grid-cols-[1.2fr_1fr] md:py-24">
        <div>
          <h1 className="text-4xl leading-[1.1] font-extrabold tracking-tight text-balance sm:text-5xl lg:text-6xl">
            {t.home.title}
          </h1>
          <p className="mt-6 max-w-xl text-lg leading-relaxed text-muted">{t.home.intro}</p>
          <Link
            to="/tools"
            className="mt-8 inline-flex min-h-12 items-center gap-2 rounded-xl bg-brand px-6 font-bold text-on-brand transition-transform hover:-translate-y-0.5"
          >
            {t.home.cta} <ArrowRight size={18} aria-hidden />
          </Link>
        </div>
        <PaperStack />
      </section>

      <section aria-labelledby="kategori" className="border-t border-line pt-14">
        <h2 id="kategori" className="text-2xl font-extrabold tracking-tight sm:text-3xl">
          {t.home.groupsTitle}
        </h2>
        <ul className="mt-8 grid gap-x-10 gap-y-8 sm:grid-cols-2 lg:grid-cols-4">
          {GROUPS.map(({ key, color }) => (
            <li key={key}>
              <h3 className={`text-lg font-bold ${color}`}>{t.home.groups[key].title}</h3>
              <p className="mt-2 leading-relaxed text-muted">{t.home.groups[key].body}</p>
            </li>
          ))}
        </ul>
      </section>

      <section className="mt-16 rounded-3xl bg-brand p-8 text-on-brand sm:p-12">
        <h2 className="text-2xl font-extrabold tracking-tight sm:text-3xl">
          {t.home.retentionTitle}
        </h2>
        <p className="mt-4 max-w-2xl leading-relaxed">{t.home.retentionBody}</p>
        <Link to="/privacy" className="mt-6 inline-block font-bold underline underline-offset-4">
          {t.home.retentionLink}
        </Link>
      </section>
    </>
  );
}
