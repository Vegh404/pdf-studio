import { Clock } from 'lucide-react';
import { Link } from 'react-router';
import { ThemedImage } from '../../components/ThemedImage';
import { useText } from '../../lib/i18n';
import { useRetention } from '../tools/useTools';
import { CHIBI } from '../../lib/mascots';

export function AutoDelete() {
  const t = useText();
  const minutes = useRetention();
  return (
    <section
      aria-labelledby="hapus-otomatis"
      className="glass relative min-h-72 overflow-hidden rounded-3xl bg-linear-140 from-(--card-1)/20 to-(--card-2)/20 p-5 sm:p-6"
    >
      <h2 id="hapus-otomatis" className="flex gap-3 text-lg leading-snug font-bold">
        <Clock size={30} aria-hidden className="mt-1 shrink-0 text-brand" />
        <span>
          {t.home.deleteTitle}
          <span className="block text-2xl font-extrabold text-brand">
            {t.home.deleteTime(minutes)}
          </span>
        </span>
      </h2>
      <p className="relative z-1 mt-3 w-[52%] text-[0.95rem] leading-relaxed">
        {t.home.deleteBody(minutes)}
      </p>
      <Link
        to="/privacy"
        className="relative z-1 mt-2 inline-block w-[45%] py-1 text-sm font-bold text-brand hover:underline"
      >
        {t.layout.privacyLong}
      </Link>
      <ThemedImage
        images={CHIBI}
        alt={t.home.chibi}
        width={800}
        height={710}
        className="absolute right-0 bottom-0 w-1/2 max-w-64"
      />
    </section>
  );
}
