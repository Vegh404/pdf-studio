import { useState } from 'react';
import { useTheme } from '../lib/theme';

interface Props {
  /** Gambar untuk tema terang dan gelap; ukurannya harus sama. */
  images: { light: string; dark: string };
  alt: string;
  width: number;
  height: number;
  /** Letak dan lebar; wajib memuat `relative` atau `absolute`. */
  className: string;
  priority?: boolean;
}

/**
 * Hanya gambar tema yang dipakai yang diunduh. Saat tema berganti, gambar lama tetap tampil sampai
 * gambar baru siap, lalu gambar baru muncul perlahan di atasnya.
 */
export function ThemedImage({ images, alt, width, height, className, priority = false }: Props) {
  const { dark } = useTheme();
  const [loaded, setLoaded] = useState<string[]>([]);
  const wanted = dark ? images.dark : images.light;
  const visible = loaded.includes(wanted) ? wanted : (loaded.at(-1) ?? wanted);

  return (
    <div className={`isolate ${className}`}>
      {[...new Set([images.light, images.dark])]
        .filter((src) => src === wanted || loaded.includes(src))
        .map((src) => (
          <img
            key={src}
            src={src}
            alt={src === visible ? alt : ''}
            width={width}
            height={height}
            loading={priority ? 'eager' : 'lazy'}
            fetchPriority={priority ? 'high' : 'auto'}
            onLoad={() => setLoaded((list) => (list.includes(src) ? list : [...list, src]))}
            className={`h-auto w-full transition-opacity ${src === wanted ? '' : 'absolute inset-0'} ${
              src === visible ? 'z-1 duration-300' : 'opacity-0 delay-300 duration-0'
            }`}
          />
        ))}
    </div>
  );
}
