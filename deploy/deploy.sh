#!/usr/bin/env bash
# Installs or updates to the version that is checked out.
#   deploy/deploy.sh                 backup, migrate, start, check
#   deploy/deploy.sh --no-migrate    for going back to an older version
set -euo pipefail
cd "$(dirname "$0")/.."

migrate=yes
case "${1:-}" in
  '') ;;
  --no-migrate) migrate=no ;;
  *) echo "Unknown option: $1" >&2; exit 2 ;;
esac
if [ ! -f .env ]; then
  echo "Missing .env. Copy .env.production.example to .env and fill it in." >&2
  exit 1
fi

VERSION=$(git rev-parse HEAD)
export VERSION
echo "Version $VERSION"
# Nothing that is running changes until every image is there.
docker compose pull --quiet --policy missing
docker compose up -d --wait --wait-timeout 120 postgres

if [ "$migrate" = yes ]; then
  deploy/backup.sh
  docker compose run --rm -T api migrate
fi
docker compose up -d --remove-orphans --wait --wait-timeout 180

# Plain `docker compose` commands use the same version from now on.
sed -i '/^VERSION=/d' .env
[ -z "$(tail -c 1 .env)" ] || echo >> .env
echo "VERSION=$VERSION" >> .env

deploy/smoke-test.sh
