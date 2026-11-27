#!/usr/bin/env bash
# Dumps the DemoLib symbol graph (internal level, SPI included) for the leakdemo-swift fixture: run.sh [out.json]
# The package is built in a temp copy so the fixture directory stays free of .build output.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/swift/fixtures/samples/leakdemo.json}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
cp -R "$HERE/." "$W/"
cd "$W"
devbox run -- swift package dump-symbol-graph --minimum-access-level internal --include-spi-symbols --skip-synthesized-members >&2
cp "$(find "$W/.build" -path '*symbolgraph*' -name 'DemoLib.symbols.json' | head -n 1)" "$OUT"
echo "wrote $OUT"
