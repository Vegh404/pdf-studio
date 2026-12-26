# Development Guide

## Running on Windows

Run every command from the project folder in PowerShell.

```powershell
# 1. Database (port 5433, separate from any PostgreSQL on port 5432)
.\scripts\db.ps1 start

# 2. API, in the first window
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-api

# 3. Cleanup worker, in a second window
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-cleanup

# 4. Processing worker, in a third window
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-worker

# 5. Frontend, in a fourth window
cd frontend
npm install
npm run dev
```

Open <http://localhost:5173>. The frontend forwards `/api` to `http://127.0.0.1:8080`.

| Address | Content |
|---|---|
| `/api/health` | The API process is alive |
| `/api/health/ready` | API and database are ready; `503` if the database is down |
| `/api/health/cleanup` | Automatic deletion: `up`, `degraded`, or `down` |
| `/api/health/processing` | A processing worker is active; `503` if there is none |
| `/api/tools` | Tools and limits |
| `/api/stats` | Anonymous usage of the last 7 days, refreshed every 30 seconds |
| `/api/openapi.json` | OpenAPI document |

Stop the API and frontend with Ctrl+C, then run `.\scripts\db.ps1 stop`. The database has to be started again after a restart of the computer.

## Uploads and job access

1. `POST /api/jobs` with `{"tool":"merge"}` creates a job. The access token is sent in an `HttpOnly` cookie named `pdf_job` that is valid only for that job. Other clients can send its value as `Authorization: Bearer <token>`.
2. `POST /api/jobs/{id}/files` accepts one file per request in the multipart field `file`. The first accepted file starts the 30-minute retention period.
3. `GET /api/jobs/{id}` returns the status, files, and expiry time. `GET /api/jobs/{id}/download/{file_id}` downloads a file.

File content, extension, and Content-Type must agree. After expiry every job endpoint answers `410`, or `404` once the job has been cleaned up.

## Processing documents

`POST /api/jobs/{id}/process` queues the job and answers `202`. Poll `GET /api/jobs/{id}` until the status is `completed` or `failed`; the reason for a failure is in `job.error`. The `Accept-Language` header decides the language of result file names: `id` gives `gabungan.pdf`, any other language gives `merged.pdf`. Without the header, names are in Indonesian.

