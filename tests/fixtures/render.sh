#!/usr/bin/env bash
# Render the fixture books, and keep only what the tests read: the pages and
# their images (no scripts, styles, fonts or search indexes).
#
# Needs: quarto; R with bookdown, bslib and downlit (R_LIBS may point to a
# temporary library); uv (for Jupyter Book 1); mdbook.
#
#   tests/fixtures/render.sh [quarto|bookdown|jupyterbook|mdbook]...
set -euo pipefail
cd "$(dirname "$0")"

prune() {
    rm -rf "$1/libs" "$1/_static" "$1"/favicon-*
    find "$1" -type f ! \( -name '*.html' -o -name '*.svg' -o -name '*.png' \) -delete
    find "$1" -type f \( -name '404.html' -o -name 'genindex.html' -o -name 'search.html' -o -name 'print.html' \) -delete
    find "$1" -depth -type d -empty -delete
}

quarto() {
    (cd quarto-book/src && command quarto render --quiet)
    prune quarto-book/_book
}

bookdown() {
    for f in gitbook bs4_book; do
        rm -rf "bookdown/_book-$f"
        (cd bookdown/src && Rscript -e "bookdown::render_book('index.Rmd', 'bookdown::$f', output_dir = '../_book-$f', quiet = TRUE)" >/dev/null)
        prune "bookdown/_book-$f"
    done
}

jupyterbook() {
    rm -rf jupyterbook/html /tmp/tomes-jb
    uvx --from 'jupyter-book<2' --with ipykernel jupyter-book build jupyterbook/src --path-output /tmp/tomes-jb >/dev/null
    mv /tmp/tomes-jb/_build/html jupyterbook/html
    rm -rf jupyterbook/html/_sources
    prune jupyterbook/html
}

mdbook() {
    rm -rf mdbook/book
    (cd mdbook/src && command mdbook build -d ../book)
    prune mdbook/book
}

for f in "${@:-quarto bookdown jupyterbook mdbook}"; do
    for g in $f; do "$g"; done
done
