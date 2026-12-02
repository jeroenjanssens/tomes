#!/usr/bin/env bash
# Record the demos (demos/*.qmd) with quarto-term: each writes a .cast file
# next to it, which the website plays.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked
export TOMES_DOCS_BIN="$PWD/target/release"
for qmd in demos/*.qmd; do
  quarto render "$qmd" --to html --output-dir /tmp/tomes-demos
done
ls -la demos/*.cast
