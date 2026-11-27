#!/usr/bin/env bash
# Resolves the leak fixture, runs `dart doc` on it and imports the HTML: run.sh [out.json]
# The dart toolchain comes from the analyzer-era devbox (extractors/dart-analyzer); the docs
# are written to a temporary directory and only the imported snapshot is kept.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/samples/dart/leakdemo-html.json}"
SUPER_AST="${SUPER_AST:-$ROOT/target/debug/super-ast}"
TOOLS="$ROOT/extractors/dart-analyzer"
DOCS="$(mktemp -d)"
trap 'rm -rf "$DOCS"' EXIT

devbox run --config "$TOOLS" -- bash -c "cd '$HERE/lib' && dart pub get && dart doc --output '$DOCS' ."
"$SUPER_AST" import dart "$DOCS/demo_lib" --format html -o "$OUT"
echo "wrote $OUT"
