# Repair and passwords

## Repair

Request: `{"tool":"repair"}`

1. qpdf reads the file, rebuilds the cross-reference table if needed, and writes a new document.
2. If qpdf cannot find the document structure, the worker searches the file for objects that are still complete, including those in compressed object streams, and builds a new page list from them. qpdf then rewrites the result.
3. If the new document still has an incomplete trailer, its pages are moved to an empty document.
4. PDFium renders every page to find the ones without visible content. qpdf reports success even when page contents are missing, so these pages are listed in `job.report.empty`.

### Limits

- Only what is still in the file can be recovered. The rest of an interrupted download is gone.
- A page that was blank from the start is also listed as empty.
- A page that is only partly damaged is not reported. If a font was damaged, letters and digits can be missing or show up as different characters, so the interface asks visitors to check names, numbers, and dates.
- Bookmarks, forms, and metadata can be lost in steps 2 and 3.
- Encrypted files are refused. They have to be unlocked first.
- Only PDF files are supported.

## Lock and unlock

Requests: `{"tool":"lock","password":"…"}` and `{"tool":"unlock","password":"…"}`

- Locking uses AES-256. The same password opens the document and changes its permissions. Very old PDF readers do not support this encryption.
- A new password needs at least 4 characters and at most 127 bytes, the limit of the PDF format. Control characters are refused.
- The locked result is only released after checking that it cannot be opened without the password and that all pages are present.
- Unlocking requires a correct password. This also applies to files that open freely but restrict printing or copying: they need the owner password. Nothing is guessed or bypassed.
- After a wrong password, another one can be tried without uploading the file again.

How passwords are stored is described in [SECURITY.md](SECURITY.md#checked-without-findings).

## Errors

| Code | Meaning |
|---|---|
| `BEYOND_REPAIR` | No page with visible content could be recovered |
| `PASSWORD_PROTECTED` | The file has to be unlocked first |
| `NOT_ENCRYPTED` | The file to unlock has no password |
| `WRONG_DOCUMENT_PASSWORD` | The password does not open the file or lift its restrictions |
| `INVALID_DOCUMENT_PASSWORD` | The new password is too short, too long, or contains control characters |

## Tests

`backend/crates/worker/tests/recovery.rs` damages documents in several ways, repairs them, and locks and unlocks documents with the real engines.
