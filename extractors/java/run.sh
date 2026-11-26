#!/usr/bin/env bash
# Usage (from project root, inside devbox): [VISIBILITY=package] run.sh <doclet-dir> <out.json>
# VISIBILITY is a javadoc level: public | protected | package (default) | private.
set -euo pipefail
D="$1"; OUT="$2"
mkdir -p build
javac -d build "$D/JsonDoclet.java"
mvn -q -B dependency:build-classpath -Dmdep.outputFile=build/cp.txt
find src/main/java -name '*.java' > build/sources.txt
javadoc -quiet -docletpath build -doclet JsonDoclet -"${VISIBILITY:-package}" \
  -cp "$(cat build/cp.txt)" -o "$OUT" @build/sources.txt
