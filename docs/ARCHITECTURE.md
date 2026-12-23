# PDF Studio: Architecture Plan

Status: **approved on 23 December 2026**.

## 1. Starting point

A new project with no earlier code.

## 2. Development environment

Development runs natively on Windows. Rust uses the `x86_64-pc-windows-gnu` toolchain with portable MinGW-w64, so Visual Studio Build Tools are not needed. PostgreSQL 17 runs as a separate instance on port 5433. qpdf, LibreOffice, PDFium, and Tesseract are unpacked without an installer.

Process limits on Windows differ from Linux, so the final sandbox and Docker tests have to run on Linux.

## 3. Architecture

```mermaid
flowchart LR
  B[Browser / PWA] -->|HTTPS| N[Nginx]
  N --> F[Static frontend]
  N --> A[rust-api]
  A --> P[(PostgreSQL: metadata and queue)]
  A --> S[(Private storage per job)]
  W[processing-worker] --> P
  W --> S
  W --> E[Restricted engine processes]
  C[cleanup-worker] --> P
  C --> S
```

- **rust-api:** accepts uploads, checks access, and serves downloads. It does not parse documents in depth.
- **processing-worker:** the only component that opens documents. All work, including PDFium and lopdf, runs in a child process so it can be limited and stopped.
- **cleanup-worker:** runs on its own and keeps deleting files even when the API is down.
- **Queue:** a PostgreSQL table with `FOR UPDATE SKIP LOCKED`, so Redis is not needed.

`processing-worker` is a separate service so that a crash or vulnerability in an engine does not take the API down with it.

## 4. Folder structure

```text
pdf-studio/
├─ backend/
│  ├─ Cargo.toml              workspace
│  ├─ migrations/
│  └─ crates/
│     ├─ core/                config, database, errors, models, repositories,
│     │                       services, storage, auth, telemetry
│     ├─ api/                 handlers, middleware, admin, OpenAPI
│     ├─ worker/              queue, engine adapters, document rebuilding,
│     │                       output verification, test fixtures
│     └─ cleanup/             expiry, deletion, retries, orphan sweep
├─ frontend/src/              app, components, features, lib, pages
├─ deploy/                    Dockerfiles, Compose, Nginx, scripts
└─ docs/
```

## 5. Dependencies

Licenses were checked on crates.io and npm on 23 December 2026. Exact versions are in `Cargo.lock` and `package-lock.json`. Releases must be at least two weeks old, except for security fixes.

**Rust** (minimum 1.94, required by sqlx)

| Crate | License | Purpose |
|---|---|---|
| axum, tokio, tower-http | MIT | HTTP and async runtime |
| fs4 | MIT/Apache-2.0 | Free disk space |
| sysinfo | MIT | Memory use of engine processes |
| rustix (Linux only) | Apache-2.0/MIT | Kernel limits for engine processes |
| sqlx | MIT/Apache-2.0 | PostgreSQL and migrations |
| utoipa | MIT/Apache-2.0 | OpenAPI |
| uuid | Apache-2.0/MIT | Identifiers |
| argon2 | MIT/Apache-2.0 | Admin password hashing |
| lopdf | MIT | PDF structure |
| pdfium-render | MIT/Apache-2.0 | Rendering and text positions |
| image | MIT/Apache-2.0 | Images |
| rust_xlsxwriter | MIT/Apache-2.0 | Writing XLSX |
| ttf-parser, subsetter | MIT/Apache-2.0 | Font metrics and embedding for the editor |
| zip, quick-xml | MIT | Writing and checking DOCX and PPTX |

DOCX and PPTX are written directly as OOXML. The parts that are needed are small, and this avoids depending on an early-stage crate.

**Frontend:** React, Vite, TypeScript 6, Tailwind CSS, lucide-react, pdfjs-dist, @tanstack/react-query, react-router, @dnd-kit, and vitest. The editor draws with SVG and needs no canvas library. Charts are plain SVG, and the service worker is written by hand so that its caching rules stay easy to check. All are MIT, ISC, or Apache-2.0; the fonts use OFL-1.1.

**External engines**

| Engine | Purpose | Notes |
|---|---|---|
| LibreOffice headless | Office to PDF | One profile per document, macros disabled |
| PDFium | Rendering, text and position extraction | Runs in a child process |
| qpdf | Page operations, verification, structure optimization | Apache-2.0 |
| Tesseract | OCR, searchable PDF | Apache-2.0. Initial languages: `ind` and `eng` |

ImageMagick is replaced by the `image` crate and PDFium, which reduces the number of engines that open untrusted files. Ghostscript is avoided because of its AGPL license.

## 6. Database

