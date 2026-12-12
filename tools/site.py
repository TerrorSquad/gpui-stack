#!/usr/bin/env python3
"""Builds the site's guide (docs/guide/*.md -> site/guide/*.html) and What's new (docs/whats-new.md and
CHANGELOG.md -> site/whats-new.html), in the look of site/faq.html. Python's standard library only, no framework:
the Markdown it reads is a small subset (headings, paragraphs, lists, tables, fenced code, **bold**, *emphasis*,
`code`, [links](...) and <https://...>).

    python3 tools/site.py           write the pages
    python3 tools/site.py --check   fail when a page on disk differs from what the sources make, or a link is broken

The guide's pages are committed, so they are reviewed with their Markdown. whats-new.html isn't (site/.gitignore):
release-please changes CHANGELOG.md in its own pull request, so `pages.yml` runs this before it uploads site/.
The template's own homepage (homepage/, removed by tools/rename.sh) is built by homepage/build.py, run from here
while it exists.
"""

import html
import posixpath
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GUIDE = ROOT / "docs" / "guide"
SITE = ROOT / "site"
# the app's `site::PREFIX` (`site_prefix_pinned`): a custom domain replaces both
BASE = "https://terrorsquad.github.io/gpui-stack/"
NAME = "GPUI Stack"
# the size of a screenshot's 1x file (`<!-- shot: -->`); the @2x file is twice that
SHOT = (1024, 700)


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def md_link(href):
    """A link in the Markdown as the page links it: a sibling `.md` page becomes its `.html`."""
    return re.sub(r"\.md(#|$)", r".html\1", href)


def inline(text, link=md_link):
    """Escapes `text`, then turns `code`, **bold**, *emphasis*, [links](x) and <https://...> into HTML. Code spans
    are left as written; `link` maps each link's address. A link's words may hold code: links are read first."""
    parts = re.split(r"\[((?:[^\]`]|`[^`]*`)+)\]\(([^)\s]+)\)", text)
    out = []
    for i in range(0, len(parts), 3):
        out.append(spans(parts[i]))
        if i + 2 < len(parts):
            out.append(f'<a href="{html.escape(link(parts[i + 2]))}">{spans(parts[i + 1])}</a>')
    return "".join(out)


def spans(text):
    """`code`, **bold**, *emphasis* and <https://...> in a run of text with no [link](x)."""
    out = []
    # ``a ` b`` or `a`: code first, so nothing inside it is read as Markdown
    for i, part in enumerate(re.split(r"(``.+?``|`[^`]+`)", text)):
        if i % 2:
            out.append("<code>" + html.escape(part.strip("`").strip()) + "</code>")
            continue
        part = html.escape(part, quote=False)
        part = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", part)
        part = re.sub(r"(?<![\w*])\*([^*\s][^*]*?)\*(?![\w*])", r"<em>\1</em>", part)
        out.append(re.sub(r"&lt;(https?://[^\s&]+)&gt;", lambda m: f'<a href="{m.group(1)}">{m.group(1)}</a>', part))
    return "".join(out)


def markdown(text, link=md_link):
    """The subset's HTML and the page's title (its `# ` heading)."""
    title, blocks = None, []
    # fenced code may hold blank lines: each fence becomes one placeholder block first
    fences = []

    def fence(m):
        fences.append(f'<pre><code>{html.escape(m.group(1))}</code></pre>')
        return f"\n\n\0{len(fences) - 1}\0\n\n"

    text = re.sub(r"^```[^\n]*\n(.*?)^```[ \t]*$", fence, text.strip(), flags=re.M | re.S)
    for block in re.split(r"\n\s*\n", text.strip()):
        lines = block.split("\n")
        head = re.match(r"(#{1,4}) (.+)", lines[0])
        if m := re.fullmatch(r"\0(\d+)\0", block.strip()):
            blocks.append(fences[int(m.group(1))])
        elif head and len(lines) == 1:
            level, words = len(head.group(1)), head.group(2)
            if level == 1:
                title = words
                blocks.append(f"<h1>{inline(words, link)}</h1>")
            else:
                blocks.append(f'<h{level} id="{slug(words)}">{inline(words, link)}</h{level}>')
        elif lines[0].startswith("|"):
            rows = [[c.strip() for c in line.strip().strip("|").split("|")] for line in lines]
            head_row, body = rows[0], rows[2:]
            th = "".join(f"<th>{inline(c, link)}</th>" for c in head_row)
            trs = "".join("<tr>" + "".join(f"<td>{inline(c, link)}</td>" for c in r) + "</tr>" for r in body)
            blocks.append(f"<table><thead><tr>{th}</tr></thead><tbody>{trs}</tbody></table>")
        elif re.match(r"(- |\d+\. )", lines[0]):
            tag = "ul" if lines[0].startswith("- ") else "ol"
            items = []
            for line in lines:
                m = re.match(r"(- |\d+\. )(.*)", line)
                if m:
                    items.append(m.group(2))
                else:  # a continuation line, indented
                    items[-1] += " " + line.strip()
            blocks.append(f"<{tag}>" + "".join(f"<li>{inline(i, link)}</li>" for i in items) + f"</{tag}>")
        else:
            blocks.append("<p>" + inline(" ".join(line.strip() for line in lines), link) + "</p>")
    return title, "\n".join(blocks)


