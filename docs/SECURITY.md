# Security

This page describes the limits that protect the server, the findings of the audit on 24 December 2026, and what still has to be checked. Passing tests reduce risk; they do not prove that the application is safe.

## Limits

| Setting | Default | Protects against |
|---|---|---|
| `REQUESTS_PER_MINUTE` | 300 | One visitor flooding the API |
| `UPLOAD_QUOTA_MB` | 1000 per 30 minutes | One visitor filling the disk |
| `MAX_ACTIVE_JOBS_PER_CLIENT` | 3 | One visitor occupying the queue |
| `MAX_QUEUED_JOBS` | 200 | An endless queue |
| `MIN_FREE_DISK_MB` | 2048 | A full disk taking the database down |
| `ENGINE_MEMORY_MB` | 1024 | A document that expands in memory |
| `ASSISTANT_DAILY_LIMIT` | 150 | Visitors using up the AI allowance |
| `PROCESS_TIMEOUT_SECS`, `OCR_TIMEOUT_SECS` | 120, 600 | Documents that never finish |

Fixed limits per visitor: 60 new jobs, 60 process requests, and 200 uploads per 10 minutes; 30 sign-in requests per 5 minutes; 20 AI questions per 12 hours; half of `MAX_CONCURRENT_UPLOADS` at the same time. A refused request returns `429`, with `Retry-After` when the waiting time is known.

- **Visitors are recognized by IP address**, or by /64 network for IPv6. Addresses are only kept in memory and never logged or stored. People behind one shared address share the limits. The counters start over when the API restarts, and each API process counts separately.
- **`TRUSTED_PROXIES` must match the reverse proxy.** `X-Forwarded-For` is ignored from any other address. If a proxy is missing from the list, all visitors count as one.
- **Memory** is checked every 200 ms for each engine process, and the process is stopped when it is over the limit. Fast growth can exceed the limit briefly: the highest value measured was 1.4 GB at a limit of 1 GB. On Linux, a kernel limit 25% above the setting also applies, core dumps are disabled, and engines run at a lower priority.
- **AI chat** is off unless a Cloudflare token is set. Only the question, up to two earlier messages, and general facts about the site are sent, never documents or addresses. Chats are not logged or stored here. Answers are shown as plain text, and the assistant has no access to files or the database.
- **Plan memory** for `WORKER_CONCURRENCY` × `ENGINE_MEMORY_MB`, and multiply by `OCR_PARALLEL_PAGES` when OCR is used heavily.

## Findings

| # | Severity | Finding | Evidence | Status |
|---|---|---|---|---|
| 1 | Critical | A small PDF could use up all server memory | A 3.7 MB file made the engine request 17 GB and run for 120 seconds. Now stopped after 2 seconds at about 1.1 GB. | Fixed |
| 2 | High | No limits per visitor | 150 of 150 jobs created in 1.7 seconds. Now 60. | Fixed |
| 3 | High | One visitor could block every upload | 8 stalled connections made all other uploads fail with `503`. Other visitors can now upload. | Fixed |
| 4 | High | Uploads were accepted until the disk was full | No check existed. New work is now refused with `STORAGE_FULL`; existing files stay available. | Fixed |
| 5 | Medium | Anyone who knew an admin name could lock that account | 10 wrong passwords blocked the name for everyone. Attempts now count per address, with a limit of 200 per name in 5 minutes for spread-out guessing. | Fixed |
| 6 | Medium | One visitor could fill the queue | No limit on unfinished documents. | Fixed |
| 7 | Medium | Stalled requests were never closed | An unfinished JSON body stayed open. Now closed after 60 seconds. | Fixed |
| 8 | Medium | Web pages had no Content-Security-Policy | A strict policy is defined in `frontend/security.ts` and tested with `vite preview`. | Fixed: the production Nginx sends the same policy |
| 9 | Low | `chrono` and `ttf-parser` are no longer maintained | RUSTSEC-2026-0543 and RUSTSEC-2026-0192. No vulnerability is known. | Accepted, watch for replacements |
| 10 | Low | Spread-out guessing can still lock an admin name for 5 minutes | Needs at least 20 addresses. | Accepted |

`cargo audit` and `npm audit` reported no known vulnerabilities.

## Checked without findings

- **Job access:** 256-bit tokens, stored as hashes. A wrong token, another job's file, and a missing job all look the same.
- **Files:** names from users are never used as paths. Links that leave the job folder are refused, and cleanup does not follow them. Files are outside the web root.
- **Uploads:** size, count, total, extension, MIME type, and content are checked while or right after receiving.
- **Commands:** engines receive an argument list without a shell and an empty environment.
- **PDF passwords:** kept in the job folder only while the document is processed, and deleted when the task ends, successful or not. They are passed to qpdf through an argument file, so they do not show up in the process list. They are not stored in the database, logs, or backups.
- **Office documents:** macros are disabled. Linked images on the web or on the server's disk are not loaded.
- **Sessions:** Argon2id passwords, `HttpOnly` and `SameSite=Strict` cookies, `Secure` in production, and an exact CORS list.
- **Errors and logs:** responses contain a code and a request ID. The logs of the abuse and load tests contained no addresses, tokens, or file names.
- **Expiry:** access ends on time even during a download, and cleanup survives restarts, failed deletions, and simultaneous workers.
- **Load:** 20 simultaneous visitors with 2 worker slots all received correct results. The longest wait was 62 seconds; the median status response took 17 ms.

## Still open

- **Outgoing connections:** the API container can reach the internet for the AI chat. Documents are opened in the worker, which cannot, but both share the document volume.
- **Isolation:** engines run in a container without internet access, root, or a writable system, but as the same user as the worker. A vulnerability in LibreOffice or PDFium could still reach the database and the documents that are stored at that moment.
- **HTTPS and HSTS** have to be set up on each server, see [DEPLOYMENT.md](DEPLOYMENT.md#3-domain-and-https).
- **Distributed attacks** from many addresses need protection in front of the server.
- **Engine updates:** LibreOffice, PDFium, qpdf, and Tesseract have to be updated when security fixes appear.
