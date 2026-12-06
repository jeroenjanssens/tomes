#!/usr/bin/env bash
# Render the fixture books, and keep only what the tests read: the pages and
# their images (no scripts, styles, fonts or search indexes).
#
# Needs: quarto; R with bookdown, bslib and downlit (R_LIBS may point to a
# temporary library); uv (for Jupyter Book 1); mdbook; python3 (for the
# EPUB 2, zipped from epub/epub2).
#
#   tests/fixtures/render.sh [quarto|bookdown|jupyterbook|mdbook|epub|texinfo|man|sphinx|mkdocs]...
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

# The EPUBs: Quarto's and bookdown's of the same books, and an EPUB 2 (with
# an NCX) written by hand
epub() {
    rm -rf /tmp/tomes-epub && mkdir -p /tmp/tomes-epub
    (cd quarto-book/src && command quarto render --to epub --output-dir /tmp/tomes-epub/quarto --quiet)
    rm -f quarto-book/src/.gitignore
    cp /tmp/tomes-epub/quarto/*.epub epub/quarto.epub
    (cd bookdown/src && Rscript -e "bookdown::render_book('index.Rmd', 'bookdown::epub_book', output_dir = '/tmp/tomes-epub/bookdown', quiet = TRUE)" >/dev/null)
    cp /tmp/tomes-epub/bookdown/*.epub epub/bookdown.epub
    # The mimetype first and stored, as EPUB wants
    python3 -I - epub/epub2 epub/epub2.epub <<'PY'
import os, sys, zipfile
src, out = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(out, "w") as z:
    z.write(os.path.join(src, "mimetype"), "mimetype", zipfile.ZIP_STORED)
    for root, _, files in sorted(os.walk(src)):
        for f in sorted(files):
            p = os.path.join(root, f)
            name = os.path.relpath(p, src)
            if name != "mimetype":
                z.write(p, name, zipfile.ZIP_DEFLATED)
PY
}

# A Texinfo manual, split by node and as one page (Homebrew's texinfo is
# keg-only: its makeinfo isn't on the PATH)
texinfo() {
    local makeinfo
    makeinfo=$(command -v makeinfo || echo /opt/homebrew/opt/texinfo/bin/makeinfo)
    rm -rf texinfo/html texinfo/mono
    "$makeinfo" --html -o texinfo/html texinfo/src/fixture.texi
    mkdir -p texinfo/mono
    "$makeinfo" --html --no-split -o texinfo/mono/fixture.html texinfo/src/fixture.texi
    # As info files: one, and split in parts (with an indirect table)
    rm -rf texinfo/info texinfo/info-split
    mkdir -p texinfo/info texinfo/info-split
    "$makeinfo" --no-split -o texinfo/info/fixture.info texinfo/src/fixture.texi
    "$makeinfo" --split-size=300 -o texinfo/info-split/fixture.info texinfo/src/fixture.texi
    # A second manual that refers to the first, and a `dir` that lists both
    "$makeinfo" --no-split -o texinfo/info/companion.info texinfo/src/companion.texi
    rm -f texinfo/info/dir
    for f in texinfo/info/*.info; do "$(dirname "$makeinfo")/install-info" "$f" texinfo/info/dir; done
}

# Man pages: mandoc's HTML of grep(1) and sed(1) (one links the other),
# groff's of sed(1), and man's text of sed(1)
man() {
    mkdir -p man/mandoc man/groff man/text
    mandoc -T html -O man=%N.%S.html "$(command man -w grep)" > man/mandoc/grep.1.html
    mandoc -T html -O man=%N.%S.html "$(command man -w sed)" > man/mandoc/sed.1.html
    rm -f man/groff/*.html
    groff -mandoc -Thtml "$(command man -w sed)" > man/groff/sed.1.html
    MANWIDTH=80 MANPAGER=cat command man sed > man/text/sed.1.txt
}

# Sphinx (its default theme) and MkDocs (its own theme, and Material)
sphinx() {
    rm -rf sphinx/html
    uvx --from sphinx sphinx-build -q -b html sphinx/src sphinx/html
    rm -rf sphinx/html/_sources sphinx/html/.doctrees sphinx/html/.buildinfo
    prune sphinx/html
}

mkdocs() {
    rm -rf mkdocs/site mkdocs/site-material
    export NO_MKDOCS_2_WARNING=1
    (cd mkdocs/src && uvx mkdocs build -q -d ../site)
    (cd mkdocs/src && uvx --from mkdocs-material mkdocs build -q -t material -d ../site-material)
    prune mkdocs/site
    prune mkdocs/site-material
}

# A small R package (src/) rendered with pkgdown.
# Needs: R with pkgdown and roxygen2 installed.
# If not installed, the fixture was written by hand from pkgdown 2.x output
# and does not need to be regenerated.
pkgdown() {
    if ! Rscript -e 'packageVersion("pkgdown")' >/dev/null 2>&1; then
        echo "pkgdown not installed; skipping (the fixture was written by hand)"
        return
    fi
    rm -rf pkgdown/site
    Rscript -e "
      roxygen2::roxygenise('pkgdown/src')
      pkgdown::build_site('pkgdown/src',
        override = list(destination = 'pkgdown/site'),
        preview = FALSE, new_process = FALSE)
    " >/dev/null
    # Keep only HTML and pkgdown.yml; drop scripts, styles, fonts, etc.
    rm -rf pkgdown/site/deps pkgdown/site/tutorials
    find pkgdown/site -type f \
        ! -name '*.html' ! -name 'pkgdown.yml' -delete
    find pkgdown/site -type f \
        -name '404.html' -o -name 'authors.html' \
        -o -name 'LICENSE.html' -o -name 'LICENSE-text.html' \
        | xargs rm -f
    find pkgdown/site -depth -type d -empty -delete
}

for f in "${@:-quarto bookdown jupyterbook mdbook epub texinfo man sphinx mkdocs pkgdown}"; do
    for g in $f; do "$g"; done
done
