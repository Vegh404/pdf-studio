# PDF Studio

Aplikasi web untuk mengolah PDF dan dokumen Office, dirancang untuk di-host sendiri dan dipakai tanpa akun. Setiap file kedaluwarsa 30 menit setelah unggahan pertama.

**Status: dalam pengembangan.** Gabung, pisah, atur halaman, dan kompres PDF sudah berfungsi. Konversi Office dan gambar, editor, serta OCR belum tersedia.

- Backend: Rust, Axum, SQLx, PostgreSQL
- Engine PDF: qpdf, lopdf, PDF.js
- Frontend: React, TypeScript, Vite, Tailwind CSS

## Dokumentasi

- [Panduan development](docs/PENGEMBANGAN.md)
- [Rencana arsitektur](docs/RENCANA_ARSITEKTUR.md)
