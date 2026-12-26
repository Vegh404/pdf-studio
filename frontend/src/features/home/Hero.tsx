import { motion } from 'framer-motion';
import { ArrowRight, Heart, LayoutGrid, Rocket } from 'lucide-react';
import { Link } from 'react-router';
import bolt from '../../assets/icons/bolt.svg';
import doc from '../../assets/icons/file-doc.svg';
import pdf from '../../assets/icons/file-pdf.svg';
import ppt from '../../assets/icons/file-ppt.svg';
import xls from '../../assets/icons/file-xls.svg';
import { ThemedImage } from '../../components/ThemedImage';
import { HERO } from '../../lib/mascots';
import { useText } from '../../lib/i18n';

const FLOATING = [
  { icon: pdf, place: 'left-0 top-[14%] -rotate-7', size: 'size-10 sm:size-16', delay: '0s' },
  { icon: doc, place: 'left-[19%] top-[3%] rotate-10', size: 'size-7 sm:size-12', delay: '-1s' },
  { icon: xls, place: 'left-[12%] top-[38%] -rotate-9', size: 'size-7 sm:size-12', delay: '-2s' },
  { icon: ppt, place: 'left-[18%] top-[64%] rotate-8', size: 'size-7 sm:size-12', delay: '-3s' },
];

export function Hero() {
  const t = useText();
  return (
    <section className="grid items-end lg:grid-cols-[5fr_7fr] lg:pl-8">
      <div className="relative z-1 pt-8 pb-6 lg:pb-12">
        <p className="glass inline-flex items-center gap-2 rounded-full px-4 py-1.5 text-sm font-semibold shadow-none">
          <img src={bolt} alt="" className="size-5" />
          {t.home.pill}
        </p>
        <h1 className="title-gradient mt-2 w-fit pr-1 text-[clamp(3.2rem,6.2vw,5.8rem)] leading-[1.1] font-extrabold tracking-[-0.045em]">
          PDF Studio
        </h1>
        <p className="text-[clamp(1.5rem,2.7vw,2.6rem)] leading-tight font-extrabold tracking-[-0.03em] text-balance">
          {t.home.tagline}
        </p>
        <p className="mt-3 max-w-lg text-lg leading-relaxed font-medium">
          {t.home.intro}{' '}
          <Heart size={18} aria-hidden className="inline fill-ocr align-[-3px] text-ocr" />
        </p>
        <div className="mt-6 flex flex-wrap gap-3">
          <a href="#populer" className="button-main">
            <Rocket size={18} aria-hidden /> {t.home.start} <ArrowRight size={18} aria-hidden />
          </a>
          <Link
            to="/tools"
            className="inline-flex min-h-12 items-center gap-2.5 rounded-full border-[1.5px] border-brand bg-glass px-6 font-bold transition-transform hover:-translate-y-0.5"
          >
            <LayoutGrid size={18} aria-hidden /> {t.home.explore}
          </Link>
        </div>
      </div>
      <motion.div
        initial={{ opacity: 0, y: 24 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6, ease: 'easeOut' }}
        className="relative pl-[9%]"
      >
        {FLOATING.map(({ icon, place, size, delay }) => (
          <span
            key={icon}
            aria-hidden
            className={`bob absolute z-1 rounded-2xl bg-white/60 p-2 shadow-card sm:p-3 ${place}`}
            style={{ animationDelay: delay }}
          >
            <img src={icon} alt="" className={size} />
          </span>
        ))}
        <ThemedImage
          images={HERO}
          alt={t.home.mascot}
          width={1600}
          height={901}
          priority
          className="relative"
        />
        <p className="absolute top-[4%] right-0 -rotate-9 text-center font-hand text-[clamp(1.15rem,2vw,1.9rem)] leading-none text-brand sm:top-[14%]">
          {t.home.note.map((line) => (
            <span key={line} className="block">
              {line}
            </span>
          ))}
        </p>
      </motion.div>
    </section>
  );
}
