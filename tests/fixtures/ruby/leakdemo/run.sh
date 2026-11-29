#!/usr/bin/env bash
# Runs the Ruby extractor over the leak fixture: run.sh [out.json]
# Gems (yard, rbs) are installed project-locally under .gems/ on first run.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/ruby/fixtures/samples/leakdemo.json}"
cd "$HERE"
devbox run -- bash -c 'gem list -i yard -v 0.9.45 >/dev/null 2>&1 || gem install --no-document yard:0.9.45 rbs:4.2.0'
devbox run -- ruby "$ROOT/languages/ruby/code/extractor/emit.rb" "$HERE" "$OUT" 'lib/**/*.rb' sig
echo "wrote $OUT"
