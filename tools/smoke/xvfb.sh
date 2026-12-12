#!/usr/bin/env bash
# The real release window under Xvfb, drawn by lavapipe (Mesa's software Vulkan), driven by its keys (never
# coordinates, so a layout change moves nothing here): it opens on a fresh data folder, the welcome put away, makes a
# note, types it, opens Settings and the palette, and quits with its Quit key. A screenshot of each into
# target/smoke/ (x-notes.png, x-note.png, x-settings.png, x-palette.png), in the Light theme, then the
# window again in Dark (x-notes-dark.png). Checks the title, that the note reached notes.json and that Quit ends the
# process. Look at the shots after a run: nothing compares them (tests/smoke.rs compares its own offscreen screens).
# Needs xvfb, xdotool, imagemagick, python3 and mesa-vulkan-drivers. Exits non-zero if a step fails.
set -euo pipefail
cd "$(dirname "$0")/../.."
# a Mac has no Xvfb: the same script in the Linux container (tools/smoke/linux.sh)
[ "$(uname -s)" = Darwin ] && exec tools/smoke/linux.sh smoke
out=target/smoke
# the build folder (the container's is target/linux-<arch>)
tgt=${CARGO_TARGET_DIR:-$PWD/target}
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cargo build -q -p gpui-stack-app --release --bin gpui-stack

lvp=${LVP_ICD:-/usr/share/vulkan/icd.d/lvp_icd.json}
[ -f "$lvp" ] || lvp=$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' | head -1)
[ -n "$lvp" ] || { echo "xvfb: lavapipe not found (install mesa-vulkan-drivers)" >&2; exit 1; }

# runs inside xvfb-run; its own exit code is the script's
cat >"$work/run.sh" <<'INNER'
#!/usr/bin/env bash
set -euo pipefail
app=$1 data=$2 out=$3
fail() { echo "xvfb: $*" >&2; exit 1; }
# a data folder with the welcome put away and the theme set: the desktop's own appearance (System, the default)
# would otherwise pick it
prefs() { printf '{"welcomed":true,"appearance":{"theme":"%s"}}\n' "$1" >"$data/prefs.json"; }
open() {
  "$app" >>"$out/x-app.log" 2>&1 &
  pid=$!
  wid=$(timeout 60 xdotool search --sync --name '^GPUI Stack$' | head -1) || fail "the window never appeared"
  xdotool windowmove "$wid" 0 0 windowsize "$wid" 1280 800 windowfocus --sync "$wid"
  sleep 2
}
shot() { sleep 1; import -window root "$out/$1.png"; }
key() { xdotool key --clearmodifiers "$@"; }
quit() {
  key ctrl+q
  for _ in $(seq 50); do kill -0 "$pid" 2>/dev/null || return 0; sleep 0.1; done
  fail "Quit didn't end the app"
}

mkdir -p "$data"
prefs light
open
name=$(xdotool getwindowname "$wid")
[ "$name" = "GPUI Stack" ] || fail "the window is named '$name'"
shot x-notes
key ctrl+n
xdotool type --delay 20 "A smoke note"
key Return
shot x-note
key ctrl+comma
shot x-settings
key ctrl+k
shot x-palette
key Escape
key ctrl+1
quit
grep -q '"A smoke note"' "$data/notes.json" || fail "the note didn't reach notes.json"

prefs dark
open
shot x-notes-dark
quit
INNER
chmod +x "$work/run.sh"

env -i PATH="$PATH" HOME="$work/home" VK_DRIVER_FILES="$lvp" GPUI_STACK_DATA_DIR="$work/data" \
  XDG_RUNTIME_DIR="$work/run" \
  xvfb-run -a -s '-screen 0 1280x800x24' "$work/run.sh" "$tgt/release/gpui-stack" "$work/data" "$PWD/$out"
echo "xvfb: $out/x-*.png"
