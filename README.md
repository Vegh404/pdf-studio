# PDF Studio

A self-hosted web app for working with PDF and Office documents. No account is needed, and every file expires 30 minutes after the first upload.

**Live at [pdf-studio.hwasalty.com](https://pdf-studio.hwasalty.com).** Merging, splitting, page organizing, compression, conversion between PDF, Office, and images, a PDF editor, signatures, watermarks, page numbers, OCR, PDF repair, password protection, and the admin dashboard work. It can be installed on a server with Docker Compose. The app can be installed as a PWA. The user interface is available in Indonesian and English, and a small chat helper answers common questions. It can optionally use AI for other questions, through Cloudflare Workers AI.

- Backend: Rust, Axum, SQLx, PostgreSQL
- Document engines: qpdf, PDFium, LibreOffice, Tesseract, lopdf, PDF.js
- Frontend: React, TypeScript, Vite, Tailwind CSS

## Documentation

- [Development guide](docs/DEVELOPMENT.md)
- [Deployment guide](docs/DEPLOYMENT.md)
- [Admin dashboard and offline support](docs/ADMIN_AND_PWA.md)
- [Conversion: how it works, limits, and licenses](docs/CONVERSION.md)
- [Editor and OCR: how they work, limits, and licenses](docs/EDITOR_AND_OCR.md)
- [Repair and passwords: how they work and their limits](docs/REPAIR_AND_PASSWORDS.md)
- [Security: limits, audit findings, and open points](docs/SECURITY.md)
- [Architecture plan](docs/ARCHITECTURE.md)

## Credits

Made by [hwasalty](https://www.instagram.com/hwasalty_), with help from [Claude](https://claude.com), an AI assistant by Anthropic, including debugging and checking for bugs.
