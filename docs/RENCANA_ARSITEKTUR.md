# PDF Studio: Rencana Arsitektur

Status: **disetujui 23 Desember 2026**.

## 1. Kondisi awal

Proyek baru, tanpa kode sebelumnya.

## 2. Lingkungan development

Development berjalan native di Windows. Rust memakai toolchain `x86_64-pc-windows-gnu` dengan MinGW-w64 portable, sehingga Visual Studio Build Tools tidak diperlukan. PostgreSQL 17 berjalan sebagai instance terpisah di port 5433. PDFium, LibreOffice, Tesseract, dan qpdf dipasang saat dibutuhkan.

Pembatasan proses di Windows berbeda dari Linux, jadi uji sandbox final dan uji Docker harus dilakukan di Linux.

## 3. Arsitektur

```mermaid
flowchart LR
  B[Browser / PWA] -->|HTTPS| N[Nginx]
  N --> F[Frontend statis]
  N --> A[rust-api]
  A --> P[(PostgreSQL: metadata dan antrean)]
  A --> S[(Storage privat per job)]
  W[processing-worker] --> P
  W --> S
  W --> E[Proses engine terbatas]
  C[cleanup-worker] --> P
  C --> S
```

- **rust-api:** menerima upload, memeriksa akses, melayani download. Tidak mem-parse dokumen secara mendalam.
- **processing-worker:** satu-satunya komponen yang membuka dokumen. Setiap pekerjaan, termasuk PDFium dan lopdf, berjalan dalam proses anak agar bisa dibatasi dan dihentikan.
- **cleanup-worker:** berjalan mandiri dan tetap menghapus file walaupun API mati.
- **Antrean:** tabel PostgreSQL dengan `FOR UPDATE SKIP LOCKED`, sehingga tidak perlu Redis.

`processing-worker` adalah service tambahan dari daftar di spesifikasi. Alasannya: kerusakan atau celah pada engine tidak ikut menjatuhkan API.

## 4. Struktur folder

```text
pdf-studio/
├─ backend/
│  ├─ Cargo.toml              workspace
│  ├─ migrations/
│  └─ crates/
│     ├─ core/                config, database, errors, models, repositories,
│     │                       services, storage, auth, telemetry
│     ├─ engines/             trait engine dan adapter PDFium, lopdf, qpdf,
│     │                       LibreOffice, Tesseract; penulis DOCX/XLSX/PPTX
│     ├─ api/                 handler, middleware, admin, OpenAPI
│     ├─ worker/              antrean, supervisor proses, verifikasi output
│     └─ cleanup/             expiry, penghapusan, retry, orphan sweep
├─ frontend/src/              app, components, features, lib, pages
├─ fixtures/                  dokumen uji buatan sendiri
├─ deploy/                    Dockerfile, Compose, Nginx, skrip
└─ docs/
```

## 5. Dependency

Versi dan lisensi diperiksa di crates.io dan npm pada 23 Desember 2026.

**Rust** (versi minimum tertinggi datang dari sqlx: Rust 1.94)

| Crate | Versi | Lisensi | Kegunaan |
|---|---|---|---|
| axum | 0.8.9 | MIT | HTTP |
| tokio | 1.55.0 | MIT | Runtime async |
| tower-http | 0.7.1 | MIT | CORS, batas body, header |
| tower_governor | 0.8.0 | MIT/Apache-2.0 | Rate limit |
| sqlx | 0.9.1 | MIT/Apache-2.0 | PostgreSQL dan migration |
| utoipa | 6.0.0 | MIT/Apache-2.0 | OpenAPI |
| validator | 0.21.0 | MIT | Validasi request |
| uuid | 1.30.0 | Apache-2.0/MIT | Identifier |
| argon2 | 0.6.0 | MIT/Apache-2.0 | Hash password admin |
| infer | 0.22.0 | MIT | Magic bytes |
| lopdf | 0.48.0 | MIT | Struktur PDF |
| pdfium-render | 0.9.8 | MIT/Apache-2.0 | Render, posisi teks |
| image | 0.25.10 | MIT/Apache-2.0 | Gambar |
| docx-rs | 0.4.22 | MIT | Menulis DOCX |
| rust_xlsxwriter | 0.107.0 | MIT/Apache-2.0 | Menulis XLSX |
| zip, quick-xml | 9.10.1, 0.43.0 | MIT | ZIP dan OOXML PPTX |
| testcontainers | 0.29.2 | MIT/Apache-2.0 | Uji database, opsional karena butuh Docker |

Serde dan tracing juga dipakai sesuai spesifikasi; versi keduanya belum diperiksa.

