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

# ---------------------------------------------------------------- generated parts
#
# The books page and parts of the styling page are made from what the tomes
# binary supports (`tomes config --reference`, `tomes schemes --json`,
# `tomes styles --json`) and from library.toml, so they can't drift from the
# code. Pages have placeholders like `<!-- tomes:schemes -->`.

import html
import json
import os
import subprocess
import tomllib

repo = docs.parent
tomes = Path(os.environ.get("TOMES_DOCS_BIN", repo / "target" / "release")) / "tomes"


def run(*args):
    env = {**os.environ, "TOMES_HOME": str(build / ".tomes-home"), "NO_COLOR": ""}
    return subprocess.run([str(tomes), *args], capture_output=True, text=True, check=True, env=env).stdout


FIXTURE = '"$TOMES_DOCS_ROOT/tests/fixtures/quarto-book/_book"'


def capture(args, hold=2):
    """A terminal capture of the reader (quarto-term's {term} blocks)"""
    return f"""
```{{term}}
#| include: false
tomes {FIXTURE} {args} #! enter: false
```

```{{term}}
#| fullscreen: true
enter #! literal: false, hold: {hold}
```

```{{term}}
#| include: false
q #! enter: false
```
"""


def swatches(s):
    cells = "".join(
        f'<span title="{i}: {c}" style="display:inline-block;width:1.4em;height:1.4em;background:{c};'
        f'border:1px solid rgba(128,128,128,.35)"></span>'
        for i, c in enumerate(s["colors"])
    )
    return (
        f'<div style="margin:.4rem 0 .8rem"><span style="display:inline-block;padding:.15em .6em;'
        f'background:{s["bg"]};color:{s["fg"]};font-family:monospace;margin-right:.5em;'
        f'border:1px solid rgba(128,128,128,.35)">{html.escape(s["name"])}</span>{cells}</div>'
    )


def schemes_md():
    schemes = json.loads(run("schemes", "--json"))
    out = []
    for dark in (True, False):
        group = [s for s in schemes if s["dark"] == dark and not s["yours"]]
        out.append(f"### {'Dark' if dark else 'Light'} schemes ({len(group)})\n")
        for s in group:
            out.append(f"#### {s['name']}\n")
            out.append(f"```{{=html}}\n{swatches(s)}\n```\n")
            out.append(capture(f"-c code.html --scheme {s['name']}"))
    return "\n".join(out)


def presets_md():
    presets = json.loads(run("styles", "--json"))
    out = []
    for p in presets:
        if p["yours"]:
            continue
        out.append(f"### {p['name']}\n\n{p['description']}.\n")
        text = p["toml"].strip()
        if text:
            out.append(f"```toml\n{text}\n```\n")
        else:
            out.append("What tomes looks like when you change nothing.\n")
        out.append(capture(f"-c code.html --style {p['name']}"))
    return "\n".join(out)


def cell(s):
    return str(s).replace("|", "\\|").replace("\n", " ")


def values_md(ref):
    seen = {}
    for p in ref["properties"]:
        seen.setdefault(p["kind"], p["values"])
    out = []
    for kind, values in seen.items():
        out.append(f"**{kind[0].upper() + kind[1:]}**\n\n| Value | What |\n|---|---|")
        for v in values:
            out.append(f"| `{cell(v['value'])}` | {cell(v['about'])} |")
        out.append("")
    return "\n".join(out)


def properties_md(ref):
    out = ["| Property | Kind | What | For |", "|---|---|---|---|"]
    for p in ref["properties"]:
        out.append(f"| `{p['name']}` | {cell(p['kind'])} | {cell(p['about'])} | {cell(p['applies'])} |")
    return "\n".join(out)


def elements_md(ref):
    out = []
    for g in ref["groups"]:
        out.append(f"### {g}\n")
        out.append("| Element | Inherits from | What | Default |\n|---|---|---|---|")
        for e in ref["elements"]:
            if e["group"] != g:
                continue
            default = "<br>".join(f"`{k} = {cell(v)}`" for k, v in e["default"].items())
            parent = f"`{e['parent']}`" if e["parent"] else ""
            out.append(f"| `{e['name']}` | {parent} | {cell(e['about'])} | {default} |")
        out.append("")
    return "\n".join(out)


