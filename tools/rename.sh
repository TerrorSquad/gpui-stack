#!/usr/bin/env bash
# Makes the template yours, in one command:
#
#   tools/rename.sh "My App" my-app io.github.me.MyApp [me/my-app]
#
# 1. the name people see ("GPUI Stack"), 2. the slug: binary, crate prefix, URL scheme, folder and env prefix
# ("gpui-stack" -> crates my-app-core/-app/-cli, `my-app://`, MY_APP_*), 3. the reverse-DNS app id (desktop file,
# macOS bundle id), 4. optionally the GitHub owner/repo (links, the update check's releases URL).
# It moves every tracked file whose path holds a name (packaging/linux/<app id>.desktop), rewrites every tracked text
# file (git ls-files), then checks the build (RENAME_SKIP_BUILD=1 skips that: the rename test). Run it once, on a
# clean tree.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
name=${1:?usage: tools/rename.sh "My App" my-app io.github.me.MyApp [owner/repo]}
slug=${2:?the slug, like my-app}
app_id=${3:?the app id, like io.github.me.MyApp}
repo=${4:-}
[[ $slug =~ ^[a-z][a-z0-9-]*$ ]] || { echo "the slug is lower case letters, digits and -: $slug" >&2; exit 2; }
[[ $app_id =~ ^[A-Za-z][A-Za-z0-9-]*(\.[A-Za-z0-9-]+)+$ ]] || { echo "the app id is reverse DNS: $app_id" >&2; exit 2; }
[ -z "$(git status --porcelain)" ] || { echo "commit or stash your changes first" >&2; exit 2; }
snake=${slug//-/_}
upper=$(printf '%s' "$snake" | tr '[:lower:]' '[:upper:]')
# "My App" -> MyApp: the desktop file's mark (X-MyApp-Installed)
camel=$(printf '%s' "$name" | tr -cd '[:alnum:]')
# "My App" -> My-App: release file names (My-App-x86_64.AppImage, My-App-1.2.3-macos-aarch64.zip)
dashed=${name// /-}
# the repository's owner in lower case: its GitHub Pages address and its Homebrew tap (site/, SETUP.md)
owner=$(printf '%s' "${repo%%/*}" | tr '[:upper:]' '[:lower:]')
pages=$owner.github.io/${repo#*/}
# the metainfo's developer: the owner as written
owner_name=${repo%%/*}
export name slug snake upper camel dashed app_id repo owner owner_name pages
# shellcheck disable=SC2016 # perl's $ENV, not the shell's
rewrite='
  s/io\.github\.TerrorSquad\.GpuiStack/$ENV{app_id}/g;
  s/TerrorSquad\/gpui-stack/$ENV{repo}/g if $ENV{repo};
  s/terrorsquad\.github\.io\/gpui-stack/$ENV{pages}/g if $ENV{repo};
  s/terrorsquad\/tap\//$ENV{owner}\/tap\//g if $ENV{repo};
  s/io\.github\.terrorsquad"/io.github.$ENV{owner}"/g if $ENV{repo};
  s/<name>TerrorSquad<\/name>/<name>$ENV{owner_name}<\/name>/g if $ENV{repo};
  s/GPUI Stack/$ENV{name}/g;
  s/GPUI-Stack/$ENV{dashed}/g;
  s/GpuiStack/$ENV{camel}/g;
  s/GPUI_STACK/$ENV{upper}/g;
  s/gpui_stack/$ENV{snake}/g;
  s/gpui-stack/$ENV{slug}/g;
'
# the template's own homepage (pages.yml publishes it only in the template's repository) isn't yours: removed, so
# pages.yml publishes your site/
[ ! -d homepage ] || git rm -rq homepage
# this script and its test keep the template's names: they describe the rename itself
skip() { case "$1" in tools/rename.sh | crates/app/tests/rename.rs) return 0 ;; esac; return 1; }
# paths first, so the rewrite below finds each file where it now is
git ls-files -z | while IFS= read -r -d '' f; do
  skip "$f" && continue
  to=$(printf '%s' "$f" | perl -pe "$rewrite")
  [ "$to" = "$f" ] && continue
  mkdir -p "$(dirname "$to")"
  git mv "$f" "$to"
done
git ls-files -z | while IFS= read -r -d '' f; do
  skip "$f" && continue
  case "$f" in LICENSE-* | *.png | *.ico | *.icns) continue ;; esac
  grep -Iq . "$f" 2>/dev/null || continue
  perl -pi -e "$rewrite" "$f"
done
echo "renamed to $name ($slug, $app_id). Next: review git diff, then mise run check."
[ -n "${RENAME_SKIP_BUILD:-}" ] || cargo check --workspace --quiet
