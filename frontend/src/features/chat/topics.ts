import type { Dictionary } from '../../lib/i18n';

export type TopicId = keyof Dictionary['chat']['topics'];
export type LinkId = keyof Dictionary['chat']['links'];

const OFFICE = '(word|docx?|excel|xlsx?|powerpoint|power point|pptx?|slides?|spreadsheet)';
const IMAGE = '(gambar|foto|jpe?g|png|images?|photos?|pictures?)';
/** Kata penghubung arah konversi, misalnya "word KE pdf". */
const TO = '\\b(ke|jadi\\w*|menjadi|to|into|as)\\b';
const from = (source: string, target: string) => new RegExp(`${source}.*${TO}.*${target}`);

/**
 * Pola dalam bahasa Indonesia dan Inggris. Yang pertama cocok yang dipakai, jadi topik yang khusus
 * ditulis lebih dulu daripada yang umum.
 */
const TOPICS: [TopicId, RegExp][] = [
  [
    'bot',
    /(siapa|nama) (kamu|namamu|anda)|(kamu|anda) (siapa|robot|manusia|ai)\b|namamu|lavi (itu )?siapa|siapa (itu )?lavi|who (are you|is lavi)|your name|are you (an? )?(ai|robot|bot|human|real)/,
  ],
  [
    'tease',
    /ngolok|olok|ledek|ngejek|mengejek|nyebelin|jail|\bwle+|(making fun|laugh\w*|mock\w*|teas\w*).*(me|us)\b|\bmean to me/,
  ],
  // Orangnya, bukan apa yang bisa dilihatnya; yang itu dijawab topik privasi.
  [
    'maker',
    /^(?!.*(li?h?at|baca|buka|akses|intip|file|dokumen|data|read|see|open|access|view|document)).*(\bowner|pemilik|majikan|\bbos(s|mu)?\b|pencipta)/,
  ],
  [
    'maker',
    /(yang|yg) (buat|bikin|membuat)|pembuat|pengembang|hwasalty|kontak|hubungi|lapor|who (made|built|created)|creator|developer|contact|report a/,
  ],
  [
    'password',
    /password|sandi|(ter|di)kunci|(buka|pasang|kasih|kunci|ngunci).*(kunci|pdf)|unlock|locked|protect|encrypt/,
  ],
  ['repair', /perbaik|benerin|betulin|rusak|corrupt|repair|damaged|broken|\bfix\b/],
  ['failed', /gagal|error|eror|fail|not working|doesn t work|macet|stuck/],
  // "Ada watermark gak" bertanya soal hasil di sini, jadi hanya permintaan yang ditangkap.
  [
    'watermark',
    /(tambah|pasang|kasih|beri|bikin|buat|cara|hapus|hilang|ilang|add|put|insert|create|make|how|remove|delete).*watermark|^watermark pdf/,
  ],
  ['sign', /tanda ?tangan|\bttd\b|\bsign(ature|ed|ing)?\b(?! ?(in|up)\b)/],
  [
    'numbers',
    /nom[oe]r(in|i)? (halaman|pdf)|(halaman|pdf).*(di|ber)?nom[oe]r|page numbers?|number\w* .*pages?/,
  ],
  [
    'edit',
    /(tambah|sisip|taruh|pasang|kasih|beri|add|insert|put|place).*(gambar|foto|logo|teks|tulisan|text|image|picture)/,
  ],
  ['compress', /ompres|compress|ecil|kegede|kebesar|reduce|smaller|shrink/],
  [
    'quality',
    /sama persis|berantakan|berubah|geser|identik|identical|exact|look the same|same as|layout|tata letak|\bfonts?\b/,
  ],
  [
    'ocr',
    /\bocr\b|scan|pindai|kenali teks|(salin|copy) (teks|text)|recogni|searchable|(teks|text) (dari|from|di|in) (gambar|foto|image|photo)/,
  ],
  ['officeToPdf', from(OFFICE, 'pdf')],
  ['pdfToOffice', from('pdf', OFFICE)],
  ['imageToPdf', from(IMAGE, 'pdf')],
  ['pdfToImage', from('pdf', IMAGE)],
  [
    'slow',
    /(lama|cepat).*(proses|konversi|jadi)|(proses|konversi).*lama|lambat|lemot|antre|slow|so long|queue|how fast/,
  ],
  ['download', /unduh|download|donlot|(simpan|ambil|save|get).*(hasil|result)/],
  ['account', /\bakun|login|log in|daftar|registra|register|account|sign ?up|sign in/],
  [
    'limits',
    /maksimal|maksimum|\bmaks?\b|\bbatas|limit|maximum|largest|biggest|berapa (mb|file|banyak)|terlalu besar|too (big|large)|how (many|big|large)/,
  ],
  [
    'organize',
    /puta?r|muter|mutar|rotat|urut|reorder|(hapus|buang|ilang|delete|remove).*(halaman|page)|ganda|duplica|susun|atur halaman/,
  ],
  [
    'retention',
    /berapa lama|hapus|simpan|ilang|delet|remove|stor(e|age)|\bkept\b|\bkeep\b|how long|expire|kadaluarsa|kedaluwarsa|\d+ (menit|minute)/,
  ],
  [
    'privacy',
    /privasi|privacy|\baman|rahasia|secur|\bsafe|siapa.*(lihat|buka|baca|akses|file|dokumen)|who (can|sees)|\badmin|pemilik|owner|intip|bocor|confidential|data (saya|aku|ku)|my data/,
  ],
  ['free', /gratis|bayar|biaya|harga|langganan|watermark|free|cost|price|\bpay|subscri/],
  ['merge', /gabung|satukan|jadi(kan)? satu|merge|combin|\bjoin/],
  ['split', /pisah|misah|pecah|potong|split|separat|extract|ambil halaman|ekstrak/],
  ['edit', /edit|teks|tulis|nulis|stabilo|highlight|coret|crop|annotat|isi formulir|fill/],
  // Keluhan umum, setelah topik yang lebih jelas tidak ada yang cocok.
  [
    'failed',
    /\b(ga|gak|ngga|nggak|enggak|tidak|tak|can t|cannot|won t|unable)\b.*(bisa|buka|unggah|upload|jalan|muncul|open|work|load)/,
  ],
  [
    'mobile',
    /\bhp\b|ponsel|handphone|android|iphone|install|instal|aplikasi|offline|phone|mobile|tablet|\bapp\b/,
  ],
  [
    'display',
    /tema|warna|gelap|terang|theme|colou?r|dark|light mode|bahasa|language|inggris|english/,
  ],
  ['convert', new RegExp(`konver|convert|ubah|${OFFICE}|${IMAGE}`)],
  [
    'start',
    /cara|bingung|tolong|(web|situs) apa|apa (ini|itu)|mulai|pakai|fitur|tools?\b|apa saja|bisa apa|bantu|help|how (do|to|can)|start|feature|what can/,
  ],
  ['thanks', /makas|terima ?kasih|thanks|thank you|\bthx\b|mantap|keren|bagus|great|nice|cool/],
  [
    'hello',
    /^(halo+|hai+|hi+|hello+|hey+|hei+|pagi|siang|sore|malam|selamat \w+|good \w+|assalamualaikum|permisi|p$)\b/,
  ],
];

