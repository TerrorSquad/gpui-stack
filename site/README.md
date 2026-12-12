# The GPUI Stack website

Plain HTML, one stylesheet (`style.css`). The only script is `theme.js`, the theme switch in every page's header
(System, Light or Dark, kept in `localStorage`, set before the page paints, the screenshots following it); with
scripts off a page follows the system and the switch is hidden. A hand-written page loads it in its `<head>` and
copies the header's `<fieldset class="theme">` (`tools/site.py`'s `shell` has both). Everything the pages load is in
this folder. Published by the `pages` workflow (started by hand). Every place a new app must rewrite is marked
`<!-- yours: ... -->` (`grep -rn "yours:" site/`).

## The guide and What's new

`guide/*.html` and `whats-new.html` are made by `tools/site.py` (`mise run site`, Python's standard library only)
from `docs/guide/*.md`, `docs/whats-new.md` and `CHANGELOG.md` (ADR 0007). The guide's pages are committed (edit
the Markdown, run it, commit both; `mise run check` fails when they are stale or a link is broken);
`whats-new.html` isn't (`.gitignore`), since release-please changes the changelog, and the `pages` workflow makes
it before it uploads.

What's new shows each version's summary for people from `docs/whats-new.md` (a `## <version>` heading and a few
lines), then the changelog's list folded under **Every change**, without the internal lines (scopes such as `core`,
`ci` or `release`, file names) and near-repeats. Write the summary on the release pull request, before it merges:
`--check` fails while the newest release in `CHANGELOG.md` has none. Before the first release the summaries stand
alone.

A guide page lists every page beside its text (folded under **All pages** on a narrow screen), grouped and ordered
as `docs/guide/index.md` lists them, with Previous and Next in that order; a page missing from the index fails the
build. A page's first line may name a screenshot, `<!-- shot: notes | alt text -->`, shown after its first
paragraph from `img/<name>-{light,dark}[@2x].webp`; a name with no files fails the build. A page the app opens is
also in `crates/app/src/site.rs`'s `GUIDE`.

## Preview

From the repository root:

```sh
python3 -m http.server -d site
```

Then open http://localhost:8000.

## Deploy

- **GitHub Pages:** in the repository's Settings > Pages, set Source to "GitHub Actions", then run the `pages`
  workflow from the Actions tab (`.github/workflows/pages.yml`). It only runs when started by hand. Pages on a
  private repository needs a paid plan: publish it once the repository is public.
- **Cloudflare Pages:** connect the repository, leave the build command empty, and set the output directory to
  `site`.

## The site's address

Link previews and search engines need absolute URLs, so `canonical`, `og:url`, `og:image` and `twitter:image` in
the `<head>` of `index.html`, `privacy.html` and `faq.html` use the base `https://terrorsquad.github.io/gpui-stack/`
(`tools/rename.sh` rewrites it from the repository you give it), as do `tools/site.py`'s `BASE` and the app's
`site::PREFIX` (the address the window opens; a test holds the two together). GitHub Pages' address follows the repository's name: rename the repository and the
old address doesn't redirect. To move the site, replace the base in all three files at once:

```sh
sed -i 's#https://terrorsquad.github.io/gpui-stack/#https://example.org/#g' site/*.html tools/site.py crates/app/src/site.rs crates/app/tests/site.rs
python3 tools/site.py
```

## Downloads

The install section links `releases/latest/download/GPUI-Stack-x86_64.AppImage`, the version-less copy Release
extras uploads beside each versioned AppImage, so the button and the `curl` line never go stale. The macOS line
names the cask tools/macos-release.sh pushes to `<owner>/homebrew-tap`.

## Files

- `icon.svg`: the logo and favicon, a copy of `crates/app/assets/icon.svg`. Every page points at this one file.
- `og.png`: the 1280x640 social preview, made from `og.html`: the template's, so remake it once yours is set. Serve
  the folder as above (a free port) and run
  `google-chrome --headless --hide-scrollbars --window-size=1280,640 --screenshot=site/og.png http://localhost:8000/og.html`.
  GitHub's own social preview is separate: upload `og.png` in Settings > General > Social preview.
- `img/notes-{light,dark}[@2x].webp`: the hero and the guide's getting-started shot, made from the approved
  screens in `crates/app/tests/screens/linux/` (2048x1400 as `@2x`, halved for 1x:
  `magick notes.png -quality 82 -define webp:method=6 notes-light@2x.webp`, and with `-resize 50%`). Replace them
  with your main screen, light and dark; keep each under about 250 KB, and update the `<img>`'s `width`/`height`
  (and `tools/site.py`'s `SHOT`) if the size changes. `img/notes-{light,dark}.png` are the README's and `og.html`'s.
