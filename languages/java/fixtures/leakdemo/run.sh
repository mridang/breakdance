#!/usr/bin/env bash
# Builds the leakdemo-java fixture and extracts its API: run.sh [out.json]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/java/fixtures/samples/leakdemo.json}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
mkdir -p "$W/dep-classes" "$W/doclet"
find "$HERE/dep" -name '*.java' > "$W/dep-sources.txt"
javac -d "$W/dep-classes" @"$W/dep-sources.txt"
javac -d "$W/doclet" "$ROOT/languages/java/code/extractor/JsonDoclet.java"
find "$HERE/lib" -name '*.java' > "$W/sources.txt"
javadoc -quiet -docletpath "$W/doclet" -doclet JsonDoclet -"${VISIBILITY:-package}" \
  -cp "$W/dep-classes" -o "$OUT" @"$W/sources.txt"
echo "wrote $OUT"