/** Topik yang paling cocok dengan pertanyaan, atau null jika tidak ada. */
export function findTopic(question: string): TopicId | null {
  const text = question
    .toLowerCase()
    .normalize('NFKD')
    .replace(/(->|→|=>)/g, ' ke ')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim();
  return TOPICS.find(([, pattern]) => pattern.test(text))?.[0] ?? null;
}

/** Pertanyaan panjang biasanya punya detail yang tidak terjawab oleh teks siap pakai. */
const SHORT_QUESTION = 8;
export const isShort = (question: string) => question.trim().split(/\s+/).length <= SHORT_QUESTION;

const MAX_LINKS = 3;
/** Tool yang namanya disebut dalam jawaban AI, urut sesuai jawabannya. */
export function mentionedLinks(answer: string, names: Dictionary['chat']['links']): LinkId[] {
  let rest = answer;
  return (Object.keys(names) as LinkId[])
    .filter((id) => !NOT_TOOLS.has(id))
    .sort((a, b) => names[b].length - names[a].length)
    .map((id) => {
      const name = new RegExp(`\\b${names[id]}\\b`, 'gi');
      const at = rest.search(name);
      // "Buka Kunci PDF" tidak boleh terbaca juga sebagai "Kunci PDF".
      rest = rest.replace(name, (found) => '\0'.repeat(found.length));
      return { id, at };
    })
    .filter(({ at }) => at >= 0)
    .sort((a, b) => a.at - b.at)
    .slice(0, MAX_LINKS)
    .map(({ id }) => id);
}
const NOT_TOOLS = new Set<LinkId>(['tools', 'convert', 'about', 'privacy']);

/** Tombol di bawah jawaban. */
export const TOPIC_LINKS: Partial<Record<TopicId, LinkId[]>> = {
  start: ['tools'],
  convert: ['convert'],
  officeToPdf: ['docx-to-pdf', 'xlsx-to-pdf', 'pptx-to-pdf'],
  pdfToOffice: ['pdf-to-docx', 'pdf-to-xlsx', 'pdf-to-pptx'],
  imageToPdf: ['image-to-pdf'],
  pdfToImage: ['pdf-to-image'],
  quality: ['pdf-to-image'],
  merge: ['merge'],
  split: ['split'],
  organize: ['organize'],
  compress: ['compress'],
  edit: ['edit'],
  sign: ['sign'],
  watermark: ['watermark'],
  numbers: ['page-numbers'],
  ocr: ['ocr'],
  password: ['unlock', 'lock'],
  repair: ['repair'],
  privacy: ['privacy'],
  retention: ['privacy'],
  maker: ['about'],
};

export const linkTo = (id: LinkId) =>
  id === 'tools' || id === 'about' || id === 'privacy'
    ? `/${id}`
    : id === 'convert'
      ? '/tools?category=convert'
      : `/tools/${id}`;

/** Ditawarkan sebagai tombol, dari yang paling sering dibutuhkan. */
export const SUGGESTED: TopicId[] = [
  'start',
  'retention',
  'pdfToOffice',
  'compress',
  'limits',
  'privacy',
  'edit',
  'sign',
  'ocr',
  'free',
  'watermark',
  'numbers',
  'password',
  'repair',
  'failed',
  'quality',
  'mobile',
];
