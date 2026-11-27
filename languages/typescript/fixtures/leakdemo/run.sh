#!/usr/bin/env bash
# Builds the leakdemo-typescript fixture with TypeDoc and writes its JSON: run.sh [out.json]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/typescript/fixtures/samples/leakdemo.json}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
cp -R "$HERE/dep" "$HERE/lib" "$W/"
cd "$HERE"
devbox run -- bash -c "cd '$W/lib' && npm install --no-audit --no-fund --loglevel=error"
devbox run -- bash -c "cd '$W/lib' && npx typedoc --json '$OUT' --entryPoints src/index.ts --tsconfig tsconfig.json --excludeInternal false --excludePrivate false --excludeProtected false --basePath ."
echo "wrote $OUT"
