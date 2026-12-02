#!/usr/bin/env bash
# Makes the template yours, in one command:
#
#   tools/rename.sh "My App" my-app io.github.me.MyApp [me/my-app]
#
# 1. the name people see ("GPUI Stack"), 2. the slug: binary, crate prefix, URL scheme, folder and env prefix
# ("gpui-stack" -> crates my-app-core/-app/-cli, `my-app://`, MY_APP_*), 3. the reverse-DNS app id (desktop file,
# macOS bundle id), 4. optionally the GitHub owner/repo (links, the update check's releases URL).
# It rewrites every tracked text file (git ls-files), then checks the build. Run it once, on a clean tree.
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
export name slug snake upper camel app_id repo
git ls-files -z | while IFS= read -r -d '' f; do
  case "$f" in LICENSE-* | *.png | *.ico | *.icns | tools/rename.sh) continue ;; esac
  grep -Iq . "$f" 2>/dev/null || continue
  perl -pi -e '
    s/io\.github\.TerrorSquad\.GpuiStack/$ENV{app_id}/g;
    s/TerrorSquad\/gpui-stack/$ENV{repo}/g if $ENV{repo};
    s/GPUI Stack/$ENV{name}/g;
    s/GpuiStack/$ENV{camel}/g;
    s/GPUI_STACK/$ENV{upper}/g;
    s/gpui_stack/$ENV{snake}/g;
    s/gpui-stack/$ENV{slug}/g;
  ' "$f"
done
echo "renamed to $name ($slug, $app_id). Next: review git diff, then mise run check."
cargo check --workspace --quiet
