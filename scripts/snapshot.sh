#!/usr/bin/env bash
# Print every page of every fixture book (plain and with colors, at width 80)
# and the outlines, to compare before and after a change that shouldn't
# change what tomes shows.
#
#   scripts/snapshot.sh OUTDIR [TOMES_BINARY]
#   scripts/snapshot.sh /tmp/before && (make the change) && \
#     scripts/snapshot.sh /tmp/after && diff -r /tmp/before /tmp/after
#
# To get the "before" of a commit: scripts/snapshot.sh /tmp/before \
#   "$(scripts/build-at.sh REF)"
set -euo pipefail
cd "$(dirname "$0")/.."
out=$1
bin=${2:-./target/release/tomes}
[[ -n "${2:-}" ]] || cargo build --release --quiet
mkdir -p "$out"
home=$(mktemp -d)
books=(
  tests/fixtures/dsatcl
  tests/fixtures/quarto-book/_book
  tests/fixtures/bookdown/_book-gitbook
  tests/fixtures/bookdown/_book-bs4_book
  tests/fixtures/jupyterbook/html
  tests/fixtures/mdbook/book
  tests/fixtures/pkgdown/site
  tests/fixtures/sphinx/html
  tests/fixtures/mkdocs/site
  tests/fixtures/mkdocs/site-material
)
for book in "${books[@]}"; do
  [[ -d $book ]] || continue
  n=$(echo "$book" | tr '/' '_')
  for f in "$book"/*.html; do
    p=$(basename "$f" .html)
    TOMES_HOME=$home "$bin" -b "$book" cat "$p" --color never --width 80 > "$out/$n-$p.txt" 2>&1 || true
    TOMES_HOME=$home "$bin" -b "$book" cat "$p" --color always --width 80 > "$out/$n-$p.ansi" 2>&1 || true
  done
  TOMES_HOME=$home "$bin" -b "$book" toc > "$out/$n-toc.txt" 2>&1 || true
done
rm -rf "$home"
echo "$(ls "$out" | wc -l | tr -d ' ') files in $out"
