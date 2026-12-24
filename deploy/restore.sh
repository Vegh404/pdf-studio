#!/usr/bin/env bash
# Replaces the database with a backup: deploy/restore.sh <file.dump>
set -euo pipefail
file=$(realpath -- "${1:?Usage: deploy/restore.sh <file.dump>}")
cd "$(dirname "$0")/.."

docker compose exec -T postgres pg_restore --list < "$file" > /dev/null
docker compose stop api cleanup-worker processing-worker
# If anything fails, the database stays as it was.
docker compose exec -T postgres pg_restore -U pdf_studio -d pdf_studio \
  --clean --if-exists --no-owner --single-transaction --exit-on-error < "$file"
docker compose up -d --wait --wait-timeout 180
echo "Restored: $file"
