#!/usr/bin/env bash
set -euo pipefail

# Build and flash the firmware. Requires the esp toolchain env to be loaded:
#   . $HOME/export-esp.sh

MODE="${1:-release}"

if [ "$MODE" = "release" ]; then
  cargo run --release
else
  cargo run
fi
