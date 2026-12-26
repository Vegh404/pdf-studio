import chibi from '../assets/chibi.webp';
import hero from '../assets/hero.webp';

export const HERO = hero;
export const CHIBI = chibi;

/** Latar halaman tool. Tanpa gambarnya, pemandangan biasa yang tampil. */
const scenes = import.meta.glob<string>('../assets/scene*.webp', {
  eager: true,
  import: 'default',
});
const scene = scenes['../assets/scene.webp'];
export const SCENE = {
  light: scene,
  dark: scenes['../assets/scene-dark.webp'] ?? scene,
  small: scenes['../assets/scene-small.webp'],
};

/** Lavi berdiri di halaman Tentang. Tanpa gambarnya, halaman itu tampil seperti biasa. */
export const [ADMIRER] = Object.values(
  import.meta.glob<string>('../assets/admirer.webp', { eager: true, import: 'default' }),
);

/** Lavi, penjawab pertanyaan. Tanpa gambarnya, chibi yang tampil. */
const lavi = import.meta.glob<string>(['../assets/helper*.webp', '!../assets/*-dark.webp'], {
  eager: true,
  import: 'default',
});
const pick = (name: string, fallback: string) => lavi[`../assets/${name}.webp`] ?? fallback;
export const LAVI = {
  full: pick('helper', chibi),
  face: pick('helper-face', chibi),
  /** Foto profil di dalam obrolan. */
  avatar: pick('helper-avatar', chibi),
};
