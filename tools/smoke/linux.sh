#!/usr/bin/env bash
# tests/smoke.rs in an Ubuntu 24.04 container (ubuntu-latest's base, with lavapipe as on CI), for a Mac, where the
# headless window can't start off the main thread (docs/lessons.md). `tools/smoke/linux.sh` checks the screens against
# tests/screens/linux/; `tools/smoke/linux.sh update` approves what they draw now (review `git diff --stat` and the
# PNGs). Needs Docker (OrbStack, Docker Desktop). The packages and toolchain are in the image
# `gpui-stack-smoke` (tools/smoke/Dockerfile, layer-cached); builds go to target/linux-<arch>/ (native: arm64 on Apple silicon, never emulated), so reruns only compile
# what changed. Never `--platform linux/amd64` on Apple silicon: emulated builds are many times slower.
set -euo pipefail
cd "$(dirname "$0")/../.."
shots=""
[ "${1:-}" = update ] && shots=update
run='mise trust -q && mise exec -- cargo nextest run -p gpui-stack-app --test smoke'
# One fixed tag, rebuilt every run from the layer cache; the context is only mise.toml's [tools] table, so other
# mise.toml edits never rebuild the toolchain layer (docs/lessons.md).
image=gpui-stack-smoke
ctx=target/smoke-image
mkdir -p "$ctx"
awk '/^\[/{p=($0=="[tools]")} p' mise.toml > "$ctx/mise.toml"
docker build -q -t "$image" -f tools/smoke/Dockerfile "$ctx" >/dev/null
docker run --rm -v "$PWD":/src -w /src -v gpui-stack-cargo:/root/.cargo/registry \
  -e CARGO_TARGET_DIR=/src/target/linux-$(uname -m) -e CI=1 -e GPUI_STACK_SHOTS="$shots" \
  "$image" bash -euc "$run"
