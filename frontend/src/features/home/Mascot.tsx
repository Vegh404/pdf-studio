import { useState } from 'react';
import { useText } from '../../lib/i18n';
import { useTheme } from '../../lib/theme';
import { MASCOTS } from './mascots';

/**
 * Hanya gambar tema yang dipakai yang diunduh. Saat tema berganti, gambar lama tetap tampil sampai
 * gambar baru siap, lalu gambar baru muncul perlahan di atasnya.
 */
export function Mascot() {
  const t = useText();
  const { dark } = useTheme();
  const [loaded, setLoaded] = useState<string[]>([]);
  const wanted = dark ? MASCOTS.dark : MASCOTS.light;
  const visible = loaded.includes(wanted) ? wanted : (loaded.at(-1) ?? wanted);

  return (
    <div className="relative isolate">
      {[...new Set([MASCOTS.light, MASCOTS.dark])]
        .filter((src) => src === wanted || loaded.includes(src))
        .map((src) => (
          <img
            key={src}
            src={src}
            alt={src === visible ? t.home.mascot : ''}
            width={1600}
            height={901}
            fetchPriority="high"
            onLoad={() => setLoaded((list) => (list.includes(src) ? list : [...list, src]))}
            className={`h-auto w-full transition-opacity ${src === wanted ? '' : 'absolute inset-0'} ${
              src === visible ? 'z-1 duration-300' : 'opacity-0 delay-300 duration-0'
            }`}
          />
        ))}
    </div>
  );
}
