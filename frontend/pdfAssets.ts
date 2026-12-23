import { createReadStream, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Plugin } from 'vite';

const FOLDERS = ['cmaps', 'iccs', 'standard_fonts', 'wasm'];
const SOURCE = join(import.meta.dirname, 'node_modules/pdfjs-dist');

/** Menyajikan font, peta karakter, dan dekoder PDF.js dari server sendiri, bukan CDN. */
export function pdfAssets(): Plugin {
  const files = new Set(
    FOLDERS.flatMap((folder) =>
      readdirSync(join(SOURCE, folder)).map((name) => `${folder}/${name}`),
    ),
  );
  return {
    name: 'pdf-assets',
    configureServer(server) {
      server.middlewares.use('/pdfjs', (request, response, next) => {
        const name = (request.url ?? '').replace(/^\//, '').split('?')[0] ?? '';
        if (!files.has(name)) return next();
        response.setHeader(
          'content-type',
          name.endsWith('.wasm') ? 'application/wasm' : 'application/octet-stream',
        );
        if (name.endsWith('.js')) response.setHeader('content-type', 'text/javascript');
        createReadStream(join(SOURCE, name)).pipe(response);
      });
    },
    generateBundle() {
      for (const name of files) {
        this.emitFile({
          type: 'asset',
          fileName: `pdfjs/${name}`,
          source: readFileSync(join(SOURCE, name)),
        });
      }
    },
  };
}
