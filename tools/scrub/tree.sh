#!/bin/sh
# `mise run check`'s secret scan: gitleaks over the files git tracks, as staged, with tools/scrub/gitleaks.toml.
# A copy of the index rather than the folder: target/ and other ignored files are gigabytes and never committed.
set -eu
cd "$(git rev-parse --show-toplevel)"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git checkout-index -a --prefix="$tmp/"
cd "$tmp"
exec gitleaks dir --no-banner --redact --config tools/scrub/gitleaks.toml .
