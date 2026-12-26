import { existsSync } from 'node:fs';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import type { Plugin } from 'vite';
import { pageAddress, PAGES, type PageLanguage } from './src/lib/pages.ts';

/** Diganti Nginx dengan alamat server yang sebenarnya, jadi satu build cocok untuk semua domain. */
const ORIGIN = 'https://site.invalid';
const LANGUAGES: PageLanguage[] = ['id', 'en'];

const escape = (text: string) =>
  text.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');

function swap(html: string, pattern: RegExp, value: string) {
  if (!pattern.test(html)) throw new Error(`index.html: ${pattern} tidak ditemukan`);
  return html.replace(pattern, () => value);
}

const alternates = (path: string) =>
  [
    ['id', pageAddress(path, 'id')],
    ['en', pageAddress(path, 'en')],
    ['x-default', path],
  ] as const;

function render(index: string, path: string, language: PageLanguage, image: string) {
  const text = PAGES[path]?.[language];
  if (!text) throw new Error(path);
  const title = escape(text.title);
  const description = escape(text.description);
  const head = [
    `<link rel="canonical" href="${ORIGIN}${pageAddress(path, language)}" />`,
    ...alternates(path).map(
      ([name, address]) => `<link rel="alternate" hreflang="${name}" href="${ORIGIN}${address}" />`,
    ),
    `<meta property="og:type" content="website" />`,
    `<meta property="og:site_name" content="PDF Studio" />`,
    `<meta property="og:locale" content="${language === 'id' ? 'id_ID' : 'en_US'}" />`,
    `<meta property="og:title" content="${title}" />`,
    `<meta property="og:description" content="${description}" />`,
    `<meta property="og:url" content="${ORIGIN}${pageAddress(path, language)}" />`,
    `<meta property="og:image" content="${ORIGIN}/${image}" />`,
    `<meta property="og:image:width" content="1200" />`,
    `<meta property="og:image:height" content="630" />`,
    `<meta name="twitter:card" content="summary_large_image" />`,
  ];
  let html = swap(index, /<html lang="en">/, `<html lang="${language}">`);
  html = swap(
    html,
    /<meta\s+name="description"\s+content="[^"]*"\s*\/>/,
    `<meta name="description" content="${description}" />`,
  );
  html = swap(html, /<title>[^<]*<\/title>/, `<title>${title}</title>`);
  return swap(html, /<\/head>/, `  ${head.join('\n    ')}\n  </head>`);
}

function sitemap() {
  const urls = Object.keys(PAGES).flatMap((path) =>
    LANGUAGES.map((language) =>
      [
        '  <url>',
        `    <loc>${ORIGIN}${pageAddress(path, language)}</loc>`,
        ...alternates(path).map(
          ([name, address]) =>
            `    <xhtml:link rel="alternate" hreflang="${name}" href="${ORIGIN}${address}"/>`,
        ),
        '  </url>',
      ].join('\n'),
    ),
  );
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${urls.join('\n')}
</urlset>
`;
}

/** Menulis HTML per halaman dan bahasa, sitemap, dan robots.txt untuk mesin pencari. */
export function pages(): Plugin {
  let output = '';
  let images = '';
  return {
    name: 'pages',
    apply: 'build',
    configResolved(config) {
      output = join(config.root, config.build.outDir);
      images = config.publicDir;
    },
    async closeBundle() {
      const index = await readFile(join(output, 'index.html'), 'utf8');
      const image = existsSync(join(images, 'share-mascot.jpg')) ? 'share-mascot.jpg' : 'share.jpg';
      for (const path of Object.keys(PAGES)) {
        for (const language of LANGUAGES) {
          const file = join(output, 'pages', language, `${path === '/' ? 'home' : path}.html`);
          await mkdir(dirname(file), { recursive: true });
          await writeFile(file, render(index, path, language, image));
        }
      }
      await writeFile(join(output, 'sitemap.xml'), sitemap());
      await writeFile(
        join(output, 'robots.txt'),
        `User-agent: *\nAllow: /\n\nSitemap: ${ORIGIN}/sitemap.xml\n`,
      );
    },
  };
}