| Tool | Example request |
|---|---|
| Merge | `{"tool":"merge","file_ids":["…","…"]}`, listing every file in the wanted order |
| Split | `{"tool":"split","by":{"mode":"every_page"}}` |
| | `{"tool":"split","by":{"mode":"ranges","ranges":[{"from":1,"to":5}]}}`, one file per range |
| | `{"tool":"split","by":{"mode":"extract","ranges":[{"from":1,"to":1}]}}`, combined into one file |
| | `{"tool":"split","by":{"mode":"chunks","size":10}}` |
| Organize pages | `{"tool":"organize","pages":[{"page":3,"rotate":90},{"page":1}]}` |
| Compress | `{"tool":"compress","preset":"balanced"}`; other presets: `light`, `high` |
| Office to PDF | `{"tool":"docx-to-pdf"}`, `{"tool":"xlsx-to-pdf"}`, `{"tool":"pptx-to-pdf"}` |
| PDF to Word or PowerPoint | `{"tool":"pdf-to-docx"}`, `{"tool":"pdf-to-pptx"}` |
| PDF to Excel | `{"tool":"pdf-to-xlsx","numbers":"auto"}`; other number styles: `indonesian`, `english` |
| Images to PDF | `{"tool":"image-to-pdf","file_ids":["…"],"page_size":"fit"}`; other size: `a4` |
| PDF to images | `{"tool":"pdf-to-image","format":"jpeg","dpi":150,"ranges":[]}`; other format: `png`. Empty `ranges` means all pages. |
| Edit | See [EDITOR_AND_OCR.md](EDITOR_AND_OCR.md#request) |
| Sign, watermark, page numbers | Same as edit, with `sign`, `watermark`, or `page-numbers` as the tool |
| OCR | `{"tool":"ocr","languages":["ind","eng"]}` |
| Repair | `{"tool":"repair"}` |
| Lock, unlock | `{"tool":"lock","password":"…"}`, `{"tool":"unlock","password":"…"}` |

- **Documents are only processed while `pdf-studio-worker` is running.** The API never opens document contents. The worker needs qpdf, LibreOffice, PDFium, and Tesseract, located through `QPDF_PATH`, `SOFFICE_PATH`, `PDFIUM_PATH`, `TESSERACT_PATH`, and `TESSDATA_PATH`. It refuses to start if one is missing.
- `SOFFICE_PATH` must point to `soffice.bin`. The `soffice` launcher starts a second process that would survive a cancelled job.
- Every engine runs as a child process with a time, memory, and disk limit. See [SECURITY.md](SECURITY.md). Cancelling a job kills it immediately.
- Results are opened again and checked before they can be downloaded.
- Processing again replaces the previous results without extending the retention period.
- Runs that produce more than one file also offer a ZIP. The limit is 500 files per run.
- Encrypted PDFs are refused by every tool except unlock, including those that only have owner restrictions.
- Bookmarks and document metadata are not kept when merging, splitting, or deleting pages.
- Compression only touches 8-bit RGB and grayscale images. If the result is not smaller, the job fails with `NOT_SMALLER`.

Details and limits are described in [CONVERSION.md](CONVERSION.md), [EDITOR_AND_OCR.md](EDITOR_AND_OCR.md), and [REPAIR_AND_PASSWORDS.md](REPAIR_AND_PASSWORDS.md).

## Admin dashboard

Create an account, then sign in at <http://localhost:5173/admin>:

```powershell
. .\scripts\env.ps1
cd backend
cargo run -p pdf-studio-api -- create-admin <name>
```

The password is shown once. See [ADMIN_AND_PWA.md](ADMIN_AND_PWA.md).

## Interface languages

The interface is in Indonesian and English. It starts in Indonesian when the browser language is Indonesian and in English otherwise; the header switch overrides this and is remembered in the browser.

- Interface text lives in `frontend/src/lib/i18n/id.ts` and `en.ts`, and in the `admin` folder next to them for the dashboard. `id.ts` defines the shape, so a key missing from `en.ts` fails the type check.
- Tool names and descriptions are defined in both languages in `backend/crates/core/src/processing.rs` and served by `GET /api/tools`.
- Errors are translated from their `code` and `params`. A new error code in `core/src/errors.rs` also needs an entry in both dictionaries; until then users see a general message. The `message` field in API responses is always in Indonesian.
- Text kept in component state is stored as a `Message` function rather than a string, so it changes with the language.

## Automatic deletion

The API closes access on time, but **files are only removed from disk while `pdf-studio-cleanup` is running**. This worker checks the database every `CLEANUP_INTERVAL_SECS` and immediately at startup.

- More than one worker may run. If one dies during a deletion, the job is taken over after 5 minutes.
- Failed deletions are retried after 30 seconds, then with a growing delay of up to 15 minutes.
- A job whose document is still being processed is deleted after the process stops or its lease runs out.
- A job is marked `cleaned` only after its folder is confirmed to be gone. What remains is an anonymous record, kept for 30 days.
- Job folders without an active record are deleted once they are 60 minutes old.
- The file `.pdf-studio-storage` marks the correct root. Without it the worker refuses to run, so a detached volume is not mistaken for a clean one.

For monitoring, watch `/api/health/cleanup` (`503` when there is a problem) and log entries with an `alert` field.

## Configuration

Settings are read from `.env` in the project folder. See `.env.example`. The API refuses to start if a value is invalid and lists all problems at once, without printing the values.

Migrations run at startup when `RUN_MIGRATIONS=true`. To run them separately: `cargo run -p pdf-studio-api -- migrate`.

## Checks

```powershell
cd backend
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked      # needs the database and all four engines

cd ..\frontend
npm run format:check
npm run lint
npm run test
npm run build
```

`npm run preview` serves the production build at <http://localhost:4173> with the security headers from `frontend/security.ts`. Check new pages there, because the development server does not send them.

Each backend test creates its own temporary database, so development data is not touched.

GitHub Actions repeats these checks on Linux with the engines of the production image, then installs the application with Docker Compose and tests it.

On Windows, keep `STORAGE_ROOT` short. LibreOffice creates deeply nested files in its profile and fails when a path exceeds 260 characters.

## Docker

```sh
docker compose -f compose.dev.yaml up --build
```

Set `POSTGRES_PASSWORD` in `.env` first. This Compose file **has never been run**, because the development computer has no Docker. For production, see [DEPLOYMENT.md](DEPLOYMENT.md).

## Tool location

Rust, MinGW, qpdf, LibreOffice, PDFium, Tesseract, the npm cache, and the development PostgreSQL data live in `D:\Software\tools`. If they are moved, set the environment variable `PDF_STUDIO_TOOLS` to the new location and update the engine paths in `.env`.

- LibreOffice: `msiexec /a <file>.msi /qn TARGETDIR=<folder>` unpacks the official MSI without installing it.
- PDFium: prebuilt libraries from [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), release `chromium/8206`.
- Tesseract: the official Windows installer can be unpacked with 7-Zip. The language files `eng` and `ind` come from [tessdata_fast](https://github.com/tesseract-ocr/tessdata_fast); `osd` is needed to recognize turned pages.

Compare the checksum of every download with the published one.
