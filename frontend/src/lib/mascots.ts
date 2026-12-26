import chibi from '../assets/chibi.webp';
import hero from '../assets/hero.webp';

/** Gambar tema gelap tidak ikut di repo; tanpa file itu kedua tema memakai gambar yang sama. */
const [heroDark = hero] = Object.values(
  import.meta.glob<string>('../assets/hero-dark.webp', { eager: true, import: 'default' }),
);
const [chibiDark = chibi] = Object.values(
  import.meta.glob<string>('../assets/chibi-dark.webp', { eager: true, import: 'default' }),
);

export const HERO = { light: hero, dark: heroDark };
export const CHIBI = { light: chibi, dark: chibiDark };

/** Lavi, penjawab pertanyaan. Tanpa gambarnya, chibi yang tampil. */
const lavi = import.meta.glob<string>('../assets/helper*.webp', {
  eager: true,
  import: 'default',
});
const pick = (name: string, fallback: string) => lavi[`../assets/${name}.webp`] ?? fallback;
export const LAVI = {
  full: { light: pick('helper', chibi), dark: pick('helper-dark', chibi) },
  face: { light: pick('helper-face', chibi), dark: pick('helper-face-dark', chibi) },
};
