#!/usr/bin/env bash
# Builds the leakdemo-php fixture and extracts its API: run.sh [out.json]
# The project's vendor/ is generated locally (no requires, so no network); the emitter needs
# roave/better-reflection, which is installed into a throwaway tool directory.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
OUT="${1:-$ROOT/languages/php/fixtures/samples/leakdemo.json}"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
mkdir -p "$W/project" "$W/tool" "$(dirname "$OUT")"
cp -R "$HERE/composer.json" "$HERE/lib" "$HERE/dep" "$W/project/"
(cd "$W/project" && composer install --no-interaction --quiet)
echo '{}' > "$W/tool/composer.json"
composer require --working-dir="$W/tool" --no-interaction --quiet roave/better-reflection
cp "$ROOT/languages/php/code/extractor/dump-api.php" "$W/tool/"
php -d memory_limit=-1 "$W/tool/dump-api.php" "$W/project" lib "$OUT"
echo "wrote $OUT"
