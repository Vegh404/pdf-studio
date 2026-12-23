import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Plugin } from 'vite';

/** File tetap di `public/` yang dibutuhkan kerangka aplikasi saat offline. */
const STATIC = ['/', '/theme.js', '/icon.svg', '/manifest.webmanifest'];
/** Dashboard admin, PDF.js, dan font aksara lain diunduh hanya saat dipakai. */
const ON_DEMAND = /AdminPage|EditorDialog|pdf|cyrillic|vietnamese|latin-ext|\.map$|\.woff$/i;

/** Menulis `sw.js` dengan daftar aset hasil build. Tidak aktif di server pengembangan. */
export function pwa(): Plugin {
  return {
    name: 'pwa',
    enforce: 'post',
    generateBundle(_, bundle) {
      const source = readFileSync(join(import.meta.dirname, 'sw.js'), 'utf8');
      const assets = Object.keys(bundle)
        .filter((name) => name.startsWith('assets/') && !ON_DEMAND.test(name))
        .map((name) => `/${name}`)
        .sort();
      const hash = createHash('sha256').update(source);
      for (const name of Object.keys(bundle).sort()) hash.update(name);
      for (const name of STATIC.slice(1)) {
        hash.update(readFileSync(join(import.meta.dirname, 'public', name)));
      }
      this.emitFile({
        type: 'asset',
        fileName: 'sw.js',
        source: source
          .replace('__VERSION__', hash.digest('hex').slice(0, 12))
          .replace("'__SHELL__'", JSON.stringify([...STATIC, ...assets])),
      });
    },
  };
}
