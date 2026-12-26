import { useState } from 'react';
import { useTheme } from '../lib/theme';
import { ADMIRER, SCENE } from '../lib/mascots';

/** Pengganti di ukuran layar yang tidak menampilkan gambarnya, supaya tidak ikut diunduh. */
const NOTHING = 'data:image/gif;base64,R0lGODlhAQABAAAAACH5BAEKAAEALAAAAAABAAEAAAICTAEAOw==';

const WIDE = '(min-width: 80rem)';
const NARROW = '(width < 80rem)';

/** Muncul perlahan setelah gambarnya siap. */
function ScreenImage(props: { media: string; src: string; className: string }) {
  const [ready, setReady] = useState(false);
  return (
    <picture>
      <source media={props.media} srcSet={props.src} />
      <img
        src={NOTHING}
        alt=""
        onLoad={() => setReady(true)}
        className={`transition-opacity duration-500 ${ready ? '' : 'opacity-0'} ${props.className}`}
      />
    </picture>
  );
}

/** Lavi di mejanya sebagai latar halaman tool, hanya di layar yang cukup lebar. */
export function Scene() {
  const { dark } = useTheme();
  const image = dark ? SCENE.dark : SCENE.light;
  if (!image) return null;
  return (
    <div aria-hidden className="fixed inset-0 -z-1 max-xl:hidden">
      <ScreenImage
        media={WIDE}
        src={image}
        className="size-full object-cover object-right-bottom"
      />
      <div className="scene-veil fade-in absolute inset-0" />
    </div>
  );
}

/** Lavi memandangi cerita di halaman Tentang. Kartunya diberi ruang lewat kelas `beside-admirer`. */
export function Admirer() {
  if (!ADMIRER) return null;
  return (
    <div aria-hidden className="admirer max-xl:hidden">
      <ScreenImage media={WIDE} src={ADMIRER} className="h-auto w-full" />
    </div>
  );
}

/** Potongan latar untuk HP dan tablet, yang latarnya tertutup kartu tool. */
export function SceneBanner() {
  if (!SCENE.small) return null;
  return (
    <div
      aria-hidden
      className="mb-6 overflow-hidden rounded-3xl border border-line shadow-card sm:order-last sm:mb-0 sm:w-80 sm:shrink-0 lg:w-96 xl:hidden dark:brightness-75"
    >
      <ScreenImage media={NARROW} src={SCENE.small} className="aspect-[8/5] w-full object-cover" />
    </div>
  );
}
