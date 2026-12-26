import type { ErrorParams } from '../api';

const limitMb = ({ limit = 0 }: ErrorParams) => Math.floor(limit / (1024 * 1024));

/** Batas yang sedang berlaku, untuk jawaban Lavi. */
interface ChatFacts {
  minutes: number;
  fileMb: number;
  files: number;
  /** Pertanyaan bisa dijawab AI. */
  ai: boolean;
}
interface ChatTopic {
  question: string;
  answer: (facts: ChatFacts) => string;
}
/** Menjaga nama setiap topik tetap dikenal TypeScript. */
const chatTopics = <Id extends string>(topics: Record<Id, ChatTopic>) => topics;

const SCAN_NOTE =
  'Halaman hasil scan tidak punya teks. Dokumen yang seluruhnya hasil scan ditolak; jalankan OCR lebih dulu.';

/** Bentuk kamus ini menjadi acuan; bahasa lain wajib melengkapi semua kuncinya. */
export const id = {
  locale: 'id-ID',
  common: {
    loadingTool: 'Memuat tool…',
    pages: (count: number) => `${count} halaman`,
    preview: (name: string) => `Pratinjau ${name}`,
    download: (name: string) => `Unduh ${name}`,
    remove: (name: string) => `Hapus ${name}`,
  },
  crash: {
    title: 'Halaman ini gagal dimuat',
    body: 'Koneksi mungkin terputus, atau ada versi baru. File Anda di server tidak terpengaruh.',
    reload: 'Muat ulang',
  },
  layout: {
    skip: 'Langsung ke konten',
    offline:
      'Anda sedang offline. Sambungkan internet untuk mengunggah, memproses, atau mengunduh file.',
    nav: 'Utama',
    menu: 'Menu',
    links: {
      home: 'Beranda',
      convert: 'Konversi',
      edit: 'Editor',
      merge: 'Gabung',
      split: 'Pisah',
      compress: 'Kompres',
      ocr: 'OCR',
      tools: 'Semua tool',
      about: 'Tentang',
    },
    privacyLong: 'Privasi dan masa simpan file',
    useLight: 'Gunakan tema terang',
    useDark: 'Gunakan tema gelap',
    language: 'Bahasa',
    color: {
      button: 'Tema',
      title: 'Tema warna',
      intro: 'Pilih warna PDF Studio Anda',
      close: 'Tutup tema warna',
      saved: 'Tersimpan otomatis di perangkat ini',
      reset: 'Reset',
    },
  },
  home: {
    pill: 'Tool PDF online gratis',
    tagline: 'Semua urusan PDF, satu tempat',
    intro: 'Ubah, edit, gabung, pisah, dan kompres PDF. Gratis dan tanpa akun!',
    start: 'Mulai sekarang',
    explore: 'Lihat semua tool',
    note: ['Unggah,', 'proses,', 'lalu unduh!'],
    mascot: 'Maskot PDF Studio mengedipkan mata dan mengulurkan tangan',
    popularTitle: 'Tool populer',
    popularIntro: 'Pilih tool untuk mulai',
    viewAll: 'Lihat semua',
    popular: {
      convert: { name: 'Konversi PDF', body: 'Dari dan ke PDF' },
      edit: { name: 'Editor PDF', body: 'Teks, gambar, tanda tangan' },
      merge: { name: 'Gabung PDF', body: 'Satukan beberapa file' },
      split: { name: 'Pisah PDF', body: 'Ambil halaman tertentu' },
      compress: { name: 'Kompres PDF', body: 'Perkecil ukuran file' },
      ocr: { name: 'OCR', body: 'Kenali teks hasil scan' },
    },
    deleteTitle: 'Terhapus otomatis',
    deleteTime: (minutes: number) => `dalam ${minutes} menit`,
    deleteBody: (minutes: number) =>
      `File dan hasilnya tidak bisa dibuka lagi ${minutes} menit setelah unggahan pertama, lalu dihapus dari server.`,
    chibi: 'Maskot kecil memeluk file PDF',
    features: [
      { title: 'Cepat', body: 'Langsung diproses di server' },
      { title: 'Aman dan pribadi', body: 'Setiap file punya kunci acak' },
      { title: 'Tanpa akun', body: 'Buka, pakai, selesai' },
      { title: 'Nyaman dipakai', body: 'Di laptop maupun ponsel' },
    ],
    faqTitle: 'Yang sering ditanyakan',
    faq: (minutes: number) => [
      {
        question: 'Apakah benar-benar gratis?',
        answer: 'Ya. Semua tool bisa dipakai tanpa membuat akun dan hasilnya tanpa watermark.',
      },
      {
        question: 'Berapa lama file saya disimpan?',
        answer: `${minutes} menit sejak file pertama diunggah. Membuka atau mengunduh file tidak menambah waktunya.`,
      },
      {
        question: 'Siapa yang bisa membuka file saya?',
        answer:
          'Hanya browser yang mengunggahnya, karena setiap pekerjaan punya kunci acak. Pemilik web ini pun tidak melihat isi dokumen Anda, hanya data teknis seperti ukuran file dan waktu proses.',
      },
      {
        question: 'Apakah hasil konversi ke Word akan sama persis?',
        answer:
          'Belum tentu. Dokumen sederhana biasanya sangat mirip, sedangkan tata letak yang rumit mungkin perlu dirapikan.',
      },
    ],
  },
  stats: {
    title: 'Statistik pemakaian',
    period: '7 hari terakhir',
    files: 'File diproses',
    conversions: 'Konversi',
    edits: 'Edit',
    success: 'Berhasil',
    chart: 'File yang diproses per hari',
    day: 'Hari',
    empty: 'Belum ada file yang diproses dalam 7 hari terakhir.',
    failed: 'Statistik belum bisa dimuat.',
  },
  recent: {
    title: 'Dokumen terakhir',
    left: (minutes: number) => `${minutes} menit lagi`,
    working: 'Sedang diproses',
    resume: (name: string) => `Lanjutkan ${name}`,
    empty: 'Belum ada dokumen. File yang diunggah di tab ini akan muncul di sini.',
    note: 'Hanya terlihat di tab browser ini.',
    failed: 'Dokumen terakhir belum bisa dimuat.',
  },
  about: {
    title: 'Mimpi kecil yang jadi nyata.',
    hello: 'Hai, aku',
    portrait: 'Ilustrasi Hwasalty berkacamata, memakai hoodie PDF Studio dan mengangkat dua jari',
    story: [
      'PDF Studio berawal dari mimpi kecilku semasa kuliah: membuat tool yang gratis, berguna, dan bisa dipakai siapa saja.',
      'Bertahun-tahun berlalu, dan hari ini mimpi kecil itu akhirnya jadi kenyataan.',
      'Dengan backend yang dibangun memakai Rust, PDF Studio dirancang agar cepat, efisien, dan bisa diandalkan.',
    ],
    valuesTitle: 'Prinsipku sederhana',
    values: [
      {
        title: '100% gratis',
        body: 'Tanpa langganan, tanpa biaya tersembunyi. Tool gratis untuk semua orang.',
      },
      {
        title: 'Privasi dan keamanan',
        body: 'Dokumenmu layak diperlakukan dengan hati-hati. Privasimu selalu penting.',
      },
      { title: 'Bertenaga Rust', body: 'Dibangun dengan backend modern berperforma tinggi.' },
    ],
    closing: [
      'Aku percaya tool yang berguna tidak harus selalu berbayar.',
      'Proyek ini lebih dari sekadar software. Ini mimpi dari masa kuliahku yang akhirnya terwujud.',
    ],
    motto: 'Dibuat sepenuh hati, dibagikan untuk semua.',
    portfolio: 'Portofolio',
    artTitle: 'Soal karakter Lavi',
    art: 'Jujur, aku nggak bisa gambar. Jadi karakter Lavi yang kamu lihat di web ini hasil generate AI, bukan gambar buatanku sendiri.',
    findMe: 'Temukan aku di sini',
    newTab: '(terbuka di tab baru)',
  },
  chat: {
    open: 'Tanya Lavi',
    title: 'Lavi',
    role: 'Teman ngobrol soal PDF',
    close: 'Tutup obrolan',
    log: 'Obrolan dengan Lavi',
    you: 'Kamu:',
    mascot: 'Lavi mengedipkan mata dari balik laptop bersama kucing putih',
    greeting:
      'Hai, aku Lavi! Lagi bingung soal PDF? Pilih pertanyaan di bawah atau ketik aja sendiri.',
    unknown:
      'Waduh, yang itu aku belum tahu jawabannya. Coba tanya pakai kata lain yang lebih singkat, atau pilih yang di bawah ini ya.',
    placeholder: 'Tanya apa aja soal PDF…',
    send: 'Kirim',
    note: 'Jawabannya otomatis, bukan AI. Obrolan ini nggak dikirim atau disimpan.',
    aiNote:
      'Dibantu AI, jadi bisa salah. Pertanyaan diproses Cloudflare, jangan tulis data pribadi ya.',
    thinking: 'Lavi lagi mikir…',
    links: {
      tools: 'Lihat semua tool',
      convert: 'Tool konversi',
      merge: 'Gabung PDF',
      split: 'Pisah PDF',
      organize: 'Atur Halaman',
      compress: 'Kompres PDF',
      edit: 'Edit PDF',
      sign: 'Tanda Tangan PDF',
      watermark: 'Watermark PDF',
      'page-numbers': 'Nomor Halaman',
      ocr: 'OCR',
      repair: 'Perbaiki PDF',
      lock: 'Kunci PDF',
      unlock: 'Buka Kunci PDF',
      'docx-to-pdf': 'Word ke PDF',
      'xlsx-to-pdf': 'Excel ke PDF',
      'pptx-to-pdf': 'PowerPoint ke PDF',
      'pdf-to-docx': 'PDF ke Word',
      'pdf-to-xlsx': 'PDF ke Excel',
      'pdf-to-pptx': 'PDF ke PowerPoint',
      'image-to-pdf': 'Gambar ke PDF',
      'pdf-to-image': 'PDF ke Gambar',
      about: 'Tentang',
      privacy: 'Privasi',
    },
    topics: chatTopics({
      hello: { question: 'Halo!', answer: () => 'Halo juga! Mau dibantu apa nih?' },
      thanks: {
        question: 'Makasih!',
        answer: () => 'Sama-sama! Kalau bingung lagi, panggil aku aja ya.',
      },
      bot: {
        question: 'Lavi itu siapa sih?',
        answer: ({ ai }) =>
          ai
            ? 'Aku Lavi, maskotnya PDF Studio! Aku bukan orang. Pertanyaan umum udah kusiapin jawabannya, sisanya kujawab pakai AI. Jadi kadang aku bisa salah ya.'
            : 'Aku Lavi, maskotnya PDF Studio! Aku bukan orang dan bukan AI. Jawabanku udah disiapin dari awal, jadi aku cuma ngerti soal PDF Studio.',
      },
      tease: {
        question: 'Kok kamu ngolok sih?',
        answer: () =>
          'Bairin, wleee! :P Bercanda kok, mukaku emang begini dari sananya. Jadi, PDF mana nih yang mau diberesin?',
      },
      maker: {
        question: 'Siapa yang bikin PDF Studio?',
        answer: () =>
          'Owner-ku namanya hwasalty. Orangnya berkacamata, sok cool pakai hoodie, tapi disuruh gambar nyerah, makanya aku dibikin pakai AI wkwk. Web ini mimpi kecilnya dari zaman kuliah, jadinya baru bertahun-tahun kemudian. Lama amat, bos! Tapi baik kok, semua tool-nya digratisin. Jangan bilang-bilang aku ngomong gini ya, wleee!',
      },
      start: {
        question: 'Cara pakainya gimana?',
        answer: () =>
          'Gampang kok! Pilih tool, unggah file, atur sesuai maumu, terus unduh hasilnya. Nggak perlu bikin akun. Di sini kamu bisa gabung, pisah, kompres, edit, konversi, sampai baca teks dari hasil scan.',
      },
      convert: {
        question: 'File apa aja yang bisa dikonversi?',
        answer: () =>
          'Word, Excel, PowerPoint, JPG, sama PNG bisa dijadiin PDF. Sebaliknya, PDF juga bisa jadi Word, Excel, PowerPoint, JPG, atau PNG. Buat file Office, pakai yang DOCX, XLSX, atau PPTX ya.',
      },
      officeToPdf: {
        question: 'Ubah Word ke PDF gimana?',
        answer: () =>
          'Pilih tool sesuai jenis filenya, terus unggah deh. Yang diterima DOCX, XLSX, sama PPTX. Kalau font-nya nggak ada di server, diganti yang mirip, jadi barisnya bisa geser dikit.',
      },
      pdfToOffice: {
        question: 'Ubah PDF ke Word gimana?',
        answer: () =>
          'Buka tool sesuai hasil yang kamu mau, terus unggah PDF-nya. Isinya disusun ulang biar bisa diedit, jadi tampilannya nggak selalu sama persis. Kalau PDF-nya hasil scan, jalanin OCR dulu ya.',
      },
      imageToPdf: {
        question: 'Mau jadiin foto ke PDF, gimana?',
        answer: () =>
          'Unggah JPG atau PNG-nya, geser buat ngatur urutan, terus jadiin satu PDF. Satu gambar jadi satu halaman.',
      },
      pdfToImage: {
        question: 'Ubah PDF ke gambar gimana?',
        answer: () =>
          'Unggah PDF-nya, pilih JPG atau PNG sama resolusinya, terus ekspor. Bisa pilih halaman tertentu aja kok.',
      },
      quality: {
        question: 'Hasil konversinya bakal sama persis?',
        answer: () =>
          'Belum tentu. Kalau dokumennya simpel biasanya mirip banget, tapi yang tata letaknya rumit mungkin perlu dirapiin. Kalau butuh yang sama persis, ubah aja jadi gambar.',
      },
      merge: {
        question: 'Cara gabungin PDF gimana?',
        answer: ({ files }) =>
          `Unggah PDF-nya, maksimal ${files} file. Geser buat ngatur urutan, terus gabungin deh.`,
      },
      split: {
        question: 'Cara misahin PDF gimana?',
        answer: () =>
          'Unggah satu PDF, terus pilih mau dipisah gimana: tiap halaman, per rentang, ambil halaman tertentu aja, atau per kelompok.',
      },
      organize: {
        question: 'Mau putar atau hapus halaman, gimana?',
        answer: () =>
          'Pakai Atur Halaman aja. Di situ kamu bisa muter, hapus, gandain, sama ngubah urutan halaman.',
      },
      compress: {
        question: 'Cara ngecilin ukuran PDF gimana?',
        answer: () =>
          'Ada tiga tingkat: Ringan, Seimbang, sama Tinggi. Yang Ringan nggak ngubah kualitas. Dua lainnya nurunin kualitas gambar biar filenya lebih kecil.',
      },
      edit: {
        question: 'Di PDF bisa ngedit apa aja?',
        answer: () =>
          'Bisa nambah teks, gambar, tanda tangan, stabilo, watermark, sama nomor halaman. Teks aslinya nggak bisa diketik ulang, tapi bisa kamu tutup pakai kotak terus tulis teks baru di atasnya.',
      },
      sign: {
        question: 'Bisa tanda tangan di PDF?',
        answer: () =>
          'Bisa dong! Buka Tanda Tangan PDF, coret-coret tanda tanganmu pakai jari atau mouse, terus geser ke tempat yang pas. Punya gambarnya? Bisa dipakai juga. Tapi ini cuma gambar ya, bukan tanda tangan digital bersertifikat.',
      },
      watermark: {
        question: 'Cara kasih watermark gimana?',
        answer: () =>
          'Pakai Watermark PDF! Tulis teksnya, atur warna sama kepekatannya, nanti langsung nempel di semua halaman. Kalau mau ngehapus watermark yang udah ada, itu belum bisa ya.',
      },
      numbers: {
        question: 'Bisa kasih nomor halaman?',
        answer: () =>
          'Bisa! Buka Nomor Halaman, pilih posisinya, terus mau mulai dari angka berapa. Sampulnya juga bisa dilewati biar nggak ikut dinomori.',
      },
      ocr: {
        question: 'Kalau PDF-nya hasil scan gimana?',
        answer: () =>
          'Pakai OCR! Nanti teks di hasil scan atau foto jadi bisa dicari dan disalin. Habis itu PDF-nya bisa kamu ubah ke Word. Tapi tulisan tangan sama foto buram sering salah kebaca ya.',
      },
      limits: {
        question: 'Ukuran file maksimal berapa?',
        answer: ({ fileMb, files }) =>
          `Maksimal ${fileMb} MB per file. Kalau tool-nya bisa nerima banyak file, sekali jalan bisa sampai ${files} file.`,
      },
      retention: {
        question: 'File aku disimpan berapa lama?',
        answer: ({ minutes }) =>
          `Cuma ${minutes} menit sejak unggahan pertama. Habis itu file sama hasilnya nggak bisa dibuka lagi, terus dihapus dari server. Jadi jangan lupa unduh dulu ya!`,
      },
      privacy: {
        question: 'File aku aman nggak?',
        answer: ({ minutes }) =>
          `Yang bisa buka cuma browser yang ngunggah. Pemilik web ini nggak ngelihat isi dokumenmu, cuma data teknisnya aja. Semua file juga dihapus otomatis setelah ${minutes} menit.`,
      },
      free: {
        question: 'Beneran gratis?',
        answer: () =>
          'Beneran! Semua tool gratis, nggak pakai akun, dan hasilnya nggak dikasih watermark.',
      },
      account: {
        question: 'Harus bikin akun dulu?',
        answer: () => 'Nggak usah! Tinggal buka tool-nya, unggah file, langsung pakai.',
      },
      password: {
        question: 'Kalau PDF-nya dikunci password?',
        answer: () =>
          'Buka dulu kuncinya di Buka Kunci PDF, asal kamu tahu password-nya. Habis itu bisa dipakai di tool lain. Mau masang password? Pakai Kunci PDF. Tapi kalau password-nya lupa, aku nggak bisa bantu buka ya.',
      },
      repair: {
        question: 'PDF-ku rusak, bisa dibenerin?',
        answer: () =>
          'Coba Perbaiki PDF! Isi yang masih ada di filenya bakal disusun ulang. Tapi yang udah hilang, misalnya karena unduhannya putus di tengah, nggak bisa dibalikin.',
      },
      failed: {
        question: 'Kok file aku gagal diproses?',
        answer: ({ fileMb }) =>
          `Biasanya karena filenya rusak, dikunci password, lebih dari ${fileMb} MB, atau masa simpannya udah habis. Coba cek pesan di halaman tool-nya, terus unggah lagi ya.`,
      },
      slow: {
        question: 'Kok prosesnya lama?',
        answer: () =>
          'Dokumen diproses gantian, jadi kadang harus ngantre dulu. Dokumen gede sama OCR juga emang butuh waktu lebih lama. Sabar ya!',
      },
      download: {
        question: 'Cara unduh hasilnya gimana?',
        answer: ({ minutes }) =>
          `Begitu prosesnya selesai, tombol unduh muncul di halaman tool-nya. Unduh sebelum ${minutes} menit sejak unggahan pertama ya. Kalau halamannya ketutup, cek Dokumen terakhir di beranda, di tab yang sama.`,
      },
      mobile: {
        question: 'Bisa dipakai di HP?',
        answer: () =>
          'Bisa dong, langsung dari browser HP. Mau dipasang kayak aplikasi juga bisa lewat menu browser. Tapi buat proses file tetap butuh internet ya.',
      },
      display: {
        question: 'Cara ganti tema atau bahasa gimana?',
        answer: () =>
          'Semuanya di kanan atas. ID/EN buat bahasa, matahari atau bulan buat mode terang dan gelap, terus bulatan warna buat ganti tema.',
      },
    }),
  },
  notFound: {
    title: 'Halaman tidak ditemukan',
    body: 'Alamatnya mungkin salah ketik atau sudah berubah.',
    back: 'Kembali ke beranda',
  },
  privacy: {
    intro: (minutes: number) =>
      `Semua file dan hasilnya dihapus otomatis setelah ${minutes} menit. Begini cara kerjanya.`,
    rules: [
      {
        title: 'Dihitung dari unggahan pertama',
        body: 'File asli, hasil, pratinjau, dan ZIP memakai batas waktu yang sama. Membuka atau mengunduh file tidak memperpanjangnya.',
      },
      {
        title: 'Akses ditutup tepat waktu',
        body: 'Begitu waktunya habis, file tidak bisa dibuka lagi. Proses terpisah lalu menghapusnya dari penyimpanan, biasanya dalam beberapa menit, dan mencoba lagi jika gagal.',
      },
      {
        title: 'Yang tersisa hanya catatan anonim',
        body: 'Nama file dan kunci akses ikut dihapus. Kami menyimpan jenis tool, jumlah, ukuran, dan waktu proses selama 30 hari untuk statistik.',
      },
      {
        title: 'Hanya pemegang akses yang bisa membuka',
        body: 'Setiap pekerjaan memiliki kunci acak. Pemilik web ini hanya melihat data teknis, bukan isi dokumen Anda.',
      },
      {
        title: 'Password PDF hanya dipakai sebentar',
        body: 'Password yang Anda ketik hanya dipakai untuk mengunci atau membuka dokumen itu. Selama proses, password berada di folder sementara dokumen, lalu dihapus begitu prosesnya selesai. Password tidak masuk database, catatan server, atau cadangan data.',
      },
      {
        title: 'Password yang lupa tidak bisa dipulihkan',
        body: 'Kami tidak punya salinannya dan tidak bisa membuka dokumen Anda tanpa password itu. Catat di tempat yang aman dan simpan file aslinya.',
      },
      {
        title: 'Buka kunci hanya untuk dokumen yang menjadi hak Anda',
        body: 'Gunakan tool ini untuk dokumen milik sendiri atau yang Anda diizinkan membukanya. Tool ini meminta password yang benar dan tidak menebak atau membobolnya.',
      },
    ],
    assistant: {
      title: 'Obrolan dengan Lavi dibantu AI',
      body: 'Pertanyaan yang belum punya jawaban siap pakai dikirim ke Cloudflare Workers AI bersama dua obrolan terakhir. Kami tidak menyimpan isinya, dan dokumen Anda tidak pernah ikut dikirim. Jangan menulis data pribadi di sana.',
    },
  },
  tools: {
    title: 'Semua tool',
    intro: 'Pilih tool, unggah file, lalu unduh hasilnya. Tidak perlu akun.',
    search: 'Cari tool',
    searchHint: 'Cari, misalnya Word',
    loadingList: 'Memuat daftar tool',
    noMatch: (term: string) => `Tidak ada tool yang cocok dengan “${term}”.`,
    all: 'Semua tool',
    filter: 'Saring menurut kategori',
    everything: 'Semua',
    uploadOnlyTitle: 'Baru tahap unggah.',
    uploadOnlyBody: 'File bisa diunggah dan diunduh kembali, tetapi belum bisa diproses.',
    status: { upload_only: 'Coba unggah, proses segera hadir', coming_soon: 'Segera hadir' },
    categories: {
      organize: 'Atur halaman',
      convert: 'Konversi',
      optimize: 'Optimasi',
      edit: 'Edit',
      ocr: 'OCR',
      secure: 'Keamanan',
    },
    loadFailed: 'Daftar tool gagal dimuat',
    loading: 'Memuat…',
    retry: 'Coba lagi',
  },
  sortable: {
    start: (position: number) => `Memindahkan urutan ${position}.`,
    over: (position: number) => `Berada di urutan ${position}.`,
    end: (position: number) => `Diletakkan di urutan ${position}.`,
    cancelled: 'Batal dipindahkan.',
    instructions:
      'Tekan spasi untuk mengangkat, tombol panah untuk memindahkan, spasi lagi untuk meletakkan, dan Escape untuk batal.',
    drag: (label: string) => `Geser ${label}`,
  },
  upload: {
    hint: (extensions: string, size: string, max: number) =>
      `${extensions} · maksimal ${size} per file${max > 1 ? ` · sampai ${max} file` : ''}`,
    drop: 'Tarik file ke sini',
    release: 'Lepaskan untuk mengunggah',
    choose: 'Pilih file',
    expiredTitle: 'Masa simpan sudah habis.',
    expiredBody: 'File sebelumnya tidak bisa dibuka lagi. Unggah ulang untuk memulai lagi.',
    singleFile: 'Tool ini memakai satu file. Hapus file di bawah untuk menggantinya.',
    yourFiles: 'File Anda',
    clear: 'Batalkan dan kosongkan',
    autoDelete: (minutes: number) =>
      `Semua file dihapus otomatis ${minutes} menit setelah unggahan pertama.`,
    /** Hitungan mundur ditampilkan di antara kedua bagian ini. */
    countdown: [
      'Akses ke file berakhir dalam ',
      ', lalu semuanya dihapus otomatis. Membuka atau mengunduh file tidak menambah waktu.',
    ],
    waiting: 'Menunggu giliran',
    uploading: (percent: number) => `Mengunggah ${percent}%`,
    checking: 'Memeriksa file',
    done: 'Terunggah',
    failed: 'Gagal diunggah',
    progress: (name: string) => `Progress ${name}`,
    wrongType: (extensions: string) => `Tool ini hanya menerima ${extensions}.`,
    empty: 'File ini kosong.',
    tooLarge: (size: string) => `Ukuran file melebihi batas ${size}.`,
    skipped: (count: number, max: number) =>
      `${count} file tidak ditambahkan. Tool ini menerima paling banyak ${max} file.`,
  },
  viewer: {
    close: 'Tutup pratinjau',
    pageList: 'Daftar halaman',
    openPage: (page: number) => `Buka halaman ${page}`,
    page: (page: number) => `Halaman ${page}`,
    pageOf: (page: number, count: number) => `Halaman ${page} dari ${count}`,
    opening: 'Membuka PDF…',
    previous: 'Halaman sebelumnya',
    next: 'Halaman berikutnya',
    pageNumber: 'Nomor halaman',
    zoomOut: 'Perkecil',
    zoomIn: 'Perbesar',
    fit: 'Paskan ke layar',
    pageFailed: 'Halaman ini gagal ditampilkan',
    locked: 'PDF ini terkunci password. Pakai tool Buka Kunci PDF dulu, lalu unggah hasilnya.',
    broken: 'Pratinjau tidak bisa dibuka. File mungkin rusak.',
    offline: 'Pratinjau tidak bisa dimuat. Periksa koneksi Anda.',
  },
  ranges: {
    empty: 'Isi minimal satu halaman, misalnya 1-5.',
    notPage: (part: string) => `“${part}” bukan nomor halaman. Contoh yang benar: 1, 3, 5-8.`,
    fromOne: 'Nomor halaman dimulai dari 1.',
    reversed: (part: string, from: number, to: number) =>
      `Rentang ${part} terbalik. Tulis ${from}-${to}.`,
    outside: (pages: number) => `Dokumen ini hanya punya ${pages} halaman.`,
  },
  process: {
    settings: 'Pengaturan proses',
    reading: 'Membaca halaman…',
    queued: 'Menunggu giliran di server…',
    working: 'Memproses dokumen…',
    wait: 'Lavi mulai begitu giliran Anda tiba.',
    stay: 'Lavi sedang mengerjakannya. Hasilnya muncul di sini begitu selesai.',
    progress: (percent: number) => `Memproses dokumen… ${percent}%`,
  },
  merge: {
    needTwo: 'Tambahkan minimal dua PDF untuk digabung.',
    order:
      'Halaman digabung dari file paling atas ke paling bawah. Geser file untuk mengubah urutannya.',
    run: 'Gabungkan PDF',
    runCount: (count: number) => `Gabungkan ${count} PDF`,
  },
  split: {
    legend: 'Cara memisah',
    modes: {
      every_page: { title: 'Setiap halaman', detail: 'Satu file untuk setiap halaman.' },
      ranges: { title: 'Per rentang', detail: 'Setiap rentang menjadi satu file.' },
      extract: {
        title: 'Ambil halaman tertentu',
        detail: 'Halaman pilihan digabung menjadi satu file.',
      },
      chunks: { title: 'Per kelompok', detail: 'Bagi rata dengan jumlah halaman tetap.' },
    },
    rangesLabel: 'Rentang halaman',
    extractLabel: 'Halaman yang diambil',
    sizeLabel: 'Halaman per file',
    sizeInvalid: 'Isi jumlah halaman per file, minimal 1.',
    tooMany: (files: number, max: number) =>
      `Pembagian ini menghasilkan ${files} file. Batasnya ${max} file, jadi perbesar kelompoknya.`,
    summary: (files: number, pages: number) => `${files} file dari ${pages} halaman`,
    preview: 'Pratinjau hasil',
    firstPage: (file: number) => `Halaman pertama file ${file}`,
    pagesShort: (label: string) => `Hal. ${label}`,
    more: (count: number) => `dan ${count} file lainnya`,
    run: 'Pisahkan PDF',
  },
  organize: {
    from: (count: number) => ` dari ${count}`,
    rotateAll: 'Putar semua',
    restore: 'Kembalikan semula',
    order: 'Susunan halaman',
    item: (page: number, position: number) => `halaman ${page} di urutan ${position}`,
    pageShort: (page: number) => `Hal. ${page}`,
    rotated: (page: number, degrees: number) => `Halaman ${page}, diputar ${degrees} derajat`,
    rotateLeft: (page: number) => `Putar halaman ${page} ke kiri`,
    rotateRight: (page: number) => `Putar halaman ${page} ke kanan`,
    duplicate: (page: number) => `Gandakan halaman ${page}`,
    remove: (page: number) => `Hapus halaman ${page}`,
    run: 'Simpan susunan',
  },
  compress: {
    legend: 'Tingkat kompresi',
    presets: {
      light: {
        title: 'Ringan',
        detail: 'Kualitas tetap sama. Cocok untuk dokumen teks; hasil scan jarang mengecil.',
      },
      balanced: {
        title: 'Seimbang',
        detail: 'Gambar disesuaikan ke 150 dpi. Tetap nyaman dibaca dan dicetak.',
      },
      high: {
        title: 'Tinggi',
        detail: 'Gambar disesuaikan ke 96 dpi. File paling kecil, detail gambar berkurang.',
      },
    },
    lossy:
      'Preset ini menurunkan kualitas gambar dan tidak bisa dibalik dari file hasil. Simpan file asli Anda.',
    run: 'Kompres PDF',
  },
  images: {
    sizeLegend: 'Ukuran halaman',
    sizes: {
      fit: { title: 'Ikuti gambar', detail: 'Halaman seukuran bentuk gambar, tanpa tepi putih.' },
      a4: {
        title: 'Kertas A4',
        detail: 'Tegak atau mendatar mengikuti gambar, dengan margin untuk dicetak.',
      },
    },
    order:
      'Satu gambar menjadi satu halaman, dari file paling atas ke paling bawah. Geser file untuk mengubah urutannya.',
    toPdf: 'Jadikan PDF',
    toPdfCount: (count: number) => `Jadikan PDF ${count} halaman`,
    formatLegend: 'Format gambar',
    formats: {
      jpeg: { title: 'JPG', detail: 'File lebih kecil. Cocok untuk foto dan berbagi.' },
      png: { title: 'PNG', detail: 'Tanpa kompresi yang merusak. Teks tetap tajam.' },
    },
    resolutionLegend: 'Resolusi',
    resolutions: {
      '96': { title: 'Layar', detail: '96 dpi. Ringan untuk dikirim.' },
      '150': { title: 'Standar', detail: '150 dpi. Nyaman dibaca saat diperbesar.' },
      '300': { title: 'Cetak', detail: '300 dpi. File paling besar.' },
    },
    pagesLabel: 'Halaman (kosongkan untuk semua)',
    tooMany: (max: number) =>
      `Paling banyak ${max} halaman sekali ekspor. Isi halaman yang diperlukan saja.`,
    summary: (count: number, pages: number) =>
      `${count} dari ${pages} halaman akan menjadi gambar.`,
    notEditable: 'Hasilnya gambar, bukan dokumen Office editable.',
    run: 'Ekspor gambar',
  },
  office: {
    ready: 'Siap diubah ke PDF',
    notesTitle: 'Yang perlu diketahui',
    toPdf: 'Ubah ke PDF',
    toPdfNotes: {
      'docx-to-pdf': [
        'Font yang tidak tersedia di server diganti font serupa, jadi pemisahan baris dan halaman bisa bergeser.',
        'Makro tidak dijalankan. Gambar yang hanya ditautkan dari internet tidak ikut tampil.',
      ],
      'xlsx-to-pdf': [
        'Setiap lembar dicetak menurut area cetak dan ukuran kertas di file Excel. Tabel lebar bisa terbagi ke beberapa halaman.',
        'Makro dan tautan ke file lain tidak dijalankan.',
      ],
      'pptx-to-pdf': [
        'Setiap slide menjadi satu halaman. Animasi, transisi, audio, dan video tidak ikut.',
        'Font yang tidak tersedia di server diganti font serupa.',
      ],
    },
    notIdentical: 'Hasilnya bisa diedit, tetapi tidak identik 100%',
    exactQuestion: 'Butuh tampilan yang sama persis?',
    exactLink: 'Ekspor halaman sebagai gambar',
    exactNote: '(bukan dokumen Office editable).',
    word: {
      title: 'Susun ulang menjadi Word',
      notes: [
        'Judul, paragraf, tabel, dan gambar disusun ulang dari posisinya di PDF.',
        'Tata letak rumit, tabel tanpa garis, catatan kaki, rumus, dan bentuk vektor bisa bergeser atau hilang.',
        'Dokumen dua kolom diurutkan menjadi satu kolom.',
        SCAN_NOTE,
      ],
      run: 'Ubah ke Word',
    },
    powerpoint: {
      title: 'Susun ulang menjadi PowerPoint',
      notes: [
        'Setiap halaman menjadi satu slide berisi kotak teks, tabel, dan gambar yang bisa digeser.',
        'Grafik dan bentuk vektor yang rumit tidak ikut. Animasi dan tema asli tidak tersimpan di PDF.',
        SCAN_NOTE,
      ],
      run: 'Ubah ke PowerPoint',
    },
    excel: {
      numbersLegend: 'Penulisan angka di dokumen',
      numbers: {
        auto: {
          title: 'Deteksi otomatis',
          detail: 'Angka yang bisa berarti dua hal, misalnya 1.200, dibiarkan sebagai teks.',
        },
        indonesian: {
          title: 'Indonesia',
          detail: 'Titik untuk ribuan, koma untuk desimal: 1.234,56.',
        },
        english: {
          title: 'Inggris',
          detail: 'Koma untuk ribuan, titik untuk desimal: 1,234.56.',
        },
      },
      title: 'Hanya tabel yang dipindahkan',
      notes: [
        'Setiap halaman yang berisi tabel menjadi satu lembar. Teks di luar tabel tidak ikut.',
        'PDF hanya menyimpan hasil hitungan, jadi rumus aslinya tidak bisa dikembalikan.',
        'Tabel tanpa garis ditebak dari kolom yang sejajar. Periksa lagi hasilnya sebelum dipakai.',
        SCAN_NOTE,
      ],
      run: 'Ubah ke Excel',
    },
  },
  editor: {
    intro: 'Tambahkan isi baru di atas PDF',
    notes: [
      'Teks asli di PDF tidak bisa diketik ulang seperti di Word. Anda bisa menutupnya dengan kotak, lalu menulis teks baru di atasnya.',
      'Kotak penutup dan crop hanya menyembunyikan. Isi di bawahnya masih ada di file, jadi jangan dipakai untuk menghapus data rahasia.',
      'Isian formulir dan komentar di halaman yang ditambahi objek menjadi bagian tetap halaman itu.',
      'Editan yang belum disimpan hilang jika halaman web ini ditutup atau dimuat ulang.',
    ],
    open: 'Buka editor',
    resume: 'Lanjutkan mengedit',
    unsaved: 'Ada perubahan yang belum disimpan ke PDF.',
    title: (name: string) => `Editor ${name}`,
    toolbar: 'Alat edit',
    properties: 'Pengaturan alat',
    undo: 'Urungkan',
    redo: 'Ulangi',
    save: 'Simpan PDF',
    saving: 'Menyimpan…',
    close: 'Tutup editor',
    tools: {
      select: 'Pilih dan geser',
      text: 'Teks',
      image: 'Gambar',
      signature: 'Tanda tangan',
      ink: 'Coret bebas',
      highlight: 'Stabilo',
      underline: 'Garis bawah',
      strike: 'Coret teks',
      cover: 'Kotak penutup',
      crop: 'Crop halaman',
      watermark: 'Watermark',
      numbers: 'Nomor halaman',
    },
    help: {
      select: 'Pilih alat di atas, atau klik objek di halaman untuk menggeser dan mengubahnya.',
      text: 'Klik posisi teks di halaman.',
      ink: 'Gambar langsung di halaman.',
      highlight: 'Geser melewati teks. Di hasil scan, sorotan mengikuti area yang Anda geser.',
      underline: 'Geser melewati teks yang ingin digarisbawahi.',
      strike: 'Geser melewati teks yang ingin dicoret.',
      cover: 'Geser untuk menutup area. Isi di bawahnya tidak terhapus dari file.',
      crop: 'Geser area yang ingin ditampilkan. Bagian lain disembunyikan, bukan dihapus.',
      watermark: 'Tampil di tengah setiap halaman.',
      numbers: 'Nomor mengikuti urutan halaman yang tersisa.',
    },
    item: {
      text: 'Teks',
      image: 'Gambar',
      cover: 'Kotak penutup',
      mark: 'Tanda teks',
      ink: 'Coretan',
    },
    removeItem: 'Hapus',
    rotateLeft: 'Putar halaman ke kiri',
    rotateRight: 'Putar halaman ke kanan',
    removePage: 'Hapus halaman ini',
    applyAll: 'Terapkan ke semua halaman',
    cropRemove: 'Batalkan crop',
    numbersAdd: 'Tambahkan nomor halaman',
    numbersRemove: 'Hapus nomor halaman',
    fields: {
      text: 'Isi teks',
      textHint: 'Ketik di sini',
      font: 'Huruf',
      size: 'Ukuran (pt)',
      color: 'Warna',
      opacity: (percent: number) => `Kepekatan ${percent}%`,
      bold: 'Tebal',
      width: 'Tebal garis (pt)',
      diagonal: 'Miring',
      place: 'Posisi',
      start: 'Mulai dari',
      withTotal: 'Sertakan jumlah halaman',
      skipFirst: 'Lewati halaman pertama (sampul)',
    },
    fonts: { sans: 'Tanpa kait (mirip Arial)', serif: 'Berkait (mirip Times)', mono: 'Mesin tik' },
    places: {
      'top-left': 'Kiri atas',
      'top-center': 'Tengah atas',
      'top-right': 'Kanan atas',
      'bottom-left': 'Kiri bawah',
      'bottom-center': 'Tengah bawah',
      'bottom-right': 'Kanan bawah',
    },
    signature: {
      title: 'Tanda tangan',
      hint: 'Tanda tangani di kotak ini dengan mouse, jari, atau pena.',
      pad: 'Area tanda tangan',
      inks: ['Tinta hitam', 'Tinta biru'],
      clear: 'Bersihkan',
      upload: 'Pakai gambar',
      note: 'Ini gambar tanda tangan, bukan tanda tangan digital bersertifikat.',
      cancel: 'Batal',
      use: 'Pakai',
    },
    wrongPicture: 'Pakai gambar JPG atau PNG.',
    unsupported: (characters: string) =>
      `Karakter ini belum didukung font editor: ${characters}. Hapus dulu sebelum menyimpan.`,
    fontsFailed: 'Font editor gagal dimuat.',
  },
  sign: {
    intro: 'Taruh tanda tangan di PDF',
    notes: [
      'Hasilnya gambar tanda tangan, bukan tanda tangan digital bersertifikat.',
      'Gambarnya baru dikirim ke server saat Anda menyimpan, lalu terhapus otomatis bersama dokumennya.',
      'Jika PDF ini sudah punya tanda tangan digital, tanda tangan digital itu menjadi tidak berlaku.',
      'Isian formulir dan komentar di halaman yang ditandatangani menjadi bagian tetap halaman itu.',
    ],
    open: 'Buat tanda tangan',
    resume: 'Lanjutkan',
  },
  watermark: {
    examples: ['RAHASIA', 'DRAF', 'SALINAN'],
    examplesLabel: 'Contoh teks',
    notes: [
      'Tulisan yang terlalu panjang mengecil sendiri supaya muat di halaman.',
      'Watermark menandai dokumen, bukan mengunci. Orang yang punya alat edit PDF masih bisa menghapusnya.',
      'Isian formulir dan komentar menjadi bagian tetap halamannya.',
    ],
    run: 'Pasang watermark',
  },
  pageNumbers: {
    notes: [
      'Nomor ditulis di atas isi halaman. Jika halamannya sudah bernomor, pilih posisi lain supaya tidak bertumpuk.',
      'Isian formulir dan komentar di halaman yang diberi nomor menjadi bagian tetap halaman itu.',
    ],
    run: 'Pasang nomor halaman',
  },
  ocr: {
    languages: 'Bahasa dokumen',
    languagesHint: 'Pilih yang benar-benar dipakai. Bahasa tambahan memperlambat proses.',
    unavailable: 'Layanan OCR sedang tidak aktif. Coba lagi sebentar lagi.',
    notes: (max: number) => [
      'Hasilnya PDF yang tampilannya sama tetapi teksnya bisa dicari dan disalin, ditambah file TXT.',
      'Halaman miring diluruskan hanya saat dibaca. Scan buram, foto gelap, dan tulisan tangan sering salah baca.',
      'Halaman yang sudah punya teks tidak diubah.',
      `Paling banyak ${max} halaman per dokumen. Setiap halaman butuh beberapa detik.`,
    ],
    run: 'Kenali teks',
    confidence: (percent: number) => `Keyakinan rata-rata ${percent}%.`,
    good: 'Kemungkinan besar terbaca baik.',
    doubtful: 'Banyak kata yang mungkin salah.',
    confidenceNote:
      'Angka ini perkiraan mesin OCR, bukan jaminan. Periksa lagi nama, angka, dan tanggal.',
    low: (pages: string) => `Halaman ${pages}: sulit dibaca, perlu diperiksa.`,
    empty: (pages: string) => `Halaman ${pages}: kosong atau tidak ada teks yang terbaca.`,
    kept: (pages: string) => `Halaman ${pages}: sudah punya teks, jadi tidak diubah.`,
    straightened: (pages: string) => `Halaman ${pages}: miring, diluruskan sebelum dibaca.`,
  },
  repair: {
    ready: 'Siap diperbaiki',
    notes: [
      'Yang bisa diselamatkan hanya isi yang masih ada di file. Bagian yang hilang tidak bisa dikembalikan.',
      'Bookmark dan isian formulir bisa ikut hilang jika kerusakannya parah.',
      'File asli Anda tidak diubah. Hasilnya menjadi file baru.',
    ],
    run: 'Perbaiki PDF',
    saved: (good: number, pages: number) => `${good} dari ${pages} halaman berisi.`,
    empty: (pages: string) =>
      `Halaman ${pages}: kosong. Isinya mungkin sudah hilang, atau memang kosong sejak awal.`,
    check:
      'Periksa lagi nama, angka, dan tanggal sebelum dipakai. Kerusakan pada font bisa membuat huruf atau angka berubah, dan sebagian isi halaman bisa hilang.',
  },
  password: {
    new: 'Password baru',
    repeat: 'Ulangi password',
    current: 'Password PDF ini',
    show: 'Tampilkan password',
    tooShort: (min: number) => `Minimal ${min} karakter. Lebih panjang lebih aman.`,
    tooLong: 'Password terlalu panjang.',
    mismatch: 'Kedua password tidak sama.',
    lockNotes: [
      'Password yang lupa tidak bisa dipulihkan, juga oleh kami. Catat dulu dan simpan file aslinya.',
      'Dokumen dikunci dengan AES-256. Aplikasi PDF yang sangat lama mungkin tidak bisa membukanya.',
      'Password dihapus dari server begitu proses selesai.',
    ],
    lock: 'Kunci PDF',
    unlockNotes: [
      'Hanya untuk dokumen milik Anda atau yang Anda diizinkan membukanya.',
      'Password harus benar. Tool ini tidak bisa menebak atau membobol password.',
      'Password dihapus dari server begitu proses selesai.',
    ],
    unlock: 'Buka kunci PDF',
    locked:
      'PDF ini sekarang terkunci. Coba buka dengan password Anda sebelum menghapus file aslinya.',
  },
  results: {
    ready: 'File siap diunduh',
    readyCount: (count: number) => `${count} file siap diunduh`,
    downloadAll: 'Unduh semua (ZIP)',
    download: 'Unduh hasil',
    before: 'Ukuran awal',
    after: 'Ukuran akhir',
    saved: 'Lebih kecil',
    rebuilt: (app: string) =>
      `Disusun ulang dari PDF. Buka di ${app} dan bandingkan dengan aslinya sebelum dipakai.`,
  },
  errors: {
    inFile: (file: number, message: string) => `File ke-${file}: ${message}`,
    unknown: 'Terjadi kesalahan. Coba lagi.',
    codes: {
      NETWORK_ERROR: () => 'Server tidak dapat dihubungi. Periksa koneksi Anda.',
      UNEXPECTED_RESPONSE: () =>
        'Server memberi jawaban yang tidak dikenali. Coba lagi sebentar lagi.',
      INVALID_LOGIN: () => 'Nama akun atau password salah.',
      NOT_SIGNED_IN: () => 'Sesi sudah berakhir. Masuk lagi untuk melanjutkan.',
      FORBIDDEN: () => 'Akun ini hanya boleh melihat, tidak boleh mengubah.',
      TOO_MANY_ATTEMPTS: () => 'Terlalu banyak percobaan masuk. Tunggu lima menit lalu coba lagi.',
      WRONG_PASSWORD: () => 'Password yang sekarang salah.',
      WEAK_PASSWORD: () => 'Password baru harus 12 sampai 200 karakter.',
      ABORTED: () => 'Unggahan dibatalkan.',
      NOT_FOUND: () => 'Halaman atau data yang diminta tidak ditemukan.',
      METHOD_NOT_ALLOWED: () => 'Permintaan ini tidak didukung.',
      INVALID_REQUEST: () => 'Permintaan tidak dapat dibaca. Muat ulang halaman.',
      JOB_EXPIRED: () => 'Masa simpan file sudah habis. Unggah ulang untuk memulai lagi.',
      JOB_CANCELLED: () => 'Pekerjaan ini sudah dibatalkan.',
      JOB_LOCKED: () => 'Dokumen sedang diproses. Tunggu sampai selesai.',
      FILE_TOO_LARGE: (p: ErrorParams) => `Ukuran file melebihi batas ${limitMb(p)} MB.`,
      JOB_TOO_LARGE: (p: ErrorParams) => `Total ukuran file melebihi batas ${limitMb(p)} MB.`,
      TOO_MANY_FILES: (p: ErrorParams) => `Tool ini menerima paling banyak ${p.limit} file.`,
      EMPTY_FILE: () => 'File ini kosong.',
      UNSUPPORTED_FILE: () => 'Jenis file ini tidak didukung oleh tool ini.',
      FILE_MISMATCH: () => 'Isi file tidak sesuai dengan jenis atau ekstensinya.',
      CORRUPT_FILE: () => 'File rusak atau strukturnya tidak dapat dibaca.',
      INVALID_OPTIONS: () => 'Pilihan ini tidak bisa diproses. Periksa lagi isiannya.',
      NOT_ENOUGH_FILES: (p: ErrorParams) => `Unggah minimal ${p.limit} file dulu.`,
      PASSWORD_PROTECTED: () =>
        'File ini terkunci password atau dibatasi pemiliknya. Untuk PDF, pakai tool Buka Kunci PDF dulu, lalu unggah hasilnya.',
      NOT_ENCRYPTED: () => 'PDF ini tidak dikunci, jadi bisa langsung dipakai.',
      WRONG_DOCUMENT_PASSWORD: () => 'Password-nya salah. Periksa lagi lalu coba ulang.',
      INVALID_DOCUMENT_PASSWORD: () =>
        'Password harus minimal 4 karakter dan tidak terlalu panjang.',
      BEYOND_REPAIR: () =>
        'Isi PDF ini tidak bisa diselamatkan. Coba unduh ulang atau minta salinan baru dari pengirimnya.',
      TOO_MANY_PAGES: (p: ErrorParams) =>
        `Jumlah halaman melebihi batas ${p.limit} halaman per proses.`,
      PAGE_OUT_OF_RANGE: (p: ErrorParams) =>
        `Dokumen ini hanya punya ${p.limit} halaman. Periksa lagi rentangnya.`,
      TOO_MANY_OUTPUTS: (p: ErrorParams) =>
        `Pembagian ini menghasilkan lebih dari ${p.limit} file. Perbesar kelompoknya.`,
      OUTPUT_TOO_LARGE: () => 'Ukuran hasil melebihi batas server.',
      NOT_SMALLER: () =>
        'File ini tidak bisa diperkecil lagi dengan preset ini. File asli tidak berubah.',
      NEEDS_OCR: () =>
        'Dokumen ini berisi gambar hasil scan tanpa teks, jadi belum bisa diubah menjadi dokumen editable. Teksnya harus dikenali dulu dengan OCR.',
      NO_TABLES: () =>
        'Tidak ada tabel yang terdeteksi di dokumen ini, jadi tidak ada yang bisa dipindahkan ke Excel.',
      ALREADY_HAS_TEXT: () =>
        'Dokumen ini sudah punya teks yang bisa dicari, jadi tidak perlu OCR.',
      NO_TEXT_FOUND: () =>
        'Tidak ada teks yang terbaca. Halamannya mungkin kosong, terlalu buram, atau berupa tulisan tangan.',
      LANGUAGE_UNAVAILABLE: () => 'Bahasa ini tidak tersedia di server. Pilih bahasa lain.',
      UNSUPPORTED_TEXT: () =>
        'Ada karakter yang belum didukung font editor. Hapus lalu simpan lagi.',
      IMAGE_TOO_LARGE: () =>
        'Ukuran gambar terlalu besar untuk diolah. Pakai resolusi yang lebih rendah.',
      PROCESSING_TIMEOUT: () =>
        'Dokumen ini terlalu lama diproses. Coba dengan file yang lebih kecil.',
      PROCESSING_FAILED: () => 'Dokumen ini tidak berhasil diproses.',
      UPLOAD_TIMEOUT: () => 'Unggahan terlalu lama. Periksa koneksi lalu coba lagi.',
      RATE_LIMITED: () =>
        'Terlalu banyak permintaan dalam waktu singkat. Tunggu sebentar lalu coba lagi.',
      TOO_MANY_ACTIVE: (p: ErrorParams) =>
        `Masih ada ${p.limit} dokumen yang sedang diproses. Tunggu salah satunya selesai.`,
      STORAGE_FULL: () => 'Penyimpanan server sedang penuh. Coba lagi beberapa menit lagi.',
      TOO_COMPLEX: () =>
        'Dokumen ini butuh memori lebih besar dari yang diizinkan. Coba bagi menjadi beberapa bagian.',
      SERVER_BUSY: () => 'Server sedang sibuk. Coba lagi sebentar lagi.',
      SERVICE_UNAVAILABLE: () => 'Layanan sedang tidak tersedia. Coba lagi sebentar lagi.',
      INTERNAL_ERROR: () => 'Terjadi kesalahan pada server. Coba lagi sebentar lagi.',
    },
  },
};

export type Dictionary = typeof id;
