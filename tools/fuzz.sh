#!/usr/bin/env bash
# One fuzz target on nightly: tools/fuzz.sh <target> [seconds]. Nightly and cargo-fuzz come from rustup and
# `cargo install cargo-fuzz`, never mise.toml (fuzz/ is outside the workspace).
set -euo pipefail
target=${1:?usage: tools/fuzz.sh <target> [seconds]}
seconds=${2:-60}
cd "$(dirname "$0")/../fuzz"
mkdir -p "corpus/$target"
# macOS: Apple's linker can't link some crates' static constructors under AddressSanitizer ("initializer pointer
# has no target", https://github.com/dtolnay/inventory/issues/90), so runs there go without it; Linux keeps ASan
sanitizer=()
[[ $(uname) == Darwin ]] && sanitizer=(-s none)
# sccache can't cache the sanitizer builds' flags usefully
RUSTC_WRAPPER="" exec cargo +nightly fuzz run ${sanitizer[@]+"${sanitizer[@]}"} "$target" "corpus/$target" "seeds/$target" \
  -- -max_total_time="$seconds"
