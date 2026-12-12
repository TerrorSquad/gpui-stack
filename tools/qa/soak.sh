#!/usr/bin/env bash
# A soak: one long seeded monkey walk in release, sampling the process's memory, open file descriptors and threads;
# it fails when they end higher than after warm-up by more than tests/qa/monkey.rs's SOAK_* bounds.
#   mise run soak                        30 minutes, seed 1
#   mise run soak -- --minutes 5 --seed 7 --every 200
# Linux only (/proc); the `monkey` nextest profile kills a run at 4 hours. Nothing else should be building meanwhile.
set -euo pipefail
minutes=30 seed=1 every=500
while [ $# -gt 0 ]; do
  case "$1" in
    --minutes) minutes="$2"; shift 2 ;;
    --seed) seed="$2"; shift 2 ;;
    --every) every="$2"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
cd "$(dirname "$0")/../.."
SOAK_MINUTES=$minutes SOAK_SEED=$seed SOAK_EVERY=$every \
  cargo nextest run -p gpui-stack-app --test it --release --no-capture --profile monkey \
  -E 'test(=qa::monkey::monkey_soak)' --run-ignored only
