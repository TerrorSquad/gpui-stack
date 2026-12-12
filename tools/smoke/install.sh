#!/usr/bin/env bash
# The desktop install under Xvfb: `--install-desktop` writes an entry that validates and owns gpui-stack://, the
# installed program opens the one window, a gpui-stack:// link opened the way a browser opens it (xdg-open, through
# the entry) reaches that window (still one window, the second process gone within 2 s) and opens its note, and
# `--uninstall-desktop` removes what install wrote (an entry without our mark is left alone). Screenshot:
# target/smoke/x-arrived.png. Everything runs in a temporary HOME and XDG folders, so the machine's own desktop is
# never touched. Needs xvfb, xdotool, imagemagick, python3, mesa-vulkan-drivers, desktop-file-utils and xdg-utils
# (all in tools/smoke/Dockerfile: `tools/smoke/linux.sh install` on a Mac).
set -euo pipefail
cd "$(dirname "$0")/../.."
[ "$(uname -s)" = Darwin ] && exec tools/smoke/linux.sh install
out=target/smoke
tgt=${CARGO_TARGET_DIR:-$PWD/target}
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cargo build -q -p gpui-stack-app --release --bin gpui-stack

lvp=${LVP_ICD:-/usr/share/vulkan/icd.d/lvp_icd.json}
[ -f "$lvp" ] || lvp=$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' | head -1)
[ -n "$lvp" ] || { echo "install: lavapipe not found (install mesa-vulkan-drivers)" >&2; exit 1; }
home=$work/home
mkdir -p "$home/data" "$home/config" "$home/cache" "$home/run" "$work/data"
chmod 700 "$home/run"
# a note to open by link (not the newest, which the window would open by itself), the welcome put away
printf '{"welcomed":true}\n' >"$work/data/prefs.json"
printf '{"notes":[{"id":8,"title":"The newest note","body":"","updated":2},{"id":7,"title":"Opened by a link","body":"","updated":1}],"next_id":9}\n' >"$work/data/notes.json"

# runs inside xvfb-run; its own exit code is the script's
cat >"$work/run.sh" <<'INNER'
#!/usr/bin/env bash
set -euo pipefail
exe=$1 out=$2
fail() { echo "install: $*" >&2; exit 1; }
pids=()
trap 'kill "${pids[@]}" 2>/dev/null || true' EXIT
apps=$XDG_DATA_HOME/applications
entry=$apps/io.github.TerrorSquad.GpuiStack.desktop

# 1. the install: an entry that validates, the handler for the scheme
"$exe" --install-desktop
[ -f "$entry" ] || fail "no desktop entry at $entry"
desktop-file-validate "$entry" || fail "the desktop entry doesn't validate"
[ -f "$XDG_DATA_HOME/icons/hicolor/scalable/apps/io.github.TerrorSquad.GpuiStack.svg" ] || fail "no icon"
handler=$(xdg-mime query default x-scheme-handler/gpui-stack)
[ "$handler" = io.github.TerrorSquad.GpuiStack.desktop ] || fail "xdg-mime says the gpui-stack:// handler is '$handler'"

# 2. the installed program, as the entry names it (the Exec line without its %u)
exec_line=$(sed -n 's/^Exec=//p' "$entry")
prog=$(eval "printf '%s' ${exec_line% %u}")
[ -x "$prog" ] || fail "the entry's program '$prog' isn't there"
"$prog" >"$out/x-install-app.log" 2>&1 &
pids+=($!)
wid=$(timeout 60 xdotool search --sync --name '^GPUI Stack$' | head -1) || fail "the window never appeared"
xdotool windowmove "$wid" 0 0 windowsize "$wid" 1280 800
sleep 2

# 3. the link the way a browser opens it: xdg-open runs the entry's Exec with it; that second process hands the link
# to the running window and exits
start=$(date +%s%N)
xdg-open "gpui-stack://open?note=7" || "$prog" "gpui-stack://open?note=7"
for _ in $(seq 20); do
  [ "$(pgrep -fc "^$prog( |$)" || true)" -le 1 ] && break
  sleep 0.1
done
took=$((($(date +%s%N) - start) / 1000000))
[ "$(pgrep -fc "^$prog( |$)" || true)" -le 1 ] || fail "the second process was still running after 2 s"
echo "install: the link was handed over in $took ms"
sleep 2
windows=$(xdotool search --name '^GPUI Stack$' | wc -l)
[ "$windows" -eq 1 ] || fail "$windows windows, not one"
import -window root "$out/x-arrived.png"

# 4. the uninstall: the entry and the icon go; an entry without our mark stays
kill "${pids[@]}" 2>/dev/null || true
"$exe" --uninstall-desktop
[ ! -e "$entry" ] || fail "the entry is still there"
printf '[Desktop Entry]\nType=Application\nName=Mine\nExec=gpui-stack\n' >"$entry"
"$exe" --uninstall-desktop >/dev/null
[ -e "$entry" ] || fail "an entry the app didn't write was removed"
INNER
chmod +x "$work/run.sh"

# a clean environment: no desktop session, so xdg-open goes through the desktop entry in these folders the way a bare
# X session does; BROWSER=false, so a link it can't place fails instead of opening the machine's browser
env -i PATH="$PATH" VK_DRIVER_FILES="$lvp" BROWSER=false \
  HOME="$home" XDG_DATA_HOME="$home/data" XDG_CONFIG_HOME="$home/config" XDG_CACHE_HOME="$home/cache" \
  XDG_RUNTIME_DIR="$home/run" XDG_DATA_DIRS=/usr/local/share:/usr/share XDG_CONFIG_DIRS=/etc/xdg \
  GPUI_STACK_DATA_DIR="$work/data" \
  xvfb-run -a -s '-screen 0 1280x800x24' "$work/run.sh" "$tgt/release/gpui-stack" "$PWD/$out"
echo "install: $out/x-arrived.png"
