"""Before Quarto renders the site (Great Docs runs this in its build
directory, docs/_quarto/default).

- Copy quarto-term (`_extensions/`) into the build directory, so pages can use
  the `term` filter to run tomes and capture the terminal.
- Keep quarto-term's cache in the repository (`docs/demos/term-cache/`): Great Docs
  starts every build in an empty directory, and CI renders from the cache only.
"""

import shutil
from pathlib import Path

build = Path.cwd()
docs = build.parents[1]

shutil.copytree(docs / "_extensions", build / "_extensions", dirs_exist_ok=True)

# The recordings that pages play (the homepage links to them, so Quarto
# copies them into the site)
(build / "demos").mkdir(exist_ok=True)
for cast in (docs / "demos").glob("*.cast"):
    shutil.copy2(cast, build / "demos" / cast.name)

# quarto-term keeps its cache next to each page, and Great Docs doesn't allow
# symlinks in the build: copy the cache in (docs/build.sh copies new entries
# back after the build)
shared = docs / "demos" / "term-cache"
shared.mkdir(parents=True, exist_ok=True)
for d in [build, *[p for p in build.iterdir() if p.is_dir() and not p.name.startswith((".", "_"))]]:
    cache = d / ".quarto-term-cache"
    if cache.is_symlink() or cache.is_file():
        cache.unlink()
    cache.mkdir(exist_ok=True)
    for entry in shared.glob("*.json"):
        shutil.copy2(entry, cache / entry.name)
