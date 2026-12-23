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

# 3. Frontend, di jendela kedua
cd frontend
npm install
npm run dev
```

Buka <http://localhost:5173>. Frontend meneruskan `/api` ke `http://127.0.0.1:8080`.

| Alamat | Isi |
|---|---|
| `/api/health` | Proses API hidup |
| `/api/health/ready` | API dan database siap; `503` jika database mati |
| `/api/tools` | Daftar tool dan batas |
| `/api/openapi.json` | Dokumentasi OpenAPI |

Hentikan API dan frontend dengan Ctrl+C, lalu `.\scripts\db.ps1 stop`. Database perlu dijalankan lagi setelah komputer restart.

## Upload dan akses job

1. `POST /api/jobs` dengan `{"tool":"merge"}` membuat job. Token akses dikirim lewat cookie `pdf_job` yang `HttpOnly` dan hanya berlaku untuk job itu. Klien non-browser dapat mengirim nilainya sebagai `Authorization: Bearer <token>`.
2. `POST /api/jobs/{id}/files` menerima satu file per request dalam field multipart `file`. File pertama yang diterima memulai masa simpan 30 menit.
3. `GET /api/jobs/{id}` mengembalikan status, daftar file, dan waktu kedaluwarsa. `GET /api/jobs/{id}/download/{file_id}` mengunduh file.

Isi file, ekstensi, dan Content-Type harus cocok. Setelah masa simpan habis, semua endpoint job menjawab `410`. **Penghapusan fisik otomatis belum ada**, jadi file job yang kedaluwarsa atau dibatalkan masih tersisa di `STORAGE_ROOT`.

## Konfigurasi

Konfigurasi dibaca dari `.env` di folder proyek. Contohnya ada di `.env.example`. API menolak berjalan jika ada nilai yang salah dan menyebutkan semua masalah sekaligus, tanpa menampilkan isi nilainya.

Migration berjalan saat startup jika `RUN_MIGRATIONS=true`. Untuk menjalankannya terpisah: `cargo run -p pdf-studio-api -- migrate`.

## Pemeriksaan

```powershell
cd backend
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked      # database harus berjalan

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

Rust, MinGW, cache npm, dan data PostgreSQL development berada di `D:\Software\tools`. Jika dipindahkan, isi environment variable `PDF_STUDIO_TOOLS` dengan lokasi barunya.
