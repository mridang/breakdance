#!/usr/bin/env bash
# Builds the leakdemo-typescript fixture with TypeDoc's HTML output and imports the pages: run-html.sh [out.json]
# TypeDoc is the version pinned in lib/package.json (the same pin as run.sh).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/typescript/fixtures/samples/leakdemo-html.json}"
SUPER_AST="${SUPER_AST:-$ROOT/target/debug/super-ast}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
cp -R "$HERE/dep" "$HERE/lib" "$W/"
cd "$HERE"
devbox run -- bash -c "cd '$W/lib' && npm install --no-audit --no-fund --loglevel=error"
devbox run -- bash -c "cd '$W/lib' && npx typedoc --html '$W/html' --entryPoints src/index.ts --tsconfig tsconfig.json --excludeInternal false --excludePrivate false --excludeProtected false --basePath ."
"$SUPER_AST" import typescript "$W/html" --format html -o "$OUT"
echo "wrote $OUT"