| Table | Main columns |
|---|---|
| `processing_jobs` | id, access_token_hash, tool_type, status, created_at, **first_upload_at**, **expires_at**, **abandon_at**, started_at, completed_at, cleanup_status, cleanup_attempts, cleanup_next_attempt_at, cleanup_last_error, error_code, error_message, error_params, metadata |
| `job_tasks` | id, job_id, kind, options, language, status, progress, report, attempt, worker_id, lease_until, created_at, finished_at |
| `job_files` | id, job_id, original_name, internal_name, relative_path, mime_type, size_bytes, page_count, sort_order, file_role, status, created_at, expires_at |
| `processing_events` | id, job_id, event_type, message, metadata, created_at |
| `admin_users` | id, username, password_hash, role, is_active, created_at, updated_at, last_login_at |
| `admin_sessions` | id, admin_user_id, token_hash, created_at, expires_at, revoked_at |
| `system_settings` | key, value, updated_at, updated_by |
| `admin_activity_logs` | id, admin_user_id, action, target_type, target_id, metadata, created_at |

**Constraints**

- `first_upload_at` and `expires_at` are either both empty or both set.
- `expires_at <= first_upload_at + 30 minutes`.
- A trigger rejects changes to `expires_at` once it is set.
- `job_files.expires_at` must equal that of the job, enforced by the composite foreign key `(job_id, expires_at)`.
- `UNIQUE (job_id, relative_path)`.

**Indexes**

- `processing_jobs (expires_at)` and `(abandon_at)`, partial, for jobs that are not yet `cleaned`.
- `processing_jobs (status, created_at)` and `(tool_type, created_at)` for the admin area.
- `job_tasks (created_at)`, partial for `queued`, and `(lease_until)`, partial for `running`.
- `job_files (job_id, file_role)` and `processing_events (job_id, created_at)`.

Editor content is written to the job workspace, not to the database. PDF passwords, once supported, will be handled the same way, and the password file will be deleted as soon as the task finishes.

## 7. API

| Method and path | Purpose |
|---|---|
| `GET /api/health`, `/api/health/ready` | Process and dependency status |
| `GET /api/tools` | Tools, limits, and availability |
| `POST /api/jobs` | Create a job and its token |
| `GET /api/jobs/{id}` | Status, progress, `expires_at`, server time |
| `POST /api/jobs/{id}/files` | Upload one file per request |
| `POST /api/jobs/{id}/images` | Upload an image for the editor |
| `GET /api/fonts/{id}` | Font used by the editor |
| `GET /api/jobs/{id}/files` | List files |
| `DELETE /api/jobs/{id}/files/{file_id}` | Delete an input file |
| `POST /api/jobs/{id}/process` | Start processing, with tool options and file order |
| `GET /api/jobs/{id}/download/{file_id}` | Download |
| `DELETE /api/jobs/{id}` | Cancel and delete a job |
| `GET /api/stats` | Anonymous usage of the last 7 days |
| `POST /api/admin/login`, `/logout`, `/password`; `GET /api/admin/me` | Admin session |
| `GET /api/admin/overview`, `/jobs`, `/errors`, `/activity` | Dashboard |
| `GET`, `PUT /api/admin/settings` | Upload limit and retention |

Error format: `{"error":{"code":"TOO_MANY_FILES","message":"...","params":{"limit":20},"request_id":"..."}}`. `params` is present only when the message contains numbers: `limit`, and `file` for the position of the affected file. An expired job returns `410`. A wrong token and a missing job both return `404`, so the existence of a job is not revealed.

**Job status**

