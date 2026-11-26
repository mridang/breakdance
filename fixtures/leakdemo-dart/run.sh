#!/usr/bin/env bash
# Resolves the leak fixture and dumps its public API with the Dart extractor: run.sh [out.json]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/samples/dart/leakdemo.json}"
cd "$ROOT/extractors/dart"
devbox run -- bash -c "dart pub get && cd '$HERE/lib' && dart pub get --offline"
devbox run -- bash -c "cd '$ROOT/extractors/dart' && dart run bin/extract.dart '$HERE/lib' lib/demo_lib.dart" > "$OUT"
echo "wrote $OUT"
