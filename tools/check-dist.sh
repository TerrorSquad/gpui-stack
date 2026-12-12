#!/usr/bin/env bash
# release.yml is dist's output, never edited by hand: `dist generate --check` fails when dist-workspace.toml (or
# .github/build-setup.yml) and the workflow disagree. Run by `mise run check`; skipped where dist isn't installed (it
# is pinned in mise.toml), so a machine without it still checks everything else.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v dist >/dev/null; then
  echo "check-dist: dist isn't installed, release.yml not checked (mise install)" >&2
  exit 0
fi
dist generate --check