```mermaid
stateDiagram-v2
  [*] --> created
  created --> uploading
  uploading --> queued
  queued --> processing
  processing --> completed
  processing --> failed
  completed --> queued: process again
  failed --> queued: retry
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

Processing again does not change `expires_at`.

## 8. Flow and 30-minute retention

1. **Job created.** `expires_at` is still empty. `abandon_at` is set so that a job without uploads is also cleaned up.
2. **First upload accepted.** The file is streamed to a temporary name, checked for size and signature, then renamed. In one transaction `first_upload_at` is set to database time and `expires_at` to 30 minutes later.
3. **Processing.** The worker takes a task with a lease, then checks the integrity, encryption, and page count of each file.
4. **Publishing results.** Output is opened again and verified. With the job row locked, the system then makes sure the job is still `processing` and has not expired before registering files. Unregistered files cannot be downloaded.
5. **Download.** Token, ownership, path, and `now() < expires_at` are checked. Streams still running are cut off at expiry.
6. **Expiry.** Access is refused based on time, not status, so it does not depend on the cleanup worker.
7. **Cleanup.** Runs every minute.

**Avoiding race conditions**

- Cleanup claims a job with `FOR UPDATE SKIP LOCKED` and changes its status, so new tasks and results are refused at once.
- The worker watches status and expiry, then kills the engine process. Cleanup waits until the lease is released or runs out before deleting.
- A job folder is created only once, together with the job. A late writer cannot recreate it.
- Deletion validates the UUID, makes sure the path is inside the storage root, and does not follow symlinks.
- Failures are retried with a growing delay. Repeated failures raise an alert.
- An orphan sweep deletes folders without an active job, for example after a crash.

**After deletion:** the `job_files` rows and token hash are removed. Only anonymous metadata (tool, status, size, duration, error code) remains for 30 days for statistics.

**Nginx:** buffering uploads and downloads to disk is turned off (`proxy_request_buffering off`, `proxy_max_temp_file_size 0`). Otherwise copies of documents could be left outside the job workspace.

## 9. Security

- **Job token:** 256 random bits, stored as SHA-256. Browsers use a cookie with `HttpOnly`, `Secure`, `SameSite=Strict`, and a path limited to that job. API clients can use a Bearer header.
- **Admin:** Argon2id, server-side sessions, limited login attempts, no default account. Accounts are created with a CLI command. See [ADMIN_AND_PWA.md](ADMIN_AND_PWA.md).
- **Uploads:** size limit while streaming, limits on file count and job total, magic bytes, OOXML structure checks, zip bomb protection, page and pixel limits. Uploads are refused when the disk is nearly full.
- **Engine processes:** arguments as an array, empty environment, and limits on time, disk, and memory. Planned: a separate non-root user without network access.
- **Worker container (planned):** read-only filesystem, no capabilities, and no internet access, so external links in documents cannot be fetched.
- **Rate limits:** per IP for all requests, creating jobs, uploading, processing, and login. The original IP is only accepted from proxies in `TRUSTED_PROXIES`. See [SECURITY.md](SECURITY.md).
- **Logs:** no document contents, file names, tokens, or passwords.

## 10. VPS deployment

Services: `nginx`, `frontend` (static build), `rust-api`, `processing-worker`, `cleanup-worker`, `postgres`.

- Only ports 80 and 443 are open. PostgreSQL and the workers are on an internal network.
- HTTPS uses Let's Encrypt with automatic renewal.
- The `postgres_data` volume is backed up. The `job_data` volume is separate, never backed up, and not mounted into Nginx.
- Health checks, restart policy, log rotation, resource limits, and an update and rollback guide are provided.
- Initial estimate: 4 vCPU, 8 GB RAM, 80 GB SSD, with 2 documents processed at a time. A load test has to confirm this.

## 11. Test strategy

| Layer | Scope |
|---|---|
| Unit | Page ranges, status transitions, expiry calculation, path validation, layout analysis |
| Integration | API and migrations on separate PostgreSQL test databases |
| Engines | Real fixtures; output is opened again and its pages, text, and structure are checked |
| Retention | Expiry on time, restart during processing, failed deletion, processing and cleanup races |
| Security | Wrong tokens, false MIME types, path traversal, zip bombs, corrupt and encrypted files, external links |
| End-to-end | Playwright with Chromium, desktop and mobile |

Expiry tests use data with times moved into the past instead of waiting 30 minutes. One full 30-minute smoke test runs before a release.

## 12. Roadmap

| Order | Result |
|---|---|
| 1 | Toolchain, backend and frontend skeleton, migrations, health check |
| 2 | Jobs, tokens, upload, storage, download |
| 3 | Proven cleanup and expiry, including restart and race tests |
| 4 | Merge, split, page operations, compression |
| 5 | Office and image conversion |
| 6 | Editor and OCR |
| 7 | Public UI, admin, PWA |
| 8 | Hardening and security audit |
| 9 | VPS deployment |
| 10 | Final audit |

## 13. Technical risks

| Risk | Impact | Handling |
|---|---|---|
| Editable PDF to Office | High | Rebuilt in Rust from PDFium text positions, with limits shown in the UI and results measured with fixtures |
| Docker not tested yet | High | Test on the VPS or a Linux machine before deployment |
| LibreOffice hanging or using too much memory | Medium | Separate profiles, timeout, memory limit, limited parallelism |
| Different fonts on the laptop and the VPS | Medium | Fixed font packages in the image; reference results taken on Linux |
| Compression not reducing size | Medium | Reported as it is and not counted as success |
| OCR accuracy | Medium | Show confidence and warnings |

## 14. Approved decisions

1. The timer starts at `first_upload_at`. Admins can only set retention to 5-30 minutes, and changes apply to new jobs.
2. `processing-worker` is a separate service.
3. qpdf is added; ImageMagick is not used.
4. PDF to Office is rebuilt in Rust, with its limits shown in the UI.
5. Anonymous metadata is kept for 30 days after files are deleted.
6. Development runs natively on Windows; Docker is tested later on Linux.
