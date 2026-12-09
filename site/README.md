# The GPUI Stack website

Plain HTML, one stylesheet (`style.css`), no scripts, no build step. Everything the pages load is in this folder.
Published by the `pages` workflow (started by hand). Every place a new app must rewrite is marked
`<!-- yours: ... -->` (`grep -rn "yours:" site/`).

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
(`tools/rename.sh` rewrites it from the repository you give it). Those head tags are the only place it appears
(static HTML has no variables). GitHub Pages' address follows the repository's name: rename the repository and the
old address doesn't redirect. To move the site, replace the base in all three files at once:

```sh
sed -i 's#https://terrorsquad.github.io/gpui-stack/#https://example.org/#g' site/*.html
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
- `img/notes-{light,dark}.png`: the hero, copies of the approved screens in `crates/app/tests/screens/linux/`
  (2048x1400, shown at 1024x700). Replace them with your main screen, light and dark; keep each under about 250 KB
  (WebP at quality 82 is smaller: `magick in.png -quality 82 out.webp`) and update the `<img>`'s `width`/`height` if
  the aspect ratio changes.
