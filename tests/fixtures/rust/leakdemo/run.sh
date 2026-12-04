#!/usr/bin/env bash
# Builds the leakdemo-rust workspace and writes the stable cargo doc HTML of demo_lib to
# tests/fixtures/rust/samples/leakdemo-html. The private items are documented too, as the leak
# demo needs them. all.html is skipped; the rest of the pages (index and item pages) are copied.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/tests/fixtures/rust/samples/leakdemo-html}"
cd "$HERE"
cargo doc --no-deps -p demo_lib --document-private-items --color never
mkdir -p "$OUT"
find "$OUT" -maxdepth 1 -name '*.html' -delete
find target/doc/demo_lib -maxdepth 1 -name '*.html' ! -name all.html -exec cp {} "$OUT/" \;
echo "wrote $OUT"
