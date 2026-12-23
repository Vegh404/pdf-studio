import type { ErrorParams } from '../api';

const limitMb = ({ limit = 0 }: ErrorParams) => Math.floor(limit / (1024 * 1024));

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
  layout: {
    skip: 'Langsung ke konten',
    nav: 'Utama',
    tools: 'Tools',
    privacy: 'Privasi',
    privacyLong: 'Privasi dan masa simpan file',
    useLight: 'Gunakan tema terang',
    useDark: 'Gunakan tema gelap',
    language: 'Bahasa',
  },
  home: {
    title: 'Semua urusan PDF, beres di satu studio.',
    intro:
      'Gabung, pisah, konversi, dan kompres dokumen langsung dari browser, tanpa membuat akun. Tambahkan teks dan tanda tangan, atau kenali tulisan di hasil scan.',
    cta: 'Lihat daftar tool',
    groupsTitle: 'Yang bisa Anda kerjakan',
    groups: {
      organize: {
        title: 'Atur halaman',
        body: 'Gabungkan beberapa PDF, pisahkan rentang, atau ambil halaman tertentu.',
      },
      convert: {
        title: 'Konversi',
        body: 'Word, Excel, PowerPoint, dan gambar ke PDF, serta arah sebaliknya.',
      },
      optimize: {
        title: 'Optimasi',
        body: 'Perkecil ukuran file dan bandingkan hasilnya sebelum mengunduh.',
      },
      edit: {
        title: 'Edit dan OCR',
        body: 'Tambahkan teks, sorotan, dan tanda tangan, atau jadikan hasil scan bisa dicari.',
      },
    },
    retentionTitle: 'Dokumen Anda hanya singgah 30 menit',
    retentionBody:
      'Setiap file dan hasilnya kedaluwarsa 30 menit setelah unggahan pertama. Waktu itu tidak bertambah walaupun file dibuka atau diunduh.',
    retentionLink: 'Baca aturan privasi',
  },
  notFound: {
    title: 'Halaman tidak ditemukan',
    body: 'Alamatnya mungkin salah ketik atau sudah berubah.',
    back: 'Kembali ke beranda',
  },
  privacy: {
    intro: 'Semua file dan hasilnya dihapus otomatis setelah 30 menit. Begini cara kerjanya.',
    rules: [
      {
        title: 'Dihitung dari unggahan pertama',
        body: 'File asli, hasil, pratinjau, dan ZIP memakai batas waktu yang sama. Membuka atau mengunduh file tidak memperpanjangnya.',
      },
      {
        title: 'Akses ditutup tepat waktu',
        body: 'Begitu 30 menit lewat, file tidak bisa dibuka lagi. Proses terpisah lalu menghapusnya dari penyimpanan, biasanya dalam beberapa menit, dan mencoba lagi jika gagal.',
      },
      {
        title: 'Yang tersisa hanya catatan anonim',
        body: 'Nama file dan kunci akses ikut dihapus. Kami menyimpan jenis tool, jumlah, ukuran, dan waktu proses selama 30 hari untuk statistik.',
      },
      {
        title: 'Hanya pemegang akses yang bisa membuka',
        body: 'Setiap pekerjaan memiliki kunci acak. Admin melihat data operasional, bukan isi dokumen.',
      },
    ],
  },
  tools: {
    title: 'Tools',
    intro: 'Pilih tool, unggah file, lalu unduh hasilnya. Tidak perlu akun.',
    search: 'Cari tool',
    searchHint: 'Cari, misalnya Word',
    loadingList: 'Memuat daftar tool',
    noMatch: (term: string) => `Tidak ada tool yang cocok dengan “${term}”.`,
    all: 'Semua tools',
    uploadOnlyTitle: 'Baru tahap unggah.',
    uploadOnlyBody: 'File bisa diunggah dan diunduh kembali, tetapi belum bisa diproses.',
    status: { upload_only: 'Coba unggah, proses segera hadir', coming_soon: 'Segera hadir' },
    categories: {
      organize: 'Atur halaman',
      convert: 'Konversi',
      optimize: 'Optimasi',
      edit: 'Edit',
      ocr: 'OCR',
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
    locked: 'PDF ini terkunci password. Buka kuncinya dulu, lalu unggah lagi.',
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
    cropAll: 'Terapkan ke semua halaman',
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
        'File ini terkunci password atau dibatasi pemiliknya. Buka kuncinya dulu, lalu unggah lagi.',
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
      SERVER_BUSY: () => 'Server sedang sibuk. Coba lagi sebentar lagi.',
      SERVICE_UNAVAILABLE: () => 'Layanan sedang tidak tersedia. Coba lagi sebentar lagi.',
      INTERNAL_ERROR: () => 'Terjadi kesalahan pada server. Coba lagi sebentar lagi.',
    },
  },
};

export type Dictionary = typeof id;