def books_html():
    data = tomllib.loads((repo / "library.toml").read_text())
    labels = {"quarto": "Quarto", "bookdown": "bookdown", "jupyter-book": "Jupyter Book", "mdbook": "mdBook",
              "epub": "EPUB", "texinfo": "Texinfo"}
    topics = sorted({t for b in data["book"] for t in b.get("topics", [])})
    formats = sorted({b.get("format", "") for b in data["book"]} - {""})
    e = html.escape
    buttons = lambda kind, values, names: "".join(
        f'<button type="button" data-{kind}="{e(v)}">{e(names.get(v, v))}</button>' for v in values
    )
    cards = []
    for b in data["book"]:
        title = b["title"] + (f" ({b['edition']})" if b.get("edition") else "")
        authors = b["authors"]
        by = authors[0] if len(authors) == 1 else (
            " and ".join(authors) if len(authors) == 2 else ", ".join(authors[:-1]) + ", and " + authors[-1]
        )
        hue = sum(ord(c) for c in b["title"]) * 37 % 360
        cover = (
            f'<img src="{e(b["cover"])}" alt="" loading="lazy" referrerpolicy="no-referrer">'
            if b.get("cover")
            else f'<div class="tomes-cover-made" style="background:hsl({hue} 45% 45%)"><span>{e(title)}</span></div>'
        )
        meta = " · ".join(x for x in [b.get("publisher", ""), str(b.get("year", "")), labels.get(b.get("format", ""), "")] if x)
        cards.append(
            f'<div class="tomes-book" data-topics="{e(" ".join(b.get("topics", [])))}" data-format="{e(b.get("format", ""))}">'
            f'<a href="{e(b["url"])}" class="tomes-cover">{cover}</a>'
            f'<div class="tomes-book-title"><a href="{e(b["url"])}">{e(title)}</a></div>'
            f'<div class="tomes-book-by">{e(by)}</div>'
            f'<div class="tomes-book-meta">{e(meta)}</div>'
            f'<div class="tomes-book-about">{e(b.get("description", ""))}</div>'
            f'<code>tomes {e(b["url"])}</code></div>'
        )
    return f"""```{{=html}}
<style>
.tomes-filters {{ margin: .5rem 0 1rem; }}
.tomes-filters button {{ margin: 0 .3rem .4rem 0; padding: .15rem .6rem; border: 1px solid rgba(128,128,128,.4);
  border-radius: 1rem; background: transparent; color: inherit; font-size: .85rem; cursor: pointer; }}
.tomes-filters button.on {{ background: var(--bs-primary, #2780e3); color: #fff; border-color: transparent; }}
.tomes-books {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr)); gap: 1.4rem 1rem; }}
.tomes-book {{ font-size: .85rem; line-height: 1.3; }}
.tomes-book.hidden {{ display: none; }}
.tomes-cover {{ display: block; aspect-ratio: 2 / 3; overflow: hidden; border-radius: .3rem; margin-bottom: .5rem;
  box-shadow: 0 1px 4px rgba(0,0,0,.25); }}
.tomes-cover img {{ width: 100%; height: 100%; object-fit: cover; }}
.tomes-cover-made {{ width: 100%; height: 100%; display: flex; align-items: center; justify-content: center;
  text-align: center; padding: 1rem; color: #fff; font-weight: 600; font-size: 1rem; }}
.tomes-book-title a {{ font-weight: 600; text-decoration: none; }}
.tomes-book-by, .tomes-book-meta {{ opacity: .75; }}
.tomes-book-about {{ margin: .3rem 0; }}
.tomes-book code {{ font-size: .7rem; word-break: break-all; }}
</style>
<div class="tomes-filters">
<div>{buttons("topic", topics, {})}</div>
<div>{buttons("format", formats, labels)}</div>
</div>
<p class="tomes-count"></p>
<div class="tomes-books">
{"".join(cards)}
</div>
<script>
(() => {{
  const books = [...document.querySelectorAll(".tomes-book")];
  const count = document.querySelector(".tomes-count");
  let topic = null, format = null;
  const show = () => {{
    let n = 0;
    for (const b of books) {{
      const ok = (!topic || b.dataset.topics.split(" ").includes(topic)) && (!format || b.dataset.format === format);
      b.classList.toggle("hidden", !ok);
      n += ok;
    }}
    count.textContent = n === books.length ? `${{n}} books` : `${{n}} of ${{books.length}} books`;
  }};
  for (const btn of document.querySelectorAll(".tomes-filters button")) {{
    btn.addEventListener("click", () => {{
      const kind = btn.dataset.topic !== undefined ? "topic" : "format";
      const value = btn.dataset[kind];
      const on = kind === "topic" ? (topic = topic === value ? null : value) : (format = format === value ? null : value);
      for (const o of document.querySelectorAll(`.tomes-filters button[data-${{kind}}]`)) o.classList.toggle("on", o.dataset[kind] === on);
      show();
    }});
  }}
  show();
}})();
</script>
```
"""


def fill(page, parts):
    path = build / page
    if not path.exists():
        return
    text = path.read_text()
    for name, make in parts.items():
        marker = f"<!-- tomes:{name} -->"
        if marker in text:
            text = text.replace(marker, make())
    path.write_text(text)


reference = json.loads(run("config", "--reference"))
for guide in ["user-guide", "user_guide"]:
    fill(
        f"{guide}/styling.qmd",
        {
            "schemes": schemes_md,
            "presets": presets_md,
            "values": lambda: values_md(reference),
            "properties": lambda: properties_md(reference),
            "elements": lambda: elements_md(reference),
            "default": lambda: "```toml\n" + run("config", "--style") + "```\n",
        },
    )
fill("books/index.qmd", {"books": books_html})
