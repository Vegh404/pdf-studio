FROM rust:1.100-bookworm
# qpdf, LibreOffice, PDFium, and Tesseract are used by the processing worker. The fonts match the metrics of
# Arial, Times New Roman, Courier New, Calibri, and Cambria.
RUN apt-get update \
    && apt-get install -y --no-install-recommends qpdf \
        libreoffice-writer-nogui libreoffice-calc-nogui libreoffice-impress-nogui \
        tesseract-ocr tesseract-ocr-eng tesseract-ocr-ind tesseract-ocr-osd \
        fonts-liberation fonts-crosextra-carlito fonts-crosextra-caladea \
    && rm -rf /var/lib/apt/lists/*
ARG PDFIUM_SHA256=d9a0530e58ba813240eb699ad47c1c699e4dd6f967941b4a76ca1e9e61f38d89
RUN curl -fsSL -o /tmp/pdfium.tgz \
        https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8206/pdfium-linux-x64.tgz \
    && echo "$PDFIUM_SHA256  /tmp/pdfium.tgz" | sha256sum -c - \
    && mkdir -p /opt/pdfium \
    && tar -xzf /tmp/pdfium.tgz -C /opt/pdfium \
    && rm /tmp/pdfium.tgz
RUN useradd --create-home --uid 10001 app \
    && mkdir -p /app/backend /cache/target /cache/cargo /data/jobs \
    && chown -R app:app /app /cache /data
USER app
WORKDIR /app/backend
ENV CARGO_TARGET_DIR=/cache/target CARGO_HOME=/cache/cargo
CMD ["cargo", "run", "--locked", "-p", "pdf-studio-api"]
