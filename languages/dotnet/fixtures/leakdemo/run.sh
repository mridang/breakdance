#!/usr/bin/env bash
# Builds the leakdemo-dotnet fixture and exports its DocFX raw model (exportRawModel): run.sh [out-dir]
# The default output is languages/dotnet/fixtures/samples/leakdemo-docfx. The build runs in a temp dir, so nothing is
# written into the fixture.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/dotnet/fixtures/samples/leakdemo-docfx}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
cd "$HERE"
devbox run -- dotnet build "$HERE/dep/dep.csproj" -c Release -o "$W/bin" --nologo -v q
devbox run -- dotnet build "$HERE/lib/lib.csproj" -c Release -o "$W/bin" --nologo -v q
cp "$HERE/docfx.json" "$W/docfx.json"
devbox run -- docfx "$W/docfx.json"
mkdir -p "$OUT"
cp "$W"/raw/api/*.raw.json "$OUT"/
echo "wrote $OUT"
