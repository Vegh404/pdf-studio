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
  crash: {
    title: 'This page failed to load',
    body: 'The connection may have dropped, or there is a new version. Your files on the server are not affected.',
    reload: 'Reload',
  },
  layout: {
    skip: 'Skip to content',
    offline: 'You are offline. Connect to the internet to upload, process, or download files.',
    nav: 'Main',
    menu: 'Menu',
    links: {
      home: 'Home',
      convert: 'Converter',
      edit: 'Editor',
      merge: 'Merge',
      split: 'Split',
      compress: 'Compress',
      ocr: 'OCR',
      tools: 'All tools',
      about: 'About',
    },
    privacyLong: 'Privacy and file retention',
    useLight: 'Use light theme',
    useDark: 'Use dark theme',
    language: 'Language',
    color: {
      button: 'Theme',
      title: 'Color theme',
      intro: 'Personalize your PDF Studio',
      close: 'Close color theme',
      saved: 'Saved automatically on this device',
      reset: 'Reset',
    },
  },
  home: {
    pill: 'Free online PDF tools',
    tagline: 'All-in-one PDF solution',
    intro: 'Convert, edit, merge, split, and compress PDFs. All free, no account required!',
    start: 'Start using now',
    explore: 'Explore all tools',
    note: ['Just upload,', 'process, and', 'download!'],
    mascot: 'The PDF Studio mascot winking and reaching out a hand',
    popularTitle: 'Popular tools',
    popularIntro: 'Choose a tool to get started',
    viewAll: 'View all',
    popular: {
      convert: { name: 'PDF converter', body: 'To and from PDF' },
      edit: { name: 'PDF editor', body: 'Text, images, signatures' },
      merge: { name: 'Merge PDF', body: 'Combine several files' },
      split: { name: 'Split PDF', body: 'Pull out the pages you need' },
      compress: { name: 'Compress PDF', body: 'Reduce the file size' },
      ocr: { name: 'OCR', body: 'Read text in scans' },
    },
    deleteTitle: 'Deleted automatically',
    deleteTime: (minutes) => `in ${count(minutes, 'minute')}`,
    deleteBody: (minutes) =>
      `Files and results can no longer be opened ${count(minutes, 'minute')} after the first upload, and are then deleted from the server.`,
    chibi: 'A small mascot hugging a PDF file',
    features: [
      { title: 'Fast', body: 'Processed right away on the server' },
      { title: 'Secure and private', body: 'Every file has a random key' },
      { title: 'No account', body: 'Open it, use it, done' },
      { title: 'Easy to use', body: 'On a laptop or a phone' },
    ],
    faqTitle: 'Common questions',
    faq: (minutes) => [
      {
        question: 'Is it really free?',
        answer: 'Yes. Every tool works without an account, and results have no watermark.',
      },
      {
        question: 'How long are my files kept?',
        answer: `${count(minutes, 'minute')} from the moment the first file is uploaded. Opening or downloading a file does not add time.`,
      },
      {
        question: 'Who can open my files?',
        answer:
          'Only the browser that uploaded them, because every job has a random key. Even the owner of this site does not see what is in your documents, only technical data such as file size and processing time.',
      },
      {
        question: 'Will a PDF converted to Word look exactly the same?',
        answer:
          'Not always. Simple documents are usually very close, while complex layouts may need some tidying up.',
      },
    ],
  },
  stats: {
    title: 'Usage statistics',
    period: 'Last 7 days',
    files: 'Files processed',
    conversions: 'Conversions',
    edits: 'Edits',
    success: 'Successful',
    chart: 'Files processed per day',
    day: 'Day',
    empty: 'No files have been processed in the last 7 days.',
    failed: 'The statistics could not be loaded.',
  },
  recent: {
    title: 'Recent documents',
    left: (minutes) => `${minutes} min left`,
    working: 'Processing',
    resume: (name) => `Continue with ${name}`,
    empty: 'No documents yet. Files you upload in this tab will appear here.',
    note: 'Only visible in this browser tab.',
    failed: 'Recent documents could not be loaded.',
  },
  about: {
    title: 'A little dream, made real.',
    hello: 'Hi, I’m',
    portrait: 'Illustration of Hwasalty with glasses and a PDF Studio hoodie, making a peace sign',
    story: [
      'PDF Studio started as a little dream I had back in my college days: the dream of creating a free, useful, and accessible tool that everyone could use.',
      'Years have passed, and today that little dream has finally become reality.',
      'Built with Rust-powered backend technology, PDF Studio is designed with performance, efficiency, and reliability in mind.',
    ],
    valuesTitle: 'My philosophy is simple',
    values: [
      {
        title: '100% free',
        body: 'No subscriptions, no hidden fees, just free tools for everyone.',
      },
      {
        title: 'Privacy and security',
        body: 'Your documents deserve to be handled with care. Your privacy always matters.',
      },
      { title: 'Powered by Rust', body: 'Built with a modern, high-performance backend.' },
    ],
    closing: [
      'I believe useful tools shouldn’t always come with a price tag.',
      'This project is more than just software. It’s a dream from my college days, finally brought to life.',
    ],
    motto: 'Made with passion, shared with everyone.',
    portfolio: 'Portfolio',
    artTitle: 'About Lavi',
    art: 'Honestly, I can’t draw. The Lavi character you see on this site was generated with AI, not drawn by me.',
    findMe: 'Find me here',
    newTab: '(opens in a new tab)',
  },
  chat: {
    open: 'Ask Lavi',
    title: 'Lavi',
    role: 'PDF Studio helper',
    close: 'Close chat',
    log: 'Chat with Lavi',
    you: 'You:',
    mascot: 'Lavi winking from behind a laptop with a white cat',
    greeting:
      'Hi, I’m Lavi! What would you like to know about PDF Studio? Pick a question or type your own.',
    unknown:
      'Sorry, I don’t have an answer for that yet. Try fewer or different words, or pick a question below.',
    placeholder: 'Type a question…',
    send: 'Send',
    note: 'Prepared answers, not AI. This chat is not sent or stored.',
    aiNote:
      'Uses AI and can be wrong. Questions are processed by Cloudflare, so leave out personal data.',
    thinking: 'Lavi is thinking…',
    links: {
      tools: 'See all tools',
      convert: 'Conversion tools',
      merge: 'Merge PDF',
      split: 'Split PDF',
      organize: 'Organize Pages',
      compress: 'Compress PDF',
      edit: 'Edit PDF',
      sign: 'Sign PDF',
      watermark: 'Watermark PDF',
      'page-numbers': 'Page Numbers',
      ocr: 'OCR',
      repair: 'Repair PDF',
      lock: 'Lock PDF',
      unlock: 'Unlock PDF',
      'docx-to-pdf': 'Word to PDF',
      'xlsx-to-pdf': 'Excel to PDF',
      'pptx-to-pdf': 'PowerPoint to PDF',
      'pdf-to-docx': 'PDF to Word',
      'pdf-to-xlsx': 'PDF to Excel',
      'pdf-to-pptx': 'PDF to PowerPoint',
      'image-to-pdf': 'Images to PDF',
      'pdf-to-image': 'PDF to Images',
      about: 'About',
      privacy: 'Privacy',
    },
    topics: {
      hello: { question: 'Hello!', answer: () => 'Hello! How can I help?' },
      thanks: { question: 'Thanks!', answer: () => 'You’re welcome! Happy to help.' },
      bot: {
        question: 'Who is Lavi?',
        answer: ({ ai }) =>
          ai
            ? 'I’m Lavi, the PDF Studio mascot. I’m not a person. Common questions have prepared answers, and I use AI for the rest, so I can be wrong sometimes.'
            : 'I’m Lavi, the PDF Studio mascot. I’m not a person and not an AI. My answers were written in advance, so I only know about PDF Studio.',
      },
      tease: {
        question: 'Are you making fun of me?',
        answer: () =>
          'Maybe a little, bleh! :P Just kidding, my face simply looks like this. So, which PDF are we fixing today?',
      },
      maker: {
        question: 'Who made PDF Studio?',
        answer: () =>
          'That would be hwasalty: glasses, hoodie, tries to look cool, but can’t draw at all, so I had to be made with AI. This site was a little dream from college and only took years to finish. No rush, boss! Still, every tool is free, so I’ll allow it. Don’t tell anyone I said this, bleh!',
      },
      start: {
        question: 'How does it work?',
        answer: () =>
          'Pick a tool, upload your file, choose the options, and download the result. No account needed. You can merge, split, compress, edit, convert, and recognize text in scans.',
      },
      convert: {
        question: 'Which files can I convert?',
        answer: () =>
          'Word, Excel, PowerPoint, JPG, and PNG can become PDF. PDF can also become Word, Excel, PowerPoint, JPG, or PNG. For Office files, use DOCX, XLSX, or PPTX.',
      },
      officeToPdf: {
        question: 'How do I turn Word into PDF?',
        answer: () =>
          'Pick the tool for your file type and upload it. DOCX, XLSX, and PPTX are accepted. Fonts missing on the server are replaced with similar ones, so lines may shift slightly.',
      },
      pdfToOffice: {
        question: 'How do I turn PDF into Word?',
        answer: () =>
          'Open the tool for the format you want and upload the PDF. The content is rebuilt so you can edit it, so it may not look exactly the same. For scans, run OCR first.',
      },
      imageToPdf: {
        question: 'How do I turn photos into a PDF?',
        answer: () =>
          'Upload JPG or PNG files, drag them into order, and turn them into one PDF. Each image becomes one page.',
      },
      pdfToImage: {
        question: 'How do I turn a PDF into images?',
        answer: () =>
          'Upload the PDF, choose JPG or PNG and a resolution, then export. You can pick only the pages you need.',
      },
      quality: {
        question: 'Will the converted file look the same?',
        answer: () =>
          'Not always. Simple documents are usually very close, while complex layouts may need tidying up. If you need the exact look, turn the pages into images.',
      },
      merge: {
        question: 'How do I merge PDFs?',
        answer: ({ files }) => `Upload up to ${files} PDFs, drag them into order, then merge.`,
      },
      split: {
        question: 'How do I split a PDF?',
        answer: () =>
          'Upload one PDF and choose how: every page, by range, only certain pages, or in equal groups.',
      },
      organize: {
        question: 'How do I rotate or delete pages?',
        answer: () =>
          'Use Organize Pages. You can rotate, delete, duplicate, and reorder pages there.',
      },
      compress: {
        question: 'How do I make a PDF smaller?',
        answer: () =>
          'There are three levels: Light, Balanced, and High. Light keeps the quality. The other two lower the image quality to make the file smaller.',
      },
      edit: {
        question: 'What can I edit in a PDF?',
        answer: () =>
          'You can add text, images, signatures, highlights, watermarks, and page numbers. The original text cannot be retyped, but you can cover it with a box and write new text on top.',
      },
      sign: {
        question: 'Can I sign a PDF?',
        answer: () =>
          'Yes! Open Sign PDF, draw your signature with a finger or mouse, and drag it into place. You can also use a picture of it. It is only a picture though, not a certified digital signature.',
      },
      watermark: {
        question: 'How do I add a watermark?',
        answer: () =>
          'Use Watermark PDF! Type the text, set the color and opacity, and it goes on every page. Removing a watermark that is already there is not possible yet.',
      },
      numbers: {
        question: 'Can I add page numbers?',
        answer: () =>
          'Yes! Open Page Numbers, pick a position, and choose the first number. You can skip the cover too.',
      },
      ocr: {
        question: 'What about scanned PDFs?',
        answer: () =>
          'Use OCR to make the text in scans or photos searchable and easy to copy. After that you can turn the PDF into Word. Handwriting and blurry photos are often misread.',
      },
      limits: {
        question: 'What is the largest file size?',
        answer: ({ fileMb, files }) =>
          `Up to ${fileMb} MB per file. Tools that take several files accept up to ${files} at once.`,
      },
      retention: {
        question: 'How long are my files kept?',
        answer: ({ minutes }) =>
          `Files and results can no longer be opened ${count(minutes, 'minute')} after the first upload, and are then deleted from the server. Download your result before the time runs out.`,
      },
      privacy: {
        question: 'Are my files safe?',
        answer: ({ minutes }) =>
          `Only the browser that uploaded a file can open it. The owner of this site does not see what is in your documents, only technical data. All files are deleted automatically after ${count(minutes, 'minute')}.`,
      },
      free: {
        question: 'Is it really free?',
        answer: () => 'Yes, every tool is free, needs no account, and adds no watermark.',
      },
      account: {
        question: 'Do I need an account?',
        answer: () => 'No. Open a tool, upload your file, and start right away.',
      },
      password: {
        question: 'What about password-protected PDFs?',
        answer: () =>
          'If you know the password, remove it with Unlock PDF first. The result works in every other tool. To add a password, use Lock PDF. A forgotten password cannot be recovered here.',
      },
      repair: {
        question: 'Can you repair a damaged PDF?',
        answer: () =>
          'Try Repair PDF. It rebuilds the file from whatever is still inside. Parts that are gone, for example after an interrupted download, cannot be restored.',
      },
      failed: {
        question: 'Why did my file fail?',
        answer: ({ fileMb }) =>
          `Usually the file is damaged, locked with a password, larger than ${fileMb} MB, or its time ran out. Check the message on the tool page, then upload it again.`,
      },
      slow: {
        question: 'Why is it taking so long?',
        answer: () =>
          'Documents are processed in turn, so you may have to wait in line. Large documents and OCR also take longer.',
      },
      download: {
        question: 'How do I download the result?',
        answer: ({ minutes }) =>
          `A download button appears on the tool page when processing is done. Download it within ${count(minutes, 'minute')} of the first upload. If you left the page, look under Recent documents on the home page in the same tab.`,
      },
      mobile: {
        question: 'Does it work on a phone?',
        answer: () =>
          'Yes, right in your phone’s browser. You can also install PDF Studio like an app from the browser menu. Processing files still needs the internet.',
      },
      display: {
        question: 'How do I change the theme or language?',
        answer: () =>
          'It is all at the top right: ID/EN for the language, the sun or moon for light and dark mode, and the colored circle for the theme.',
      },
    },
  },
  notFound: {
    title: 'Page not found',
    body: 'The address may be mistyped or may have changed.',
    back: 'Back to home',
  },
  privacy: {
    intro: (minutes) =>
      `All files and results are deleted automatically after ${count(minutes, 'minute')}. Here is how it works.`,
    rules: [
      {
        title: 'Counted from the first upload',
        body: 'Originals, results, previews, and ZIP files share the same time limit. Opening or downloading a file does not extend it.',
      },
      {
        title: 'Access closes on time',
        body: 'Once the time is up, files can no longer be opened. A separate process then deletes them from storage, usually within a few minutes, and tries again if that fails.',
      },
      {
        title: 'Only anonymous records remain',
        body: 'File names and access keys are deleted too. We keep the tool type, counts, sizes, and processing times for 30 days for statistics.',
      },
      {
        title: 'Only the key holder can open files',
        body: 'Every job has a random key. The owner of this site only sees technical data, not the contents of your documents.',
      },
      {
        title: 'PDF passwords are only used briefly',
        body: 'The password you type is only used to lock or unlock that document. During processing it stays in the temporary folder of the document, and it is deleted as soon as processing ends. It never enters the database, the server logs, or the backups.',
      },
      {
        title: 'Forgotten passwords cannot be recovered',
        body: 'We have no copy and cannot open your document without the password. Write it down somewhere safe and keep the original file.',
      },
      {
        title: 'Only unlock documents you have the right to open',
        body: 'Use this tool for your own documents or ones you are allowed to open. It asks for the correct password and does not guess or crack it.',
      },
    ],
    assistant: {
      title: 'Chats with Lavi use AI',
      body: 'Questions without a prepared answer are sent to Cloudflare Workers AI together with the last two messages. We do not store them, and your documents are never sent. Do not include personal data.',
    },
  },
  tools: {
    title: 'All tools',
    intro: 'Pick a tool, upload a file, and download the result. No account needed.',
    search: 'Search tools',
    searchHint: 'Search, for example Word',
    loadingList: 'Loading the tool list',
    noMatch: (term) => `No tools match “${term}”.`,
    all: 'All tools',
    filter: 'Filter by category',
    everything: 'All',
    uploadOnlyTitle: 'Upload only for now.',
    uploadOnlyBody: 'You can upload files and download them again, but not process them yet.',
    status: { upload_only: 'Try uploading, processing comes soon', coming_soon: 'Coming soon' },
    categories: {
      organize: 'Organize pages',
      convert: 'Convert',
      optimize: 'Optimize',
      edit: 'Edit',
      ocr: 'OCR',
      secure: 'Security',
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
    locked:
      'This PDF is password protected. Use the Unlock PDF tool first, then upload the result.',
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
    wait: 'Lavi starts as soon as it is your turn.',
    stay: 'Lavi is working on it. The result appears here when it is done.',
    progress: (percent) => `Processing your document… ${percent}%`,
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
  editor: {
    intro: 'Add new content on top of your PDF',
    notes: [
      'The original text cannot be retyped as in Word. You can cover it with a box and write new text on top.',
      'Cover boxes and cropping only hide content. It stays in the file, so do not use them to remove confidential data.',
      'Form fields and comments on pages where you add something become a fixed part of the page.',
      'Edits you have not saved are lost if you close or reload this web page.',
    ],
    open: 'Open editor',
    resume: 'Continue editing',
    unsaved: 'You have changes that are not saved to the PDF yet.',
    title: (name) => `Editor for ${name}`,
    toolbar: 'Editing tools',
    properties: 'Tool settings',
    undo: 'Undo',
    redo: 'Redo',
    save: 'Save PDF',
    saving: 'Saving…',
    close: 'Close editor',
    tools: {
      select: 'Select and move',
      text: 'Text',
      image: 'Image',
      signature: 'Signature',
      ink: 'Draw',
      highlight: 'Highlight',
      underline: 'Underline',
      strike: 'Strikethrough',
      cover: 'Cover box',
      crop: 'Crop page',
      watermark: 'Watermark',
      numbers: 'Page numbers',
    },
    help: {
      select: 'Pick a tool above, or click an object on the page to move and change it.',
      text: 'Click where the text should go.',
      ink: 'Draw directly on the page.',
      highlight: 'Drag across text. On scans, the highlight follows the area you drag.',
      underline: 'Drag across the text you want to underline.',
      strike: 'Drag across the text you want to strike through.',
      cover: 'Drag to cover an area. The content underneath is not removed from the file.',
      crop: 'Drag over the area to show. The rest is hidden, not deleted.',
      watermark: 'Shown in the middle of every page.',
      numbers: 'Numbers follow the order of the remaining pages.',
    },
    item: {
      text: 'Text',
      image: 'Image',
      cover: 'Cover box',
      mark: 'Text mark',
      ink: 'Drawing',
    },
    removeItem: 'Delete',
    rotateLeft: 'Rotate page left',
    rotateRight: 'Rotate page right',
    removePage: 'Delete this page',
    applyAll: 'Apply to all pages',
    cropRemove: 'Remove crop',
    numbersAdd: 'Add page numbers',
    numbersRemove: 'Remove page numbers',
    fields: {
      text: 'Text',
      textHint: 'Type here',
      font: 'Font',
      size: 'Size (pt)',
      color: 'Color',
      opacity: (percent) => `Opacity ${percent}%`,
      bold: 'Bold',
      width: 'Line width (pt)',
      diagonal: 'Diagonal',
      place: 'Position',
      start: 'Start from',
      withTotal: 'Include the page count',
      skipFirst: 'Skip the first page (cover)',
    },
    fonts: { sans: 'Sans (like Arial)', serif: 'Serif (like Times)', mono: 'Typewriter' },
    places: {
      'top-left': 'Top left',
      'top-center': 'Top center',
      'top-right': 'Top right',
      'bottom-left': 'Bottom left',
      'bottom-center': 'Bottom center',
      'bottom-right': 'Bottom right',
    },
    signature: {
      title: 'Signature',
      hint: 'Sign in this box with a mouse, finger, or pen.',
      pad: 'Signature area',
      inks: ['Black ink', 'Blue ink'],
      clear: 'Clear',
      upload: 'Use an image',
      note: 'This is a picture of a signature, not a certified digital signature.',
      cancel: 'Cancel',
      use: 'Use',
    },
    wrongPicture: 'Use a JPG or PNG image.',
    unsupported: (characters) =>
      `The editor fonts do not support these characters: ${characters}. Remove them before saving.`,
    fontsFailed: 'The editor fonts could not be loaded.',
  },
  sign: {
    intro: 'Place your signature on the PDF',
    notes: [
      'The result is a picture of a signature, not a certified digital signature.',
      'The picture is sent to the server only when you save, and is deleted automatically with the document.',
      'If this PDF already has a digital signature, that signature becomes invalid.',
      'Form fields and comments on signed pages become a fixed part of the page.',
    ],
    open: 'Create signature',
    resume: 'Continue',
  },
  watermark: {
    examples: ['CONFIDENTIAL', 'DRAFT', 'COPY'],
    examplesLabel: 'Example text',
    notes: [
      'Text that is too long shrinks to fit the page.',
      'A watermark labels the document but does not protect it. Someone with a PDF editor can still remove it.',
      'Form fields and comments become a fixed part of their page.',
    ],
    run: 'Add watermark',
  },
  pageNumbers: {
    notes: [
      'Numbers are written on top of the page. If the pages already have numbers, pick another position so they do not overlap.',
      'Form fields and comments on numbered pages become a fixed part of the page.',
    ],
    run: 'Add page numbers',
  },
  ocr: {
    languages: 'Document language',
    languagesHint: 'Pick only what the document uses. Extra languages slow things down.',
    unavailable: 'The OCR service is not running. Try again in a moment.',
    notes: (max) => [
      'You get a PDF that looks the same but has searchable, copyable text, plus a TXT file.',
      'Tilted pages are straightened only for reading. Blurry scans, dark photos, and handwriting are often misread.',
      'Pages that already have text are not changed.',
      `Up to ${max} pages per document. Each page takes a few seconds.`,
    ],
    run: 'Recognize text',
    confidence: (percent) => `Average confidence ${percent}%.`,
    good: 'Most of it was probably read correctly.',
    doubtful: 'Many words may be wrong.',
    confidenceNote:
      'This is an estimate by the OCR engine, not a guarantee. Double-check names, numbers, and dates.',
    low: (pages) => `Page ${pages}: hard to read, needs checking.`,
    empty: (pages) => `Page ${pages}: blank or no readable text.`,
    kept: (pages) => `Page ${pages}: already had text, so it was not changed.`,
    straightened: (pages) => `Page ${pages}: tilted, straightened before reading.`,
  },
  repair: {
    ready: 'Ready to repair',
    notes: [
      'Only content that is still in the file can be recovered. Missing parts cannot be restored.',
      'Bookmarks and form entries may be lost when the damage is severe.',
      'Your original file is not changed. The result is a new file.',
    ],
    run: 'Repair PDF',
    saved: (good, pages) => `${good} of ${count(pages, 'page')} with content.`,
    empty: (pages) =>
      `Page ${pages}: blank. The content may be lost, or the page was blank to begin with.`,
    check:
      'Check names, numbers, and dates before you use it. Damaged fonts can change letters or numbers, and parts of a page can be missing.',
  },
  password: {
    new: 'New password',
    repeat: 'Repeat the password',
    current: 'Password of this PDF',
    show: 'Show password',
    tooShort: (min) => `At least ${min} characters. Longer is safer.`,
    tooLong: 'This password is too long.',
    mismatch: 'The passwords do not match.',
    lockNotes: [
      'A forgotten password cannot be recovered, not even by us. Write it down and keep the original file.',
      'The document is locked with AES-256. Very old PDF apps may not be able to open it.',
      'The password is deleted from the server as soon as processing ends.',
    ],
    lock: 'Lock PDF',
    unlockNotes: [
      'Only for your own documents or ones you are allowed to open.',
      'The password must be correct. This tool cannot guess or crack passwords.',
      'The password is deleted from the server as soon as processing ends.',
    ],
    unlock: 'Unlock PDF',
    locked:
      'This PDF is now locked. Try opening it with your password before you delete the original.',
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
      INVALID_LOGIN: () => 'Wrong account name or password.',
      NOT_SIGNED_IN: () => 'Your session has ended. Sign in again to continue.',
      FORBIDDEN: () => 'This account can view but not make changes.',
      TOO_MANY_ATTEMPTS: () => 'Too many sign-in attempts. Wait five minutes and try again.',
      WRONG_PASSWORD: () => 'The current password is wrong.',
      WEAK_PASSWORD: () => 'The new password must be 12 to 200 characters long.',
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
        'This file is password protected or restricted by its owner. For a PDF, use the Unlock PDF tool first, then upload the result.',
      NOT_ENCRYPTED: () => 'This PDF is not locked, so you can use it right away.',
      WRONG_DOCUMENT_PASSWORD: () => 'The password is wrong. Check it and try again.',
      INVALID_DOCUMENT_PASSWORD: () =>
        'The password needs at least 4 characters and must not be too long.',
      BEYOND_REPAIR: () =>
        'Nothing in this PDF could be recovered. Download it again or ask the sender for a new copy.',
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
      ALREADY_HAS_TEXT: () => 'This document already has searchable text, so it does not need OCR.',
      NO_TEXT_FOUND: () =>
        'No text could be read. The pages may be blank, too blurry, or handwritten.',
      LANGUAGE_UNAVAILABLE: () => 'This language is not available on the server. Pick another one.',
      UNSUPPORTED_TEXT: () =>
        'Some characters are not supported by the editor fonts. Remove them and save again.',
      IMAGE_TOO_LARGE: () => 'The image is too large to process. Use a lower resolution.',
      PROCESSING_TIMEOUT: () => 'This document took too long to process. Try a smaller file.',
      PROCESSING_FAILED: () => 'This document could not be processed.',
      UPLOAD_TIMEOUT: () => 'The upload took too long. Check your connection and try again.',
      RATE_LIMITED: () => 'Too many requests in a short time. Wait a moment and try again.',
      TOO_MANY_ACTIVE: (p) =>
        `You already have ${count(p.limit, 'document')} being processed. Wait for one to finish.`,
      STORAGE_FULL: () => 'The server is out of storage space. Try again in a few minutes.',
      TOO_COMPLEX: () =>
        'This document needs more memory than the server allows. Try splitting it into smaller parts.',
      SERVER_BUSY: () => 'The server is busy. Try again in a moment.',
      SERVICE_UNAVAILABLE: () => 'The service is not available. Try again in a moment.',
      INTERNAL_ERROR: () => 'The server ran into a problem. Try again in a moment.',
    },
  },
};
