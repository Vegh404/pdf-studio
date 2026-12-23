FROM rust:1.100-bookworm
# qpdf dipakai worker pemroses dokumen.
RUN apt-get update \
    && apt-get install -y --no-install-recommends qpdf \
    && rm -rf /var/lib/apt/lists/*
RUN useradd --create-home --uid 10001 app \
    && mkdir -p /app/backend /cache/target /cache/cargo /data/jobs \
    && chown -R app:app /app /cache /data
USER app
WORKDIR /app/backend
ENV CARGO_TARGET_DIR=/cache/target CARGO_HOME=/cache/cargo
CMD ["cargo", "run", "--locked", "-p", "pdf-studio-api"]
