#!/usr/bin/env bash
# Copy quarto-term's color schemes into assets/schemes/, where tomes compiles
# them in. The source is a quarto-term checkout (default: ../quarto-term).
#
#   scripts/sync-schemes.sh [path/to/quarto-term]
set -euo pipefail
cd "$(dirname "$0")/.."
src="${1:-../quarto-term}/_extensions/term/themes"
if [ ! -d "$src" ]; then
  echo "No schemes in $src (give the path to a quarto-term checkout)" >&2
  exit 1
fi
mkdir -p assets/schemes
rm -f assets/schemes/*.css
cp "$src"/*.css assets/schemes/
echo "Copied $(ls assets/schemes/*.css | wc -l | tr -d ' ') schemes from $src"