`ppt-rs` 0.2.39 (Apache-2.0) tersedia, tetapi masih versi awal. Usulan: menulis PPTX langsung dengan `zip` dan `quick-xml`, lalu membandingkan keduanya saat konversi Office dibangun.

**Frontend:** react 19.3.1, vite 8.4.5, typescript 6.0 (typescript-eslint belum mendukung versi 7), tailwindcss 4.3.5, framer-motion 15.0.3, lucide-react 1.95.0, pdfjs-dist 6.5.438, vite-plugin-pwa 2.0.0, @tanstack/react-query 5.108.9, react-router 8.5.5, zustand 5.1.1, konva 10.14.0 (kanvas editor), @dnd-kit/core 6.3.1, recharts 3.11.3, vitest 5.1.2, @playwright/test 1.66.1. Semuanya MIT, ISC, atau Apache-2.0.

Beberapa paket baru dirilis dalam beberapa hari terakhir (tokio, zip, uuid, quick-xml, pdfium-render, rust_xlsxwriter). Usulan: gunakan rilis yang sudah berumur minimal dua minggu, kecuali untuk perbaikan keamanan, lalu kunci lewat lockfile. Karena itu versi di lockfile bisa sedikit lebih lama daripada tabel di atas. Kompatibilitas antarpaket dibuktikan lewat build.

**Engine eksternal**

| Engine | Kegunaan | Catatan |
|---|---|---|
| LibreOffice headless | Office ke PDF | Profil terpisah per proses, makro dimatikan |
| PDFium | Render, ekstraksi teks dan posisi | Dijalankan dalam proses anak |
| Tesseract | OCR, searchable PDF | Bahasa awal: `ind` dan `eng` |
| qpdf | Password, repair, optimasi struktur | **Tambahan**, lisensi Apache-2.0 |

ImageMagick diganti crate `image` ditambah PDFium, sehingga jumlah engine yang membuka file tidak tepercaya berkurang. Ghostscript dihindari karena lisensinya AGPL.

## 6. Database

| Tabel | Kolom utama |
|---|---|
| `processing_jobs` | id, access_token_hash, tool_type, status, created_at, **first_upload_at**, **expires_at**, **abandon_at**, started_at, completed_at, cleanup_status, cleanup_attempts, cleanup_next_attempt_at, cleanup_last_error, error_code, error_message, metadata |
| `job_tasks` | id, job_id, kind (inspect/process/archive), status, progress, attempt, worker_id, lease_until, created_at, finished_at |
| `job_files` | id, job_id, original_name, internal_name, relative_path, mime_type, size_bytes, page_count, sort_order, file_role, status, created_at, expires_at |
| `processing_events` | id, job_id, event_type, message, metadata, created_at |
| `admin_users` | id, username, password_hash, role, is_active, created_at, updated_at, last_login_at |
| `admin_sessions` | id, admin_user_id, token_hash, created_at, expires_at, revoked_at |
| `system_settings` | key, value, updated_at, updated_by |
| `admin_activity_logs` | id, admin_user_id, action, target_type, target_id, metadata, created_at |

`job_tasks` dan `admin_sessions` adalah tambahan: yang pertama untuk antrean dan lease, yang kedua agar sesi admin bisa dicabut.

**Constraint**

- `first_upload_at` dan `expires_at` harus sama-sama kosong atau sama-sama terisi.
- `expires_at <= first_upload_at + 30 menit`.
- Trigger menolak perubahan `expires_at` yang sudah terisi.
- `job_files.expires_at` harus sama dengan milik job, dijamin foreign key gabungan `(job_id, expires_at)`.
- `UNIQUE (job_id, relative_path)`.

**Index**

- `processing_jobs (expires_at)` dan `(abandon_at)`, parsial untuk job yang belum `cleaned`.
- `processing_jobs (status, created_at)` dan `(tool_type, created_at)` untuk admin.
- `job_tasks (created_at)` parsial untuk status `queued`, dan `(lease_until)` parsial untuk `running`.
- `job_files (job_id, file_role)` dan `processing_events (job_id, created_at)`.

Teks dari editor dan password PDF tidak disimpan di database. Keduanya ditulis ke workspace job; file password dihapus segera setelah task selesai.

## 7. API