# The app's site: its name, address, header links and footer. homepage/build.py passes its own.
LOOK = {
    "name": NAME,
    "base": BASE,
    "nav": [
        ("./#features", "Features"),
        ("guide/", "Guide"),
        ("whats-new.html", "What's new"),
        ("privacy.html", "Privacy"),
        ("faq.html", "FAQ"),
        ("./#install", "Install"),
    ],
    # {up} is the way back to the site's root from the page
    "footer": """<p>GPUI Stack is free software under the MIT or Apache-2.0 licence, at your option.</p>
        <ul>
          <li><a href="{up}guide/">Guide</a></li>
          <li><a href="{up}privacy.html">Privacy</a></li>
          <li><a href="{up}faq.html">FAQ</a></li>
          <li><a href="https://github.com/TerrorSquad/gpui-stack">GitHub</a></li>
          <li><a href="https://github.com/TerrorSquad/gpui-stack/releases/latest">Releases</a></li>
        </ul>""",
}


def shell(title, description, path, body, current=None, wrap="wrap narrow", look=LOOK):
    """A page in the site's look; `path` is its address under the site ("guide/notes.html")."""
    up = "../" * path.count("/")
    name = look["name"]
    full = f"{title} · {name}" if title != name else title

    def nav(href, words):
        mark = ' aria-current="page"' if words == current else ""
        href = href if re.match(r"[a-z]+:", href) else up + href
        return f'            <li><a href="{href}"{mark}>{words}</a></li>'

    links = "\n".join(nav(h, w) for h, w in look["nav"])
    footer = look["footer"].replace("{up}", up)
    light, dark = look.get("colours", ("#f6f3ec", "#0e131b"))
    return f"""<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>{html.escape(full)}</title>
    <meta name="description" content="{html.escape(description)}" />
    <meta name="theme-color" content="{light}" media="(prefers-color-scheme: light)" />
    <meta name="theme-color" content="{dark}" media="(prefers-color-scheme: dark)" />
    <link rel="icon" href="{up}icon.svg" type="image/svg+xml" />
    <link rel="stylesheet" href="{up}style.css" />
    <script src="{up}theme.js"></script>
    <link rel="canonical" href="{look["base"]}{path}" />
  </head>
  <body>
    <a class="skip" href="#main">Skip to content</a>
    <header class="site-header">
      <div class="wrap">
        <a class="brand" href="{up}./"><img src="{up}icon.svg" alt="" width="28" height="28" /><span>{html.escape(name)}</span></a>
        <nav aria-label="Main">
          <ul>
{links}
          </ul>
        </nav>
        <fieldset class="theme" hidden>
          <legend class="vh">Theme</legend>
          <label><input type="radio" name="theme" value="system" /><span>System</span></label>
          <label><input type="radio" name="theme" value="light" /><span>Light</span></label>
          <label><input type="radio" name="theme" value="dark" /><span>Dark</span></label>
        </fieldset>
      </div>
    </header>

    <main id="main" class="page">
      <div class="{wrap}">
{body}
      </div>
    </main>

    <footer class="site-footer">
      <div class="wrap">
        {footer}
      </div>
    </footer>
  </body>
</html>
"""


def guide_groups(index):
    """[(group, [(stem, title)])] as an index page lists them: the side list's and Previous / Next's order."""
    groups = []
    for line in index.read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            groups.append((line[3:], []))
        elif groups and (m := re.match(r"- \[([^\]]+)\]\(([a-z0-9-]+)\.md\)", line)):
            groups[-1][1].append((m.group(2), m.group(1)))
    return groups


def guide_list(groups, stem):
    """Every page under its group's name, `stem` marked as the page shown."""
    out = []
    for group, pages in groups:
        mark = {stem: ' aria-current="page"'}
        items = "".join(f'<li><a href="{s}.html"{mark.get(s, "")}>{inline(words)}</a></li>' for s, words in pages)
        out.append(f'<p class="guide-group">{inline(group)}</p>\n<ul>{items}</ul>')
    return "\n".join(out)


