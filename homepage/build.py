#!/usr/bin/env python3
"""Builds the template's own homepage (homepage/, served at the address in homepage/CNAME) with tools/site.py's
builder: SETUP.md, docs/principles.md and docs/lessons.md as pages under docs/, and the app site's theme.js and
icon.svg copied in, so the folder is whole on its own. index.html, style.css and home.js are written by hand: the
homepage has its own look, not the app site's. Run through `python3 tools/site.py [--check]`; tools/rename.sh
removes this folder, since an app made from the template has its own site/.
"""

import importlib.util
import re
import sys
from pathlib import Path

HOME = Path(__file__).resolve().parent
ROOT = HOME.parent
spec = importlib.util.spec_from_file_location("site_builder", ROOT / "tools" / "site.py")
site = importlib.util.module_from_spec(spec)
spec.loader.exec_module(site)

REPO = "https://github.com/TerrorSquad/gpui-stack"
BASE = f"https://{(HOME / 'CNAME').read_text(encoding='utf-8').strip()}/"
# (page, its Markdown, its name in the side list)
DOCS = [
    ("setup", "SETUP.md", "Setting up your app"),
    ("principles", "docs/principles.md", "Principles"),
    ("lessons", "docs/lessons.md", "Lessons"),
]
SHARED = ["theme.js", "icon.svg"]

LOOK = {
    "name": "GPUI Stack",
    "base": BASE,
    # the browser's bar, as style.css's --bg
    "colours": ("#f3f2ee", "#121418"),
    "nav": [
        ("./#box", "In the box"),
        ("./#start", "Quick start"),
        ("docs/setup.html", "Docs"),
        ("./#mezzotint", "Mezzotint"),
        (REPO, "GitHub"),
    ],
    "footer": f"""<p>© 2026 <a href="https://goranninkovic.com/">Goran Ninkovic</a>. MIT or Apache-2.0, at your option.</p>
        <ul>
          <li><a href="{{up}}docs/setup.html">Setting up</a></li>
          <li><a href="{{up}}docs/principles.html">Principles</a></li>
          <li><a href="{{up}}docs/lessons.html">Lessons</a></li>
          <li><a href="{REPO}">GitHub</a></li>
        </ul>""",
}


def link_from(source):
    """How a link in `source` (a path in the repository) reads on the homepage: another built page by its name, the
    rest of the repository on GitHub."""
    built = {md: f"{page}.html" for page, md, _ in DOCS}

    def link(href):
        if re.match(r"[a-z]+:", href) or href.startswith("#"):
            return href
        target, _, anchor = href.partition("#")
        path = str(Path(source).parent / target).removeprefix("./")
        path = re.sub(r"(^|/)[^/]+/\.\./", r"\1", path)
        hash_ = f"#{anchor}" if anchor else ""
        if path in built:
            return built[path] + hash_
        kind = "tree" if target.endswith("/") else "blob"
        return f"{REPO}/{kind}/main/{path.rstrip('/')}{hash_}"

    return link


def pages():
    groups = [("Docs", [(page, words) for page, _, words in DOCS])]
    out = {}
    for page, md, _ in DOCS:
        title, body = site.markdown((ROOT / md).read_text(encoding="utf-8"), link_from(md))
        body = site.guide_page(groups, page, body, home=("../", "GPUI Stack", "Docs"))
        path = f"docs/{page}.html"
        out[path] = site.shell(title, f"GPUI Stack: {title.lower()}.", path, body, "Docs", "wrap guide", LOOK)
    return out


def main():
    check = "--check" in sys.argv
    built = pages()
    stale = [f for f in SHARED if not (HOME / f).exists() or (HOME / f).read_bytes() != (site.SITE / f).read_bytes()]
    if stale and check:
        sys.exit("homepage/ has stale copies of site/ (run python3 tools/site.py): " + ", ".join(stale))
    for f in stale:
        (HOME / f).write_bytes((site.SITE / f).read_bytes())
    site.write(HOME, built, built, check, "docs")


if __name__ == "__main__":
    main()
