# The Linux smoke and screenshot image (tools/smoke/linux.sh): Ubuntu 24.04 as on CI, lavapipe for Vulkan; Xvfb,
# xdotool and xclip for the real-window smoke (tools/smoke/xvfb.sh),
# desktop-file-utils and xdg-utils for the install smoke (tools/smoke/install.sh).
# Built at the host's own architecture, never emulated. Layers are cached: the apt layer changes only with this file,
# the tools layer only with mise.toml's [tools] table (linux.sh passes just that table in as the build context).
# tools/appimage.sh builds it on ubuntu:22.04 (BASE) to compile the AppImage's binaries against glibc 2.35.
ARG BASE=ubuntu:24.04
FROM $BASE
ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update -qq && apt-get install -y -qq curl git build-essential pkg-config cmake libfontconfig-dev \
    libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev libwayland-dev libvulkan-dev mesa-vulkan-drivers \
    xvfb xauth xdotool xclip imagemagick python3 desktop-file-utils xdg-utils \
    && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL https://mise.run | sh
ENV PATH=/root/.local/bin:/root/.local/share/mise/shims:$PATH
COPY mise.toml /tmp/mise/mise.toml
RUN cd /tmp/mise && mise trust -q && mise install -q
