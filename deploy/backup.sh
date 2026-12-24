#!/usr/bin/env bash
# Backs up the database: accounts, settings, and anonymous statistics. Documents, file names, and sessions
# are left out.
set -euo pipefail
cd "$(dirname "$0")/.."
umask 077

folder=${BACKUP_DIR:-/opt/backups/pdf-studio}
keep_days=${BACKUP_KEEP_DAYS:-14}
mkdir -p "$folder"
target="$folder/pdf-studio-$(date -u +%Y%m%dT%H%M%SZ).dump"
trap 'rm -f "$target.part"' EXIT

docker compose exec -T postgres pg_dump -U pdf_studio -d pdf_studio --format=custom \
  --exclude-table-data=job_files --exclude-table-data=job_tasks \
  --exclude-table-data=admin_sessions --exclude-table-data=worker_heartbeats > "$target.part"
# A damaged backup must not replace good ones.
docker compose exec -T postgres pg_restore --list < "$target.part" > /dev/null
mv "$target.part" "$target"
find "$folder" -maxdepth 1 -name 'pdf-studio-*.dump' -mtime "+$keep_days" -delete
echo "Backup: $target"
