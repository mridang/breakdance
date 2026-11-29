#!/usr/bin/env bash
# Dumps the public API of the leakdemo-python fixture with Griffe: run.sh [out.json]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/python/fixtures/samples/leakdemo.json}"
cd "$HERE"
devbox run -- bash -c "test -x '$HERE/.devbox/venv/bin/griffe' || { python3 -m venv '$HERE/.devbox/venv' && '$HERE/.devbox/venv/bin/pip' install --quiet 'griffe==2.4.1'; }"
devbox run -- bash -c "cd '$HERE' && '$HERE/.devbox/venv/bin/griffe' dump -s lib -s dep demo_lib -o '$OUT'"
echo "wrote $OUT"
