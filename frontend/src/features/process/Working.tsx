import { LoaderCircle } from 'lucide-react';
import { useText } from '../../lib/i18n';

/** Animasi Lavi bekerja tidak ikut di repo; tanpa file itu lingkaran berputar yang tampil. */
const images = import.meta.glob<string>('../../assets/working*.webp', {
  eager: true,
  import: 'default',
});
const moving = images['../../assets/working.webp'];
const still = images['../../assets/working-still.webp'];

interface Props {
  queued: boolean;
  progress: number | null;
}

export function Working({ queued, progress }: Props) {
  const t = useText();
  return (
    <div className="mt-5 flex flex-col items-center gap-x-5 gap-y-3 rounded-2xl bg-brand/10 p-4 sm:flex-row">
      {moving ? (
        <picture className="shrink-0">
          <source media="(prefers-reduced-motion: reduce)" srcSet={still} />
          <img src={moving} alt="" width={336} height={320} className="h-auto w-42" />
        </picture>
      ) : (
        <LoaderCircle
          size={32}
          aria-hidden
          className="shrink-0 animate-spin text-brand motion-reduce:animate-none"
        />
      )}
      <div className="w-full min-w-0 text-center sm:text-left">
        <p role="status" className="text-lg font-bold">
          {queued
            ? t.process.queued
            : progress === null
              ? t.process.working
              : t.process.progress(progress)}
        </p>
        <p className="mt-1 text-muted">{queued ? t.process.wait : t.process.stay}</p>
        {progress !== null && (
          <progress
            aria-label={t.process.settings}
            max={100}
            value={progress}
            className="mt-3 h-2 w-full accent-brand"
          />
        )}
      </div>
    </div>
  );
}
