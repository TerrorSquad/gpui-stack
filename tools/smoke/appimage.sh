#!/usr/bin/env bash
# The AppImage under Xvfb, in ubuntu:22.04 and debian:12 containers with lavapipe: the image's binaries load on that
# system's libraries, `--version` and `--help` answer, the window opens (target/smoke/x-appimage-<distro>.png) and
# integrates nothing by itself (no desktop entry, icon or scheme handler until the user asks), `--install-desktop`
# from it writes the image's own path into the entry's Exec, a gpui-stack:// link through xdg-open reaches the one
# window, and `--uninstall-desktop` takes the entry away. No FUSE in a container: everything runs with
# APPIMAGE_EXTRACT_AND_RUN=1, as `--appimage-extract-and-run` does.
#
# Needs Docker. The AppImage is built first when missing (tools/appimage.sh). The run images
# (gpui-stack-appimage-run:<distro>: the distro, its X, Vulkan and font libraries, Xvfb, xdotool, ImageMagick and
# xdg-utils, nothing of the build) are kept between runs, one tag each.
# VK_ICD_FILENAMES beside VK_DRIVER_FILES: 22.04's Vulkan loader (1.3.204) predates the newer name.
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[ -f "target/appimage/GPUI-Stack-$version-x86_64.AppImage" ] || tools/appimage.sh
out=target/smoke
smoke=target/appimage/smoke
mkdir -p "$out"
rm -rf "$smoke"
mkdir -p "$smoke"

# runs inside each container, under xvfb-run, as this machine's user
cat >"$smoke/run.sh" <<'INNER'
#!/usr/bin/env bash
set -euo pipefail
distro=$1 out=/src/target/smoke
title='GPUI Stack'
fail() { echo "appimage[$distro]: $*" >&2; exit 1; }
say() { echo "appimage[$distro]: $*"; }
work=$(mktemp -d)
pids=()
trap 'kill "${pids[@]}" 2>/dev/null || true; wait 2>/dev/null || true; rm -rf "$work"' EXIT
cp /src/target/appimage/GPUI-Stack-*-x86_64.AppImage "$work/"
app=$(ls "$work"/GPUI-Stack-*-x86_64.AppImage)
home=$work/home
mkdir -p "$home/data" "$home/config" "$home/cache" "$home/run" "$work/notes"
chmod 700 "$home/run"
lvp=$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' | head -1)
[ -n "$lvp" ] || fail "lavapipe not found"

export HOME=$home XDG_DATA_HOME=$home/data XDG_CONFIG_HOME=$home/config XDG_CACHE_HOME=$home/cache \
  XDG_RUNTIME_DIR=$home/run XDG_DATA_DIRS=/usr/local/share:/usr/share XDG_CONFIG_DIRS=/etc/xdg \
  GPUI_STACK_DATA_DIR=$work/notes VK_DRIVER_FILES=$lvp VK_ICD_FILENAMES=$lvp BROWSER=false \
  APPIMAGE_EXTRACT_AND_RUN=1 TMPDIR=$work MESA_SHADER_CACHE_DISABLE=true

# the desktop integration an AppImage must not do by itself: a menu entry, an icon, a scheme handler
written() { find "$home/data" "$home/config" -mindepth 1 -not -type d | sort; }
# the app's processes: the runtime (the image's path) and the program it extracted
count() { pgrep -fc "$app|$work/appimage_extracted_" || true; }

# 1. the binaries load on this system's libraries
(cd "$work" && "$app" --appimage-extract >/dev/null)
for b in "$work"/squashfs-root/usr/bin/gpui-stack "$work"/squashfs-root/usr/bin/gpui-stack-cli; do
  missing=$(ldd "$b" | grep 'not found' || true)
  [ -z "$missing" ] || fail "$(basename "$b"): $missing"
done
rm -rf "$work/squashfs-root"

# 2. --version and --help, from the image
v=$("$app" --version) || fail "--version failed"
[ "$v" = "gpui-stack $(basename "$app" | sed 's/^GPUI-Stack-\(.*\)-x86_64.AppImage$/\1/')" ] || fail "--version said '$v'"
"$app" --help | grep -q -- '--install-desktop' || fail "--help doesn't list --install-desktop"
say "$v; --help ok"

