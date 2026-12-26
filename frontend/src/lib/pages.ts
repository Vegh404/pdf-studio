/**
 * Judul dan deskripsi untuk mesin pencari dan pratinjau tautan. Dipakai juga saat build, jadi file
 * ini tidak boleh mengimpor apa pun.
 */
interface PageText {
  title: string;
  description: string;
}
export type PageLanguage = 'id' | 'en';

const page = (id: [string, string], en: [string, string]): Record<PageLanguage, PageText> => ({
  id: { title: `${id[0]} | PDF Studio`, description: id[1] },
  en: { title: `${en[0]} | PDF Studio`, description: en[1] },
});

/** Halaman yang tidak ada di sini tidak ditawarkan ke mesin pencari. */
export const PAGES: Record<string, Record<PageLanguage, PageText>> = {
  '/': {
    id: {
      title: 'PDF Studio: Gabung, Kompres, Edit & Ubah PDF Online Gratis',
      description:
        'Gabung, pisah, kompres, edit, dan ubah PDF ke Word, Excel, atau gambar langsung di browser. Gratis, tanpa akun, dan file dihapus otomatis.',
    },
    en: {
      title: 'PDF Studio: Merge, Compress, Edit & Convert PDF Online Free',
      description:
        'Merge, split, compress, edit, and convert PDF to Word, Excel, or images in your browser. Free, no account, and files are deleted automatically.',
    },
  },
  '/tools': page(
    [
      'Semua Tool PDF Online Gratis',
      'Pilih tool untuk menggabung, memisah, mengompres, mengedit, mengonversi, dan mengenali teks PDF. Gratis dan tanpa akun.',
    ],
    [
      'All Free Online PDF Tools',
      'Choose a tool to merge, split, compress, edit, convert, or recognize text in PDF files. Free and without an account.',
    ],
  ),
  '/tools/merge': page(
    [
      'Gabung PDF Online Gratis',
      'Satukan beberapa file PDF menjadi satu dengan urutan pilihan Anda. Gratis, tanpa akun, dan tanpa watermark.',
    ],
    [
      'Merge PDF Online Free',
      'Combine several PDF files into one in the order you choose. Free, no account, and no watermark.',
    ],
  ),
  '/tools/split': page(
    [
      'Pisah PDF Online Gratis',
      'Ambil halaman tertentu atau pecah PDF per halaman, rentang, atau kelompok. Gratis dan tanpa akun.',
    ],
    [
      'Split PDF Online Free',
      'Extract pages or split a PDF by page, range, or group. Free and without an account.',
    ],
  ),
  '/tools/organize': page(
    [
      'Putar, Hapus & Urutkan Halaman PDF',
      'Atur halaman PDF: putar, hapus, gandakan, dan ubah urutannya langsung di browser. Gratis dan tanpa akun.',
    ],
    [
      'Rotate, Delete & Reorder PDF Pages',
      'Organize PDF pages in your browser: rotate, delete, duplicate, and reorder them. Free and without an account.',
    ],
  ),
  '/tools/compress': page(
    [
      'Kompres PDF Online Gratis',
      'Perkecil ukuran PDF supaya mudah dikirim lewat email atau diunggah. Ada tiga tingkat kompresi, gratis dan tanpa akun.',
    ],
    [
      'Compress PDF Online Free',
      'Make PDF files smaller for email or uploads. Three compression levels, free and without an account.',
    ],
  ),
  '/tools/edit': page(
    [
      'Edit PDF Online Gratis',
      'Tambahkan teks, gambar, tanda tangan, stabilo, watermark, dan nomor halaman ke PDF langsung di browser.',
    ],
    [
      'Edit PDF Online Free',
      'Add text, images, signatures, highlights, watermarks, and page numbers to a PDF in your browser.',
    ],
  ),
  '/tools/sign': page(
    [
      'Tanda Tangan PDF Online Gratis',
      'Gambar tanda tangan dengan jari atau mouse, atau pakai gambar, lalu taruh di PDF. Gratis dan tanpa akun.',
    ],
    [
      'Sign PDF Online Free',
      'Draw your signature with a finger or mouse, or use a picture, and place it on a PDF. Free and without an account.',
    ],
  ),
  '/tools/watermark': page(
    [
      'Beri Watermark di PDF Online Gratis',
      'Tambahkan tulisan seperti RAHASIA atau DRAF di setiap halaman PDF, lengkap dengan pratinjau. Gratis dan tanpa akun.',
    ],
    [
      'Add Watermark to PDF Online Free',
      'Put text such as CONFIDENTIAL or DRAFT on every page of a PDF, with a live preview. Free and without an account.',
    ],
  ),
  '/tools/page-numbers': page(
    [
      'Tambah Nomor Halaman PDF Online Gratis',
      'Beri nomor halaman di PDF: pilih posisi, angka awal, dan lewati sampul bila perlu. Gratis dan tanpa akun.',
    ],
    [
      'Add Page Numbers to PDF Online Free',
      'Number the pages of a PDF: choose the position and first number, and skip the cover if needed. Free and without an account.',
    ],
  ),
  '/tools/ocr': page(
    [
      'OCR PDF Online Gratis: Hasil Scan Jadi Teks',
      'Kenali teks di PDF hasil scan supaya bisa dicari dan disalin. Mendukung bahasa Indonesia dan Inggris.',
    ],
    [
      'OCR PDF Online Free: Scans to Searchable Text',
      'Recognize text in scanned PDFs so it can be searched and copied. Supports English and Indonesian.',
    ],
  ),
  '/tools/repair': page(
    [
      'Perbaiki PDF Rusak Online Gratis',
      'Selamatkan isi PDF yang rusak, terpotong, atau tidak bisa dibuka. Gratis, tanpa akun, dan file dihapus otomatis.',
    ],
    [
      'Repair Damaged PDF Online Free',
      'Recover the contents of a PDF that is damaged, cut off, or will not open. Free, no account, and files are deleted automatically.',
    ],
  ),
  '/tools/lock': page(
    [
      'Kunci PDF dengan Password Online Gratis',
      'Pasang password di PDF dengan enkripsi AES-256 supaya tidak semua orang bisa membukanya. Gratis dan tanpa akun.',
    ],
    [
      'Password Protect PDF Online Free',
      'Add a password to a PDF with AES-256 encryption so that not everyone can open it. Free and without an account.',
    ],
  ),
  '/tools/unlock': page(
    [
      'Buka Kunci PDF Online Gratis',
      'Hapus password dari PDF yang password-nya Anda ketahui supaya bisa dibuka langsung. Gratis dan tanpa akun.',
    ],
    [
      'Unlock PDF Online Free',
      'Remove the password from a PDF when you know it, so that it opens right away. Free and without an account.',
    ],
  ),
  '/tools/docx-to-pdf': page(
    [
      'Ubah Word ke PDF Online Gratis',
      'Ubah dokumen Word (DOCX) menjadi PDF langsung di browser. Gratis, tanpa akun, dan tanpa watermark.',
    ],
    [
      'Convert Word to PDF Online Free',
      'Turn Word documents (DOCX) into PDF in your browser. Free, no account, and no watermark.',
    ],
  ),
  '/tools/xlsx-to-pdf': page(
    [
      'Ubah Excel ke PDF Online Gratis',
      'Ubah spreadsheet Excel (XLSX) menjadi PDF langsung di browser. Gratis, tanpa akun, dan tanpa watermark.',
    ],
    [
      'Convert Excel to PDF Online Free',
      'Turn Excel spreadsheets (XLSX) into PDF in your browser. Free, no account, and no watermark.',
    ],
  ),
  '/tools/pptx-to-pdf': page(
    [
      'Ubah PowerPoint ke PDF Online Gratis',
      'Ubah presentasi PowerPoint (PPTX) menjadi PDF langsung di browser. Gratis, tanpa akun, dan tanpa watermark.',
    ],
    [
      'Convert PowerPoint to PDF Online Free',
      'Turn PowerPoint presentations (PPTX) into PDF in your browser. Free, no account, and no watermark.',
    ],
  ),
  '/tools/pdf-to-docx': page(
    [
      'Ubah PDF ke Word Online Gratis',
      'Ubah PDF menjadi dokumen Word (DOCX) yang bisa diedit. Gratis, tanpa akun, dan file dihapus otomatis.',
    ],
    [
      'Convert PDF to Word Online Free',
      'Turn a PDF into an editable Word document (DOCX). Free, no account, and files are deleted automatically.',
    ],
  ),
  '/tools/pdf-to-xlsx': page(
    [
      'Ubah PDF ke Excel Online Gratis',
      'Pindahkan tabel di PDF ke spreadsheet Excel (XLSX). Gratis, tanpa akun, dan file dihapus otomatis.',
    ],
    [
      'Convert PDF to Excel Online Free',
      'Move tables from a PDF into an Excel spreadsheet (XLSX). Free, no account, and files are deleted automatically.',
    ],
  ),
  '/tools/pdf-to-pptx': page(
    [
      'Ubah PDF ke PowerPoint Online Gratis',
      'Ubah PDF menjadi presentasi PowerPoint (PPTX) yang bisa diedit. Gratis dan tanpa akun.',
    ],
    [
      'Convert PDF to PowerPoint Online Free',
      'Turn a PDF into an editable PowerPoint presentation (PPTX). Free and without an account.',
    ],
  ),
  '/tools/image-to-pdf': page(
    [
      'Ubah JPG & PNG ke PDF Online Gratis',
      'Satukan foto atau gambar JPG dan PNG menjadi satu file PDF dengan urutan pilihan Anda. Gratis dan tanpa akun.',
    ],
    [
      'Convert JPG & PNG to PDF Online Free',
      'Combine JPG and PNG photos or images into one PDF in the order you choose. Free and without an account.',
    ],
  ),
  '/tools/pdf-to-image': page(
    [
      'Ubah PDF ke JPG & PNG Online Gratis',
      'Simpan halaman PDF sebagai gambar JPG atau PNG dengan resolusi pilihan Anda. Gratis dan tanpa akun.',
    ],
    [
      'Convert PDF to JPG & PNG Online Free',
      'Save PDF pages as JPG or PNG images at the resolution you choose. Free and without an account.',
    ],
  ),
  '/about': page(
    ['Tentang', 'Cerita di balik PDF Studio, siapa pembuatnya, dan cara menghubunginya.'],
    ['About', 'The story behind PDF Studio, who made it, and how to get in touch.'],
  ),
  '/privacy': page(
    [
      'Privasi dan Penghapusan File',
      'Bagaimana PDF Studio melindungi dokumen Anda dan menghapus file secara otomatis.',
    ],
    [
      'Privacy and File Deletion',
      'How PDF Studio protects your documents and deletes files automatically.',
    ],
  ),
};

/** Alamat tanpa bahasa mengikuti browser; mesin pencari membacanya dalam bahasa Inggris. */
export const pageAddress = (path: string, language: PageLanguage) =>
  language === 'id' ? `${path}?lang=id` : path;
