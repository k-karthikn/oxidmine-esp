#!/usr/bin/env bash
set -euo pipefail

# Bootstrap the Espressif Rust toolchain for oxidmine-esp (CachyOS/Arch).
# Review before running.

echo "==> Installing espup + espflash (cargo)"
cargo install espup espflash --locked

echo "==> Installing Espressif toolchain via espup"
espup install

echo
echo "Done. Load the ESP environment in your shell:"
echo "  . \$HOME/export-esp.sh"
echo
echo "Then confirm the connected board:"
echo "  espflash board-info"
