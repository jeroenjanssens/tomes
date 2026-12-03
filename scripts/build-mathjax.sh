#!/usr/bin/env bash
# Build assets/mathjax/tex-svg.js: MathJax's TeX input and SVG output, with
# its lite adaptor (no DOM), as one file for QuickJS. tomes calls
# globalThis.tex2svg(tex, display). Needs node (npx); MathJax is Apache-2.0.
#
#   scripts/build-mathjax.sh [MATHJAX_VERSION]
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:-3.2.2}
out=$PWD/assets/mathjax/tex-svg.js
work=$(mktemp -d)
cd "$work"
npm init -y >/dev/null
npm install --silent --no-audit --no-fund "mathjax-full@$version" esbuild@0.25
cat > entry.js <<'JS'
import {mathjax} from 'mathjax-full/js/mathjax.js';
import {TeX} from 'mathjax-full/js/input/tex.js';
import {SVG} from 'mathjax-full/js/output/svg.js';
import {liteAdaptor} from 'mathjax-full/js/adaptors/liteAdaptor.js';
import {RegisterHTMLHandler} from 'mathjax-full/js/handlers/html.js';
import {AllPackages} from 'mathjax-full/js/input/tex/AllPackages.js';
const adaptor = liteAdaptor();
RegisterHTMLHandler(adaptor);
const doc = mathjax.document('', {
  InputJax: new TeX({packages: AllPackages.filter(p => p !== 'bussproofs')}),
  OutputJax: new SVG({fontCache: 'none'}),
});
globalThis.tex2svg = (tex, display) => adaptor.innerHTML(doc.convert(tex, {display}));
JS
{
  echo "/* MathJax $version (https://www.mathjax.org), Apache License 2.0: TeX to SVG,"
  echo "   bundled for tomes by scripts/build-mathjax.sh. */"
  npx esbuild entry.js --bundle --minify --format=iife --platform=neutral --main-fields=module,main
} > "$out"
echo "Wrote $out ($(wc -c < "$out" | tr -d ' ') bytes)"