| Method dan path | Fungsi |
|---|---|
| `GET /api/health`, `/api/health/ready` | Status proses dan dependency |
| `GET /api/tools` | Daftar tool, batas, dan ketersediaan engine |
| `POST /api/jobs` | Membuat job dan token |
| `GET /api/jobs/{id}` | Status, progress, `expires_at`, waktu server |
| `POST /api/jobs/{id}/files` | Upload satu file per request |
| `GET /api/jobs/{id}/files` | Daftar file |
| `PATCH /api/jobs/{id}/files/order` | Mengubah urutan |
| `DELETE /api/jobs/{id}/files/{file_id}` | Menghapus file input |
| `POST /api/jobs/{id}/process` | Memulai proses |
| `POST /api/jobs/{id}/archive` | Membuat ZIP hasil |
| `GET /api/jobs/{id}/download/{file_id}` | Download |
| `DELETE /api/jobs/{id}` | Membatalkan dan menghapus job |
| `POST /api/admin/auth/login`, `/logout`; `GET /api/admin/auth/me` | Sesi admin |
| `GET /api/admin/overview`, `/stats`, `/jobs`, `/errors`, `/system`, `/activity` | Dashboard |
| `GET`, `PUT /api/admin/settings` | Pengaturan |

Format error: `{"error":{"code":"JOB_EXPIRED","message":"...","request_id":"..."}}`. Job kedaluwarsa menghasilkan `410`. Token salah dan job yang tidak ada sama-sama menghasilkan `404`, agar keberadaan job tidak bocor.

**Status job**

```mermaid
stateDiagram-v2
  [*] --> created
  created --> uploading
  uploading --> queued
  queued --> processing
  processing --> completed
  processing --> failed
  completed --> queued: proses ulang
  failed --> queued: coba lagi
  uploading --> cancelled
  queued --> cancelled
  processing --> cancelled
  created --> expired
  uploading --> expired
  queued --> expired
  processing --> expired
  completed --> expired
  failed --> expired
  expired --> cleaning
  cancelled --> cleaning
  cleaning --> cleaned
```

Proses ulang tidak mengubah `expires_at`.

## 8. Alur dan retensi 30 menit

1. **Job dibuat.** `expires_at` masih kosong. `abandon_at` diisi supaya job tanpa upload tetap dibersihkan.
2. **Upload pertama diterima.** File di-stream ke nama sementara, diperiksa ukuran dan signature-nya, lalu di-rename. Dalam satu transaksi, `first_upload_at` diisi waktu database dan `expires_at` ditambah 30 menit.
3. **Inspeksi.** Worker memeriksa integritas, enkripsi, dan jumlah halaman.
4. **Proses.** Worker mengambil task dengan lease. Timeout engine adalah nilai terkecil antara batas tool dan sisa waktu job.
5. **Publikasi hasil.** Output dibuka ulang dan diverifikasi. Lalu, dengan baris job terkunci, sistem memastikan job masih `processing` dan belum kedaluwarsa sebelum mendaftarkan file. File yang tidak terdaftar tidak bisa diunduh.
6. **Download.** Token, kepemilikan, path, dan `now() < expires_at` diperiksa. Stream yang masih berjalan diputus saat expiry.
7. **Expiry.** Akses ditolak berdasarkan waktu, bukan status, sehingga tidak bergantung pada cleanup worker.
8. **Cleanup.** Berjalan setiap menit.

**Mencegah race condition**

- Cleanup mengklaim job dengan `FOR UPDATE SKIP LOCKED` dan mengubah statusnya, sehingga task baru dan publikasi hasil langsung tertolak.
- Worker memantau status dan expiry, lalu mematikan seluruh pohon proses engine. Cleanup menunggu lease dilepas atau habis sebelum menghapus.
- Folder job hanya dibuat sekali, saat job dibuat. Penulis yang terlambat tidak bisa membuatnya kembali.
- Penghapusan memvalidasi UUID, memastikan path berada di root storage, dan tidak mengikuti symlink.
- Kegagalan dicoba ulang dengan jeda bertambah. Kegagalan berulang tampil sebagai alert di admin.
- Orphan sweep menghapus folder yang tidak punya job aktif, misalnya setelah crash.

**Setelah file terhapus:** baris `job_files` dan hash token dihapus. Yang tersisa hanya metadata anonim (tool, status, ukuran, durasi, kode error) selama 30 hari untuk statistik.

**Nginx:** buffering upload dan download ke disk dimatikan (`proxy_request_buffering off`, `proxy_max_temp_file_size 0`). Jika tidak, salinan dokumen bisa tertinggal di luar workspace job.

## 9. Keamanan

