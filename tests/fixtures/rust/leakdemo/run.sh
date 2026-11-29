#!/usr/bin/env bash
# Builds the leakdemo-rust workspace and writes its rustdoc JSON API to languages/rust/fixtures/samples/leakdemo.json.
# The rustdoc JSON format is unstable, so the nightly toolchain is kept inside the project (.devbox/rustup).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/rust/fixtures/samples/leakdemo.json}"
export RUSTUP_HOME="$ROOT/.devbox/rustup"
rustup toolchain install nightly --profile minimal --no-self-update >&2
# The devbox cargo is not a rustup proxy, so put the nightly toolchain's bin directory first.
export PATH="$(dirname "$(rustup which --toolchain nightly cargo)"):$PATH"
cd "$HERE"
cargo rustdoc -p demo_lib --lib -- -Z unstable-options --output-format json --document-private-items
cp target/doc/demo_lib.json "$OUT"
echo "wrote $OUT"
