#!/usr/bin/env bash
# tests/smoke.rs in an Ubuntu 24.04 container (ubuntu-latest's base, with lavapipe as on CI), for a Mac, where the
# headless window can't start off the main thread (docs/lessons.md). `tools/smoke/linux.sh` checks the screens against
# tests/screens/linux/; `tools/smoke/linux.sh update` approves what they draw now (review `git diff --stat` and the
# PNGs). Needs Docker (OrbStack, Docker Desktop). The packages and toolchain are baked once into the image
# `gpui-stack-smoke` (rebuilt when mise.toml or this file changes); builds go to target/linux-<arch>/ (native: arm64 on Apple silicon, never emulated), so reruns only compile
# what changed. Never `--platform linux/amd64` on Apple silicon: emulated builds are many times slower.
set -euo pipefail
cd "$(dirname "$0")/../.."
shots=""
[ "${1:-}" = update ] && shots=update
run='mise trust -q && mise exec -- cargo nextest run -p gpui-stack-app --test smoke'
image="gpui-stack-smoke-$(uname -m):$(cat mise.toml tools/smoke/linux.sh | shasum | cut -c1-12)"
if ! docker image inspect "$image" >/dev/null 2>&1; then
  docker build -t "$image" -f - . <<'EOF'
FROM ubuntu:24.04
RUN apt-get update -qq && apt-get install -y -qq curl git build-essential pkg-config cmake libfontconfig-dev \
    libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev libwayland-dev libvulkan-dev mesa-vulkan-drivers \
    && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL https://mise.run | sh
ENV PATH=/root/.local/bin:/root/.local/share/mise/shims:$PATH
COPY mise.toml /tmp/mise/mise.toml
RUN cd /tmp/mise && mise trust -q && mise install -q
EOF
fi
docker run --rm -v "$PWD":/src -w /src -v gpui-stack-cargo:/root/.cargo/registry \
  -e CARGO_TARGET_DIR=/src/target/linux-$(uname -m) -e CI=1 -e GPUI_STACK_SHOTS="$shots" \
  "$image" bash -euc "$run"