- **Token job:** 256 bit acak, disimpan sebagai SHA-256. Browser memakai cookie `HttpOnly`, `Secure`, `SameSite=Strict` dengan path khusus job tersebut. Klien API dapat memakai header Bearer.
- **Admin:** Argon2id, sesi server-side, pembatasan percobaan login, tanpa akun bawaan. Admin pertama dibuat lewat perintah CLI.
- **Upload:** batas ukuran saat streaming, batas jumlah file dan total job, magic bytes, pemeriksaan struktur OOXML, perlindungan zip bomb, batas halaman dan piksel. Upload ditolak jika disk hampir penuh.
- **Proses engine:** argumen berbentuk array, environment dikosongkan, user non-root terpisah dari worker, batas CPU/memori/jumlah proses, dan timeout.
- **Container worker:** filesystem read-only, tanpa capability, dan tanpa akses internet supaya tautan eksternal dalam dokumen tidak bisa dipanggil.
- **Rate limit:** per IP untuk pembuatan job, upload, proses, dan login. IP asli hanya diterima dari Nginx tepercaya.
- **Log:** tanpa isi dokumen, nama file, token, atau password.

## 10. Deployment VPS

Service: `nginx`, `frontend` (hasil build statis), `rust-api`, `processing-worker`, `cleanup-worker`, `postgres`.

- Hanya port 80 dan 443 yang terbuka. PostgreSQL dan worker berada di jaringan internal.
- HTTPS memakai Let's Encrypt dengan perpanjangan otomatis.
- Volume `postgres_data` dibackup. Volume `job_data` terpisah, tidak pernah dibackup, dan tidak dipasang ke Nginx.
- Tersedia health check, restart policy, rotasi log, batas resource, serta panduan update dan rollback.
- Perkiraan awal: 4 vCPU, RAM 8 GB, SSD 80 GB, dengan 2 proses dokumen bersamaan. Angka ini perlu dikonfirmasi lewat uji beban.

## 11. Strategi pengujian

| Lapisan | Cakupan |
|---|---|
| Unit | Rentang halaman, transisi status, perhitungan expiry, validasi path, koordinat editor |
| Integrasi | API dan migration pada database uji PostgreSQL terpisah |
| Engine | Fixture nyata; output dibuka kembali, lalu jumlah halaman, teks, dan struktur diperiksa |
| Retensi | Expiry tepat waktu, restart di tengah proses, kegagalan hapus, balapan proses dan cleanup |
| Keamanan | Token salah, MIME palsu, path traversal, zip bomb, PDF rusak dan terenkripsi |
| End-to-end | Playwright dengan Chromium, desktop dan mobile |

Pengujian expiry memakai data dengan waktu yang dimundurkan, bukan menunggu 30 menit. Satu smoke test 30 menit penuh dijalankan sebelum rilis.

## 12. Roadmap

| Urutan | Hasil |
|---|---|
| 1 | Toolchain, kerangka backend dan frontend, migration, health check |
| 2 | Job, token, upload, storage, download |
| 3 | Cleanup dan expiry terbukti, termasuk uji restart dan race |
| 4 | Merge, split, operasi halaman, compress |
| 5 | Konversi Office dan gambar |
| 6 | Editor dan OCR |
| 7 | UI publik, admin, PWA |
| 8 | Hardening dan audit keamanan |
| 9 | Deployment VPS |
| 10 | Audit akhir |

## 13. Risiko teknis

| Risiko | Dampak | Penanganan |
|---|---|---|
| PDF ke Office editable | Tinggi | Rekonstruksi di Rust dari posisi teks PDFium. Mulai dari teks dan tabel sederhana, tampilkan peringatan kualitas, dan ukur dengan fixture |
| Docker belum diuji | Tinggi | Uji di VPS atau mesin Linux sebelum deployment |
| LibreOffice macet atau boros memori | Sedang | Profil terpisah, timeout, batas proses paralel |
| Font berbeda antara laptop dan VPS | Sedang | Paket font dikunci di image; hasil acuan diambil dari Linux |
| Kompresi tidak mengecilkan file | Sedang | Laporkan apa adanya; tidak dihitung sebagai sukses |
| Akurasi OCR | Sedang | Tampilkan tingkat keyakinan dan peringatan |

## 14. Keputusan yang disetujui

1. Timer dimulai dari `first_upload_at`; admin hanya dapat mengatur retensi 5-30 menit, dan perubahan berlaku untuk job baru.
2. `processing-worker` menjadi service terpisah.
3. qpdf ditambahkan; ImageMagick tidak dipakai.
4. PDF ke Office direkonstruksi di Rust, dengan keterbatasan ditampilkan di UI.
5. Metadata anonim disimpan 30 hari setelah file dihapus.
6. Development berjalan native di Windows; Docker diuji belakangan di Linux.
