#!/usr/bin/env bash
# Checks a running installation from the outside with a sample document.
#   deploy/smoke-test.sh                          through the local port
#   deploy/smoke-test.sh https://pdf.example.com  through the public address
set -euo pipefail
cd "$(dirname "$0")/.."

port=$(sed -n 's/^HTTP_PORT=//p' .env 2>/dev/null | tail -n 1)
base=${1:-http://127.0.0.1:${port:-8200}}
samples=backend/crates/worker/tests/fixtures
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() { echo "FAIL  $*" >&2; exit 1; }
pass() { echo "ok    $*"; }
request() { curl -sS --max-time 60 "$@"; }
status() { request -o /dev/null -w '%{http_code}' "$@"; }
field() { sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p" | head -n 1; }
expect() { [ "$2" = "$3" ] || fail "$1: expected $3, got $2"; pass "$1"; }

for name in health health/ready health/cleanup health/processing; do
  # A worker reports itself shortly after it starts.
  for _ in $(seq 20); do
    code=$(status "$base/api/$name")
    [ "$code" = 200 ] && break
    sleep 2
  done
  expect "/api/$name" "$code" 200
done

headers=$(request -D - -o "$work/index.html" "$base/" | tr -d '\r' | tr '[:upper:]' '[:lower:]')
grep -q '<div id="root"' "$work/index.html" || fail "the page is not the application"
for header in content-security-policy x-content-type-options referrer-policy 'cache-control: no-cache'; do
  grep -q "^$header" <<< "$headers" || fail "header $header is missing"
done
pass "page and security headers"
script=$(grep -o '/assets/[^"]*\.js' "$work/index.html" | head -n 1)
request -D - -o /dev/null "$base$script" | grep -qi 'immutable' || fail "assets are not cached"
expect "missing asset" "$(status "$base/assets/missing.js")" 404
request "$base/data/jobs/.pdf-studio-storage" | grep -q '<div id="root"' || fail "unexpected answer for a storage path"
pass "storage is not served"

# run <tool> <options> <type> <result file> <input file>...
run() {
  local tool=$1 options=$2 type=$3 result=$4 id token file ids='' answer state output
  shift 4
  request -D "$work/headers" -o "$work/job" -H 'Content-Type: application/json' \
    -d "{\"tool\":\"$tool\"}" "$base/api/jobs"
  id=$(field id < "$work/job")
  token=$(tr -d '\r' < "$work/headers" | sed -n 's/^[Ss]et-[Cc]ookie: pdf_job=\([^;]*\).*/\1/p')
  [ -n "$id" ] && [ -n "$token" ] || fail "$tool: no job was created: $(cat "$work/job")"
  local auth=(-H "Authorization: Bearer $token")
  for file in "$@"; do
    answer=$(request "${auth[@]}" -F "file=@$file" "$base/api/jobs/$id/files")
    file=$(tr '{' '\n' <<< "$answer" | grep '"role":"input"' | field id) || fail "$tool: upload: $answer"
    ids="$ids,\"$file\""
  done
  options=${options//FILES/${ids#,}}
  answer=$(request "${auth[@]}" -H 'Content-Type: application/json' \
    -d "{\"tool\":\"$tool\"$options}" "$base/api/jobs/$id/process")
  for _ in $(seq 150); do
    answer=$(request "${auth[@]}" "$base/api/jobs/$id")
    state=$(field status <<< "${answer%%\"files\"*}")
    case $state in completed | failed) break ;; esac
    sleep 1
  done
  [ "$state" = completed ] || fail "$tool: $answer"
  output=$(tr '{' '\n' <<< "$answer" | grep '"role":"output"' | head -n 1 | field id)
  request "${auth[@]}" -o "$result" "$base/api/jobs/$id/download/$output"
  head -c 8 "$result" | grep -aq "$type" || fail "$tool: the result is not a valid file"
  expect "$tool without its token is refused" "$(status "$base/api/jobs/$id")" 404
  request "${auth[@]}" -o /dev/null -X DELETE "$base/api/jobs/$id"
  pass "$tool"
}

run docx-to-pdf '' '%PDF' "$work/office.pdf" "$samples/laporan.docx"
run merge ',"file_ids":[FILES]' '%PDF' "$work/merged.pdf" "$work/office.pdf" "$samples/laporan.pdf"
run pdf-to-image ',"format":"png","dpi":150,"ranges":[{"from":1,"to":1}]' 'PNG' "$work/page.png" "$work/merged.pdf"
run image-to-pdf ',"file_ids":[FILES],"page_size":"a4"' '%PDF' "$work/scan.pdf" "$work/page.png"
run ocr ',"languages":["ind","eng"]' '%PDF' "$work/ocr.pdf" "$work/scan.pdf"
echo "Everything works."
