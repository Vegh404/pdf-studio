# Panduan Development

## Menjalankan di Windows

Semua perintah dimulai dari folder proyek di PowerShell.

```powershell
# 1. Database (port 5433, terpisah dari PostgreSQL di port 5432)
.\scripts\db.ps1 start

# 2. API, di jendela pertama
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-api

# 3. Worker cleanup, di jendela kedua
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-cleanup

# 4. Worker pemroses dokumen, di jendela ketiga
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-worker

# 5. Frontend, di jendela keempat
cd frontend
npm install
npm run dev
```

Buka <http://localhost:5173>. Frontend meneruskan `/api` ke `http://127.0.0.1:8080`.

| Alamat | Isi |
|---|---|
| `/api/health` | Proses API hidup |
| `/api/health/ready` | API dan database siap; `503` jika database mati |
| `/api/health/cleanup` | Penghapusan otomatis: `up`, `degraded`, atau `down` |
| `/api/health/processing` | Ada worker pemroses yang aktif; `503` jika tidak ada |
| `/api/tools` | Daftar tool dan batas |
| `/api/openapi.json` | Dokumentasi OpenAPI |

Hentikan API dan frontend dengan Ctrl+C, lalu `.\scripts\db.ps1 stop`. Database perlu dijalankan lagi setelah komputer restart.

## Upload dan akses job

1. `POST /api/jobs` dengan `{"tool":"merge"}` membuat job. Token akses dikirim lewat cookie `pdf_job` yang `HttpOnly` dan hanya berlaku untuk job itu. Klien non-browser dapat mengirim nilainya sebagai `Authorization: Bearer <token>`.
2. `POST /api/jobs/{id}/files` menerima satu file per request dalam field multipart `file`. File pertama yang diterima memulai masa simpan 30 menit.
3. `GET /api/jobs/{id}` mengembalikan status, daftar file, dan waktu kedaluwarsa. `GET /api/jobs/{id}/download/{file_id}` mengunduh file.

Isi file, ekstensi, dan Content-Type harus cocok. Setelah masa simpan habis, semua endpoint job menjawab `410`, atau `404` begitu job selesai dibersihkan.

## Memproses dokumen

`POST /api/jobs/{id}/process` memasukkan job ke antrean dan menjawab `202`. Pantau `GET /api/jobs/{id}` sampai statusnya `completed` atau `failed`; alasan gagal ada di `job.error`.

| Tool | Contoh isi request |
|---|---|
| Gabung | `{"tool":"merge","file_ids":["…","…"]}`, berisi semua file dalam urutan yang diinginkan |
| Pisah | `{"tool":"split","by":{"mode":"every_page"}}` |
| | `{"tool":"split","by":{"mode":"ranges","ranges":[{"from":1,"to":5}]}}`, satu file per rentang |
| | `{"tool":"split","by":{"mode":"extract","ranges":[{"from":1,"to":1}]}}`, digabung menjadi satu file |
| | `{"tool":"split","by":{"mode":"chunks","size":10}}` |
| Atur halaman | `{"tool":"organize","pages":[{"page":3,"rotate":90},{"page":1}]}` |
| Kompres | `{"tool":"compress","preset":"balanced"}`; preset lain: `light`, `high` |

- **Dokumen hanya diproses jika `pdf-studio-worker` berjalan.** API tidak pernah membuka isi dokumen. Worker membutuhkan [qpdf](https://qpdf.sourceforge.io); lokasinya diatur lewat `QPDF_PATH`.
- Setiap engine berjalan sebagai proses anak dengan batas waktu dan ruang disk. Pembatalan job langsung mematikannya.
- Hasil dibuka ulang dan jumlah halamannya dicocokkan sebelum bisa diunduh.
- Memproses ulang mengganti hasil sebelumnya, tanpa memperpanjang masa simpan.
- Hasil pisah yang lebih dari satu file juga tersedia sebagai ZIP. Batasnya 500 file per proses.
- PDF yang dienkripsi ditolak, termasuk yang hanya dibatasi izinnya oleh pemilik.
- Bookmark dan metadata dokumen tidak ikut ke hasil gabung, pisah, atau dokumen yang halamannya dihapus.
- Kompresi hanya mengolah gambar RGB dan abu-abu 8-bit. Jika hasilnya tidak lebih kecil, proses dinyatakan gagal dengan kode `NOT_SMALLER`.

## Penghapusan otomatis

API menutup akses tepat waktu, tetapi **file hanya terhapus dari disk jika `pdf-studio-cleanup` berjalan**. Worker ini memeriksa database setiap `CLEANUP_INTERVAL_SECS` dan langsung saat dinyalakan.

- Boleh ada lebih dari satu worker. Jika satu mati di tengah penghapusan, job itu diambil alih setelah 5 menit.
- Penghapusan yang gagal dicoba lagi setelah 30 detik, lalu dengan jeda yang bertambah sampai 15 menit.
- Job yang dokumennya masih diproses baru dihapus setelah prosesnya berhenti atau lease-nya habis.
- Job baru ditandai `cleaned` setelah foldernya dipastikan hilang. Yang tersisa hanya catatan anonim selama 30 hari.
- Folder job tanpa catatan aktif dihapus setelah berumur 60 menit.
- File `.pdf-studio-storage` menandai root yang benar. Tanpa file itu, worker menolak bekerja supaya volume yang lepas tidak dikira sudah bersih.

Untuk monitoring, pantau `/api/health/cleanup` (`503` jika bermasalah) dan log yang memiliki field `alert`.

## Konfigurasi

Konfigurasi dibaca dari `.env` di folder proyek. Contohnya ada di `.env.example`. API menolak berjalan jika ada nilai yang salah dan menyebutkan semua masalah sekaligus, tanpa menampilkan isi nilainya.

Migration berjalan saat startup jika `RUN_MIGRATIONS=true`. Untuk menjalankannya terpisah: `cargo run -p pdf-studio-api -- migrate`.

## Pemeriksaan

```powershell
cd backend
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked      # database harus berjalan dan qpdf tersedia

cd ..\frontend
npm run format:check
npm run lint
npm run test
npm run build
```

Test backend membuat database sementara sendiri untuk setiap test, jadi data development tidak tersentuh.

## Docker

```sh
docker compose -f compose.dev.yaml up --build
```

Isi `POSTGRES_PASSWORD` di `.env` terlebih dahulu. File Compose ini **belum pernah dijalankan**, karena komputer development tidak memiliki Docker.

## Lokasi tool

Rust, MinGW, qpdf, cache npm, dan data PostgreSQL development berada di `D:\Software\tools`. Jika dipindahkan, isi environment variable `PDF_STUDIO_TOOLS` dengan lokasi barunya.
