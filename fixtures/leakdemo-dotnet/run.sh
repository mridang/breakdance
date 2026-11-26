#!/usr/bin/env bash
# Builds the leakdemo-dotnet fixture and the dotnet extractor, then dumps the lib API: run.sh [out.json]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="${1:-$ROOT/samples/dotnet/leakdemo.json}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
cd "$HERE"
devbox run -- dotnet build "$HERE/dep/dep.csproj" -c Release -o "$W/dep" --nologo -v q
devbox run -- dotnet build "$HERE/lib/lib.csproj" -c Release -o "$W/lib" --nologo -v q
devbox run -- dotnet build "$ROOT/extractors/dotnet/ApiDump.csproj" -c Release -o "$W/tool" -p:BaseIntermediateOutputPath="$W/tool-obj/" --nologo -v q
devbox run -- dotnet "$W/tool/ApiDump.dll" "$W/lib/Demo.Lib.dll" "$OUT" - "$W/dep"
echo "wrote $OUT"