def shot(img, name, alt, site=SITE, size=SHOT):
    """A screenshot from `site`/img in both themes, as the landing page shows them (theme.js follows the switch);
    `img` is the way to img/ from the page."""
    for t in ("light", "dark"):
        for s in ("", "@2x"):
            if not (site / "img" / f"{name}-{t}{s}.webp").exists():
                sys.exit(f"{site.name}/img/{name}-{t}{s}.webp is missing")
    return f"""<figure class="frame guide-shot">
  <picture>
    <source srcset="{img}{name}-dark.webp 1x, {img}{name}-dark@2x.webp 2x" data-dark media="(prefers-color-scheme: dark)" />
    <img src="{img}{name}-light.webp" srcset="{img}{name}-light.webp 1x, {img}{name}-light@2x.webp 2x" width="{size[0]}" height="{size[1]}" alt="{html.escape(alt)}" />
  </picture>
</figure>"""


def with_shot(text):
    """`text` without its first line's `<!-- shot: <name> | <alt text> -->`, and that (name, alt) or None."""
    named = re.match(r"<!-- shot: ([a-z-]+) \| (.+?) -->\s*", text, re.S)
    if not named:
        return text, None
    return text[named.end():], (named.group(1), " ".join(named.group(2).split()))


def guide_page(groups, stem, body, figure=None, home=("./", "The guide", "Guide")):
    """A page's body with the side list of every page (folded above the text on a narrow screen), Previous and Next
    in the index's order, and `figure` after its first paragraph. `home`: the index's address, its name in the side
    list, and above the title."""
    order = [s for _, pages in groups for s, _ in pages]
    titles = dict(p for _, pages in groups for p in pages)
    if stem not in order:
        sys.exit(f"{stem}.md: not listed in its index")
    if figure:
        head = body.index("</h1>") + len("</h1>\n")
        after = body.index("</p>", head) + len("</p>") if body.startswith("<p>", head) else head - 1
        body = body[:after] + "\n" + figure + body[after:]
    i = order.index(stem)
    pager = []
    if i > 0:
        pager.append(f'<a rel="prev" href="{order[i - 1]}.html"><small>Previous</small>{inline(titles[order[i - 1]])}</a>')
    if i + 1 < len(order):
        pager.append(f'<a rel="next" href="{order[i + 1]}.html"><small>Next</small>{inline(titles[order[i + 1]])}</a>')
    listed = guide_list(groups, stem)
    href, words, above = home
    return f"""<nav class="guide-nav" aria-label="Pages">
<p class="guide-home"><a href="{href}">{words}</a></p>
{listed}
</nav>
<div class="guide-main">
<details class="guide-toc">
<summary>All pages</summary>
<nav aria-label="Pages">
{listed}
</nav>
</details>
<p class="lede"><a href="{href}">{above}</a></p>
{body}
<nav class="pager" aria-label="Previous and next">
{chr(10).join(pager)}
</nav>
</div>"""


def guide_pages():
    """{site path: html} for every guide page; a page's first line may name its screenshot,
    `<!-- shot: <name> | <alt text> -->`."""
    groups = guide_groups(GUIDE / "index.md")
    pages = {}
    for md in sorted(GUIDE.glob("*.md")):
        text, named = with_shot(md.read_text(encoding="utf-8"))
        title, body = markdown(text)
        if title is None:
            sys.exit(f"{md}: no '# ' title")
        path = f"guide/{md.stem}.html"
        if md.stem == "index":
            pages[path] = shell(title, f"How to use {NAME}.", path, body, "Guide")
            continue
        figure = shot("../img/", *named) if named else None
        body = guide_page(groups, md.stem, body, figure)
        description = f"The {NAME} guide: {title.lower()}."
        pages[path] = shell(title, description, path, body, "Guide", "wrap guide")
    return pages


# Changelog scopes about building, testing and releasing rather than using the app; What's new leaves their lines
# out of its list, and any line in the words of the code rather than of the window (DEV_WORDS)
INTERNAL = {"core", "ci", "build", "test", "deps", "release", "chore", "qa", "smoke", "fuzz", "scrub"}
DEV_WORDS = re.compile(
    r"release pr|metainfo|\b\w+\.(json|rs|toml)\b|, pure\b|ui thread|\btests?\b|\bci\b|\badr\b|\bapproves?\b"
)


def summaries():
    """{version: html} from docs/whats-new.md, a `## <version>` heading and a few lines for people each, in its
    order (newest first)."""
    found = {}
    parts = re.split(r"^## (\S+)\n", (ROOT / "docs" / "whats-new.md").read_text(encoding="utf-8"), flags=re.M)
    for version, text in zip(parts[1::2], parts[2::2]):
        found[version] = markdown(text)[1]
    return found


def change_line(line):
    """A changelog line as What's new lists it, or None when it is internal: commit links and milestone tags taken
    out. Its second value is what tells near-duplicates apart, the words after the scope."""
    item = re.sub(r"\s*\(\[[0-9a-f]{7,}\]\([^)]*\)\)", "", line[2:])
    item = re.sub(r"\s*\(M\d+\)", "", item)
    m = re.match(r"\*\*([^*]+?):\*\* (.*)", item)
    scopes, words = (m.group(1), m.group(2)) if m else ("", item)
    if DEV_WORDS.search(item.lower()):
        return None
    if scopes and all(s.strip() in INTERNAL for s in scopes.split(",")):
        return None
    return item, re.sub(r"[\W_]+", " ", words.lower()).strip()


