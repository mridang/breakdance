#!/usr/bin/env bash
# Builds the Go extractor and runs it on the leak fixture; JSON goes to stdout.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
bin="${TMPDIR:-/tmp}/apijson-leakdemo"
cd "$here"
devbox run -- bash -c "cd '$root/languages/go/code/extractor' && go build -o '$bin' ." >&2
devbox run -- bash -c "cd '$here/lib' && '$bin' -C '$here/lib' ./..."
