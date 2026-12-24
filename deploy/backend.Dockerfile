# Targets: `api` (API and cleanup worker), `worker` (document engines), `test` (checks on Linux).
FROM rust:1.100-trixie AS build
WORKDIR /src
COPY backend/ ./
RUN cargo build --release --locked --workspace --bins

FROM debian:trixie-slim AS base
RUN useradd --uid 10001 --no-create-home --shell /usr/sbin/nologin app \
    && install -d -o app -g app -m 0700 /data/jobs

FROM base AS api
COPY --from=build /src/target/release/pdf-studio-api /src/target/release/pdf-studio-cleanup /usr/local/bin/
USER app
ENTRYPOINT ["pdf-studio-api"]

FROM base AS engines
# The fonts match the metrics of Arial, Times New Roman, Courier New, Calibri, and Cambria.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl qpdf \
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

FROM engines AS worker
COPY --from=build /src/target/release/pdf-studio-worker /usr/local/bin/
USER app
ENTRYPOINT ["pdf-studio-worker"]

# Runs the test suite against the same engine versions as production.
FROM engines AS test
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev
COPY --from=build /usr/local/rustup /usr/local/rustup
COPY --from=build /usr/local/cargo /usr/local/cargo
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH \
    QPDF_PATH=/usr/bin/qpdf SOFFICE_PATH=/usr/lib/libreoffice/program/soffice.bin \
    PDFIUM_PATH=/opt/pdfium/lib/libpdfium.so TESSERACT_PATH=/usr/bin/tesseract \
    TESSDATA_PATH=/usr/share/tesseract-ocr/5/tessdata
RUN rustup component add clippy rustfmt
WORKDIR /src
COPY backend/ ./
RUN chown app:app /src && chmod -R a+w /usr/local/cargo
USER app
CMD ["sh", "-c", "cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked"]
