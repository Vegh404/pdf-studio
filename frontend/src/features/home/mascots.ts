import chibi from '../../assets/chibi.webp';
import hero from '../../assets/hero.webp';

/** Gambar tema gelap tidak ikut di repo; tanpa file itu kedua tema memakai gambar yang sama. */
const [heroDark = hero] = Object.values(
  import.meta.glob<string>('../../assets/hero-dark.webp', { eager: true, import: 'default' }),
);
const [chibiDark = chibi] = Object.values(
  import.meta.glob<string>('../../assets/chibi-dark.webp', { eager: true, import: 'default' }),
);

export const HERO = { light: hero, dark: heroDark };
export const CHIBI = { light: chibi, dark: chibiDark };
