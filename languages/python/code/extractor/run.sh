#!/usr/bin/env bash
# Renders the module pages of one Python package to HTML with mkdocstrings-python:
#   run.sh <source-root> <package> <out-dir>
# Run it through devbox (`devbox run --config languages/python/code/extractor -- languages/python/code/extractor/run.sh ...`).
# The venv lives in .devbox and is created from requirements.txt on first use.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
VENV="$HERE/.devbox/venv"
if [ ! -x "$VENV/bin/python" ]; then
  python3 -m venv "$VENV"
  "$VENV/bin/pip" install --quiet -r "$HERE/requirements.txt"
fi
exec "$VENV/bin/python" "$HERE/render.py" "$@"