# 3. the window
"$app" >"$out/x-appimage-$distro.log" 2>&1 &
pids+=($!)
wid=$(timeout 90 xdotool search --sync --name "^$title\$" | head -1) || fail "the window never appeared"
xdotool windowmove "$wid" 0 0 windowsize "$wid" 1280 800
sleep 4
import -window root "$out/x-appimage-$distro.png"
# a drawn window has a sidebar and text: far from one flat colour
spread=$(convert "$out/x-appimage-$distro.png" -colorspace gray -format '%[fx:int(1000*standard_deviation)]' info:)
[ "$spread" -gt 20 ] || fail "the window looks blank (spread $spread)"
say "window drawn (x-appimage-$distro.png, spread $spread)"

# 4. no desktop integration before the user asks
w=$(written)
[ -z "$w" ] || fail "running it wrote: $w"
say "no menu entry, icon or handler written on first run"

# 5. --install-desktop from the image: the entry runs the AppImage itself
"$app" --install-desktop >/dev/null
entry=$XDG_DATA_HOME/applications/io.github.TerrorSquad.GpuiStack.desktop
[ -f "$entry" ] || fail "no entry at $entry"
desktop-file-validate "$entry" || fail "the entry doesn't validate"
exec_line=$(sed -n 's/^Exec=//p' "$entry")
# bare: 22.04's xdg-open fallback can't run a quoted program (install::exec_arg quotes only when the path needs it)
[ "$exec_line" = "$app %u" ] || fail "the entry's Exec is '$exec_line', not $app %u"
handler=$(xdg-mime query default x-scheme-handler/gpui-stack)
[ "$handler" = io.github.TerrorSquad.GpuiStack.desktop ] || fail "the gpui-stack:// handler is '$handler'"
say "--install-desktop: Exec=$exec_line"

# 6. a link through xdg-open reaches the one window: the second launch hands over and exits
before=$(count)
xdg-open "gpui-stack://open" || fail "xdg-open couldn't open the link"
# xdg-open may return before the program it started does: wait for every launch but the first to be gone
for _ in $(seq 100); do [ "$(count)" -le "$before" ] && break; sleep 0.1; done
[ "$(count)" -le "$before" ] || fail "the second launch was still running after 10 s"
n=$(xdotool search --name "^$title\$" | wc -l)
[ "$n" -eq 1 ] || fail "$n windows named $title, not one"
say "xdg-open: handed to the one window"

# 7. --uninstall-desktop
kill "${pids[@]}" 2>/dev/null || true
wait 2>/dev/null || true
pids=()
"$app" --uninstall-desktop >/dev/null
[ ! -e "$entry" ] || fail "the entry is still there"
say "--uninstall-desktop: the entry is gone"
say ok
INNER
chmod +x "$smoke/run.sh"

for distro in ubuntu:22.04 debian:12; do
  tag=${distro/:/-}
  name=gpui-stack-appimage-run:$tag
  docker build -q -t "$name" --build-arg BASE="$distro" - >/dev/null <<'EOF'
ARG BASE
FROM $BASE
ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update -qq && apt-get install -y -qq libfontconfig1 libxkbcommon-x11-0 libxcb1 libx11-xcb1 \
    libwayland-client0 libvulkan1 mesa-vulkan-drivers xvfb xauth xdotool imagemagick xdg-utils desktop-file-utils \
    procps \
    && rm -rf /var/lib/apt/lists/*
EOF
  # --init: xvfb-run as PID 1 never gets the signal Xvfb sends when ready. Xvfb without Composite has no 32-bit
  # (ARGB) visual, so GPUI takes the 24-bit one: these distros' lavapipe (Mesa 22.3 and 23.2) presents nothing into an
  # ARGB window through its software X11 path, and the window stays black.
  docker run --rm --init --user "$(id -u):$(id -g)" -v "$PWD":/src "$name" \
    xvfb-run -a -s '-screen 0 1280x800x24 -extension Composite' "/src/$smoke/run.sh" "$tag"
done
echo "appimage: $out/x-appimage-ubuntu-22.04.png $out/x-appimage-debian-12.png"
