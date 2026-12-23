# PDF Studio

A self-hosted web app for working with PDF and Office documents. No account is needed, and every file expires 30 minutes after the first upload.

**Status: in development.** Merging, splitting, page organizing, compression, conversion between PDF, Office, and images, a PDF editor, and OCR work. The admin dashboard and production deployment are not available yet. The user interface is available in Indonesian and English.

- Backend: Rust, Axum, SQLx, PostgreSQL
- Document engines: qpdf, PDFium, LibreOffice, Tesseract, lopdf, PDF.js
- Frontend: React, TypeScript, Vite, Tailwind CSS

## Documentation

- [Development guide](docs/DEVELOPMENT.md)
- [Conversion: how it works, limits, and licenses](docs/CONVERSION.md)
- [Editor and OCR: how they work, limits, and licenses](docs/EDITOR_AND_OCR.md)
- [Architecture plan](docs/ARCHITECTURE.md)
