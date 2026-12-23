import type { ErrorParams } from '../api';
import type { Dictionary } from './id';

const limitMb = ({ limit = 0 }: ErrorParams) => Math.floor(limit / (1024 * 1024));

const count = (amount: number | undefined, one: string, many = `${one}s`) =>
  `${amount} ${amount === 1 ? one : many}`;

const SCAN_NOTE =
  'Scanned pages have no text. Fully scanned documents are rejected and need OCR first.';

export const en: Dictionary = {
  locale: 'en-US',
  common: {
    loadingTool: 'Loading tool…',
    pages: (pages) => count(pages, 'page'),
    preview: (name) => `Preview ${name}`,
    download: (name) => `Download ${name}`,
    remove: (name) => `Remove ${name}`,
  },
  layout: {
    skip: 'Skip to content',
    nav: 'Main',
    tools: 'Tools',
    privacy: 'Privacy',
    privacyLong: 'Privacy and file retention',
    useLight: 'Use light theme',
    useDark: 'Use dark theme',
    language: 'Language',
  },
  home: {
    title: 'Everything PDF, done in one studio.',
    intro:
      'Merge, split, convert, and compress documents right in your browser, with no account needed. The editor and OCR are on the way.',
    cta: 'Browse the tools',
    groupsTitle: 'What you can do',
    groups: {
      organize: {
        title: 'Organize pages',
        body: 'Combine several PDFs, split them by range, or pull out specific pages.',
      },
      convert: {
        title: 'Convert',
        body: 'Word, Excel, PowerPoint, and images to PDF, and back again.',
      },
      optimize: {
        title: 'Optimize',
        body: 'Shrink a file and compare the sizes before you download it.',
      },
      edit: {
        title: 'Edit and OCR',
        body: 'Coming soon: add text, highlights, and signatures, or recognize text in scans.',
      },
    },
    retentionTitle: 'Your documents stay for only 30 minutes',
    retentionBody:
      'Every file and result expires 30 minutes after the first upload. Opening or downloading a file does not add time.',
    retentionLink: 'Read the privacy rules',
  },
  notFound: {
    title: 'Page not found',
    body: 'The address may be mistyped or may have changed.',
    back: 'Back to home',
  },
  privacy: {
    intro:
      'All files and results are deleted automatically after 30 minutes. Here is how it works.',
    rules: [
      {
        title: 'Counted from the first upload',
        body: 'Originals, results, previews, and ZIP files share the same time limit. Opening or downloading a file does not extend it.',
      },
      {
        title: 'Access closes on time',
        body: 'Once the 30 minutes are up, files can no longer be opened. A separate process then deletes them from storage, usually within a few minutes, and tries again if that fails.',
      },
      {
        title: 'Only anonymous records remain',
        body: 'File names and access keys are deleted too. We keep the tool type, counts, sizes, and processing times for 30 days for statistics.',
      },
      {
        title: 'Only the key holder can open files',
        body: 'Every job has a random key. Admins see operational data, not the contents of documents.',
      },
    ],
  },
  tools: {
    title: 'Tools',
    intro: 'Pick a tool, upload a file, and download the result. No account needed.',
    search: 'Search tools',
    searchHint: 'Search, for example Word',
    loadingList: 'Loading the tool list',
    noMatch: (term) => `No tools match “${term}”.`,
    all: 'All tools',
    uploadOnlyTitle: 'Upload only for now.',
    uploadOnlyBody: 'You can upload files and download them again, but not process them yet.',
    status: { upload_only: 'Try uploading, processing comes soon', coming_soon: 'Coming soon' },
    categories: {
      organize: 'Organize pages',
      convert: 'Convert',
      optimize: 'Optimize',
      edit: 'Edit',
      ocr: 'OCR',
    },
    loadFailed: 'The tool list could not be loaded',
    loading: 'Loading…',
    retry: 'Try again',
  },
  sortable: {
    start: (position) => `Moving item ${position}.`,
    over: (position) => `Now at position ${position}.`,
    end: (position) => `Dropped at position ${position}.`,
    cancelled: 'Move cancelled.',
    instructions:
      'Press space to pick up, arrow keys to move, space again to drop, and Escape to cancel.',
    drag: (label) => `Move ${label}`,
  },
  upload: {
    hint: (extensions, size, max) =>
      `${extensions} · up to ${size} per file${max > 1 ? ` · up to ${max} files` : ''}`,
    drop: 'Drag files here',
    release: 'Drop to upload',
    choose: 'Browse files',
    expiredTitle: 'The time limit has passed.',
    expiredBody: 'Your earlier files can no longer be opened. Upload them again to start over.',
    singleFile: 'This tool uses one file. Remove the file below to replace it.',
    yourFiles: 'Your files',
    clear: 'Cancel and clear',
    autoDelete: (minutes) =>
      `All files are deleted automatically ${count(minutes, 'minute')} after the first upload.`,
    countdown: [
      'Access to your files ends in ',
      ', then everything is deleted automatically. Opening or downloading a file does not add time.',
    ],
    waiting: 'Waiting',
    uploading: (percent) => `Uploading ${percent}%`,
    checking: 'Checking the file',
    done: 'Uploaded',
    failed: 'Upload failed',
    progress: (name) => `Progress of ${name}`,
    wrongType: (extensions) => `This tool only accepts ${extensions}.`,
    empty: 'This file is empty.',
    tooLarge: (size) => `This file is over the ${size} limit.`,
    skipped: (skipped, max) =>
      `${count(skipped, 'file was', 'files were')} not added. This tool accepts at most ${count(max, 'file')}.`,
  },
  viewer: {
    close: 'Close preview',
    pageList: 'Pages',
    openPage: (page) => `Open page ${page}`,
    page: (page) => `Page ${page}`,
    pageOf: (page, pages) => `Page ${page} of ${pages}`,
    opening: 'Opening PDF…',
    previous: 'Previous page',
    next: 'Next page',
    pageNumber: 'Page number',
    zoomOut: 'Zoom out',
    zoomIn: 'Zoom in',
    fit: 'Fit to screen',
    pageFailed: 'This page could not be displayed',
    locked: 'This PDF is password protected. Unlock it first, then upload it again.',
    broken: 'The preview could not be opened. The file may be damaged.',
    offline: 'The preview could not be loaded. Check your connection.',
  },
  ranges: {
    empty: 'Enter at least one page, for example 1-5.',
    notPage: (part) => `“${part}” is not a page number. Try something like 1, 3, 5-8.`,
    fromOne: 'Page numbers start at 1.',
    reversed: (part, from, to) => `The range ${part} is reversed. Write ${from}-${to}.`,
    outside: (pages) => `This document only has ${count(pages, 'page')}.`,
  },
  process: {
    settings: 'Processing options',
    reading: 'Reading pages…',
    queued: 'Waiting for the server…',
    working: 'Processing the document…',
  },
  merge: {
    needTwo: 'Add at least two PDFs to merge.',
    order: 'Pages are merged from the top file to the bottom one. Drag files to change the order.',
    run: 'Merge PDFs',
    runCount: (files) => `Merge ${files} PDFs`,
  },
  split: {
    legend: 'How to split',
    modes: {
      every_page: { title: 'Every page', detail: 'One file for each page.' },
      ranges: { title: 'By range', detail: 'Each range becomes one file.' },
      extract: {
        title: 'Extract specific pages',
        detail: 'The pages you pick are combined into one file.',
      },
      chunks: { title: 'By group', detail: 'Split evenly with a fixed number of pages.' },
    },
    rangesLabel: 'Page ranges',
    extractLabel: 'Pages to extract',
    sizeLabel: 'Pages per file',
    sizeInvalid: 'Enter the number of pages per file, at least 1.',
    tooMany: (files, max) =>
      `This split would create ${count(files, 'file')}. The limit is ${max}, so use larger groups.`,
    summary: (files, pages) => `${count(files, 'file')} from ${count(pages, 'page')}`,
    preview: 'Result preview',
    firstPage: (file) => `First page of file ${file}`,
    pagesShort: (label) => `p. ${label}`,
    more: (files) => `and ${count(files, 'more file')}`,
    run: 'Split PDF',
  },
  organize: {
    from: (pages) => ` from ${pages}`,
    rotateAll: 'Rotate all',
    restore: 'Reset',
    order: 'Page order',
    item: (page, position) => `page ${page} at position ${position}`,
    pageShort: (page) => `p. ${page}`,
    rotated: (page, degrees) => `Page ${page}, rotated ${degrees} degrees`,
    rotateLeft: (page) => `Rotate page ${page} left`,
    rotateRight: (page) => `Rotate page ${page} right`,
    duplicate: (page) => `Duplicate page ${page}`,
    remove: (page) => `Delete page ${page}`,
    run: 'Save changes',
  },
  compress: {
    legend: 'Compression level',
    presets: {
      light: {
        title: 'Light',
        detail: 'Quality stays the same. Good for text documents; scans rarely get smaller.',
      },
      balanced: {
        title: 'Balanced',
        detail: 'Images are reduced to 150 dpi. Still comfortable to read and print.',
      },
      high: {
        title: 'High',
        detail: 'Images are reduced to 96 dpi. The smallest file, with less image detail.',
      },
    },
    lossy:
      'This level lowers image quality, and the result cannot be turned back. Keep your original file.',
    run: 'Compress PDF',
  },
  images: {
    sizeLegend: 'Page size',
    sizes: {
      fit: {
        title: 'Match the image',
        detail: 'Pages take the shape of the image, with no border.',
      },
      a4: {
        title: 'A4 paper',
        detail: 'Portrait or landscape to suit the image, with margins for printing.',
      },
    },
    order:
      'Each image becomes one page, from the top file to the bottom one. Drag files to change the order.',
    toPdf: 'Create PDF',
    toPdfCount: (pages) => `Create a ${pages}-page PDF`,
    formatLegend: 'Image format',
    formats: {
      jpeg: { title: 'JPG', detail: 'Smaller files. Good for photos and sharing.' },
      png: { title: 'PNG', detail: 'No quality loss. Text stays sharp.' },
    },
    resolutionLegend: 'Resolution',
    resolutions: {
      '96': { title: 'Screen', detail: '96 dpi. Light and easy to send.' },
      '150': { title: 'Standard', detail: '150 dpi. Readable when zoomed in.' },
      '300': { title: 'Print', detail: '300 dpi. The largest files.' },
    },
    pagesLabel: 'Pages (leave empty for all)',
    tooMany: (max) => `At most ${count(max, 'page')} per export. Enter only the pages you need.`,
    summary: (selected, pages) =>
      `${selected} of ${count(pages, 'page')} will be exported as images.`,
    notEditable: 'The results are images, not editable Office documents.',
    run: 'Export images',
  },
  office: {
    ready: 'Ready to convert to PDF',
    notesTitle: 'Good to know',
    toPdf: 'Convert to PDF',
    toPdfNotes: {
      'docx-to-pdf': [
        'Fonts that are not available on the server are replaced with similar ones, so line and page breaks may shift.',
        'Macros are not run. Images that are only linked from the internet do not appear.',
      ],
      'xlsx-to-pdf': [
        'Each sheet is printed using the print area and paper size set in the Excel file. Wide tables may be split across pages.',
        'Macros and links to other files are not run.',
      ],
      'pptx-to-pdf': [
        'Each slide becomes one page. Animations, transitions, audio, and video are left out.',
        'Fonts that are not available on the server are replaced with similar ones.',
      ],
    },
    notIdentical: 'The result is editable, but not 100% identical',
    exactQuestion: 'Need it to look exactly the same?',
    exactLink: 'Export the pages as images',
    exactNote: '(not an editable Office document).',
    word: {
      title: 'Rebuild as Word',
      notes: [
        'Headings, paragraphs, tables, and images are rebuilt from their position in the PDF.',
        'Complex layouts, tables without borders, footnotes, formulas, and vector shapes may shift or go missing.',
        'Two-column documents are reordered into a single column.',
        SCAN_NOTE,
      ],
      run: 'Convert to Word',
    },
    powerpoint: {
      title: 'Rebuild as PowerPoint',
      notes: [
        'Each page becomes one slide with text boxes, tables, and images you can move.',
        'Complex charts and vector shapes are left out. The original animations and theme are not stored in a PDF.',
        SCAN_NOTE,
      ],
      run: 'Convert to PowerPoint',
    },
    excel: {
      numbersLegend: 'How numbers are written in the document',
      numbers: {
        auto: {
          title: 'Detect automatically',
          detail: 'Numbers that could mean two things, such as 1.200, are kept as text.',
        },
        indonesian: {
          title: 'Indonesian',
          detail: 'Dot for thousands, comma for decimals: 1.234,56.',
        },
        english: {
          title: 'English',
          detail: 'Comma for thousands, dot for decimals: 1,234.56.',
        },
      },
      title: 'Only tables are moved over',
      notes: [
        'Each page that contains a table becomes one sheet. Text outside tables is left out.',
        'A PDF only stores calculated values, so the original formulas cannot be restored.',
        'Tables without borders are guessed from aligned columns. Check the result before you use it.',
        SCAN_NOTE,
      ],
      run: 'Convert to Excel',
    },
  },
  results: {
    ready: 'Your file is ready',
    readyCount: (files) => `${count(files, 'file')} ready to download`,
    downloadAll: 'Download all (ZIP)',
    download: 'Download result',
    before: 'Original size',
    after: 'New size',
    saved: 'Smaller by',
    rebuilt: (app) =>
      `Rebuilt from a PDF. Open it in ${app} and compare it with the original before you use it.`,
  },
  errors: {
    inFile: (file, message) => `File ${file}: ${message}`,
    unknown: 'Something went wrong. Try again.',
    codes: {
      NETWORK_ERROR: () => 'The server could not be reached. Check your connection.',
      UNEXPECTED_RESPONSE: () => 'The server sent an unexpected response. Try again in a moment.',
      ABORTED: () => 'Upload cancelled.',
      NOT_FOUND: () => 'The page or data you asked for was not found.',
      METHOD_NOT_ALLOWED: () => 'This request is not supported.',
      INVALID_REQUEST: () => 'The request could not be read. Reload the page.',
      JOB_EXPIRED: () =>
        'The time limit for these files has passed. Upload them again to start over.',
      JOB_CANCELLED: () => 'This job was cancelled.',
      JOB_LOCKED: () => 'The document is being processed. Wait until it finishes.',
      FILE_TOO_LARGE: (p) => `This file is over the ${limitMb(p)} MB limit.`,
      JOB_TOO_LARGE: (p) => `The files together are over the ${limitMb(p)} MB limit.`,
      TOO_MANY_FILES: (p) => `This tool accepts at most ${count(p.limit, 'file')}.`,
      EMPTY_FILE: () => 'This file is empty.',
      UNSUPPORTED_FILE: () => 'This tool does not support this type of file.',
      FILE_MISMATCH: () => 'The contents of this file do not match its type or extension.',
      CORRUPT_FILE: () => 'The file is damaged or its structure cannot be read.',
      INVALID_OPTIONS: () => 'These options cannot be processed. Check what you entered.',
      NOT_ENOUGH_FILES: (p) => `Upload at least ${count(p.limit, 'file')} first.`,
      PASSWORD_PROTECTED: () =>
        'This file is password protected or restricted by its owner. Unlock it first, then upload it again.',
      TOO_MANY_PAGES: (p) => `The document is over the limit of ${count(p.limit, 'page')} per job.`,
      PAGE_OUT_OF_RANGE: (p) =>
        `This document only has ${count(p.limit, 'page')}. Check your page ranges.`,
      TOO_MANY_OUTPUTS: (p) =>
        `This split would create more than ${count(p.limit, 'file')}. Use larger groups.`,
      OUTPUT_TOO_LARGE: () => 'The result is larger than the server allows.',
      NOT_SMALLER: () =>
        'This file cannot be made any smaller at this level. Your original file has not changed.',
      NEEDS_OCR: () =>
        'This document contains scanned images without text, so it cannot be turned into an editable document yet. Its text has to be recognized with OCR first.',
      NO_TABLES: () =>
        'No tables were found in this document, so there is nothing to move to Excel.',
      IMAGE_TOO_LARGE: () => 'The image is too large to process. Use a lower resolution.',
      PROCESSING_TIMEOUT: () => 'This document took too long to process. Try a smaller file.',
      PROCESSING_FAILED: () => 'This document could not be processed.',
      UPLOAD_TIMEOUT: () => 'The upload took too long. Check your connection and try again.',
      SERVER_BUSY: () => 'The server is busy. Try again in a moment.',
      SERVICE_UNAVAILABLE: () => 'The service is not available. Try again in a moment.',
      INTERNAL_ERROR: () => 'The server ran into a problem. Try again in a moment.',
    },
  },
};