def whats_new(check=False):
    """site/whats-new.html from CHANGELOG.md and docs/whats-new.md: each version a heading whose id is the version
    (the app opens whats-new.html#<version>), its summary for people, then the changelog's list folded under Every
    change (internal lines, milestone tags and repeated lines left out). A version with no summary shows the list
    alone; with `check`, the newest release without one fails. Before the first release (no CHANGELOG.md) the
    summaries stand alone."""
    told = summaries()
    blocks = ["<h1>What's new</h1>", '<p class="lede">What changed in each release, newest first.</p>']
    changelog = ROOT / "CHANGELOG.md"
    if not changelog.exists():
        for v, summary in told.items():
            blocks += [f'<h2 id="{v}">{v}</h2>', summary]
        lines = []
    else:
        lines = changelog.read_text(encoding="utf-8").splitlines()
    version, groups, seen = None, [], set()

    def flush():
        if version is None:
            return
        listed = "\n".join(
            f"<h3>{inline(head)}</h3>\n<ul>" + "".join(f"<li>{inline(i)}</li>" for i in items) + "</ul>"
            for head, items in groups
            if items
        )
        if version in told:
            blocks.append(told[version])
            if listed:
                blocks.append(f'<details class="changes">\n<summary>Every change</summary>\n{listed}\n</details>')
        elif listed:
            blocks.append(listed)

    for line in lines:
        heading = re.match(r"## \[?([0-9][^\]\s]*)\]?(?:\([^)]*\))? \((\d{4}-\d{2}-\d{2})\)", line)
        if heading:
            flush()
            v, date = heading.groups()
            if check and version is None and v not in told:
                sys.exit(f"docs/whats-new.md has no summary for {v}, the newest release: write one on the release PR")
            version, groups, seen = v, [], set()
            blocks.append(f'<h2 id="{v}">{v} <small>{date}</small></h2>')
        elif line.startswith("### "):
            groups.append((line[4:], []))
        elif line.startswith("* ") and groups:
            kept = change_line(line)
            if kept and kept[1] not in seen:
                seen.add(kept[1])
                groups[-1][1].append(kept[0])
    flush()
    page = shell("What's new", f"What changed in each {NAME} release.", "whats-new.html", "\n".join(blocks), "What's new")
    return {"whats-new.html": page}


def broken_links(pages, site=SITE):
    """Links between the built pages that lead nowhere: a missing page, or a missing #anchor on a built one."""
    problems = []
    for path, text in pages.items():
        for href in re.findall(r'<a href="([^"]+)"', text):
            if re.match(r"[a-z]+:", href):
                continue
            target, _, anchor = href.partition("#")
            resolved = posixpath.normpath(posixpath.join(posixpath.dirname(path), target)) if target else path
            if not target or target.endswith("/") or (site / resolved).is_dir():
                resolved = path if not target else posixpath.normpath(posixpath.join(resolved, "index.html"))
            if resolved in pages:
                if anchor and f'id="{anchor}"' not in pages[resolved]:
                    problems.append(f"{path}: {href} (no #{anchor})")
            elif not (site / resolved).exists():
                problems.append(f"{path}: {href}")
    return problems


def write(site, pages, committed, check, folder):
    """Writes `pages` under `site`, or with `check` fails when a committed one differs or is left over in
    `folder` (where the builder owns every `.html`)."""
    problems = broken_links(pages, site)
    if problems:
        sys.exit("broken links:\n  " + "\n  ".join(problems))
    own = (site / folder).glob("*.html")
    if check:
        stale = [p for p in committed if not (site / p).exists() or (site / p).read_text(encoding="utf-8") != pages[p]]
        stale += [p.relative_to(site).as_posix() for p in own if p.relative_to(site).as_posix() not in pages]
        if stale:
            sys.exit(f"stale {site.name}/ pages (run python3 tools/site.py): " + ", ".join(stale))
        return
    (site / folder).mkdir(exist_ok=True)
    for old in own:
        if old.relative_to(site).as_posix() not in pages:
            old.unlink()
    for path, text in pages.items():
        (site / path).write_text(text, encoding="utf-8")


def main():
    check = "--check" in sys.argv
    guide = guide_pages()
    write(SITE, guide | whats_new(check), guide, check, "guide")
    home = ROOT / "homepage" / "build.py"
    if home.exists():
        sys.exit(subprocess.run([sys.executable, str(home), *sys.argv[1:]]).returncode)


if __name__ == "__main__":
    main()
