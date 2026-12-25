import light from '../../assets/hero.webp';

/** Maskot tema gelap tidak ikut di repo; tanpa file itu kedua tema memakai gambar yang sama. */
const [dark = light] = Object.values(
  import.meta.glob<string>('../../assets/hero-dark.webp', { eager: true, import: 'default' }),
);

export const MASCOTS = { light, dark };
