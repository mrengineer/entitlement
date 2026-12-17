#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
command -v git >/dev/null || { echo "Install git: sudo apt install git"; exit 1; }
if [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
command -v cargo >/dev/null || { echo "Rust/Cargo required: https://rustup.rs"; exit 1; }
if [[ "${1:-}" != "--updated" ]]; then
  echo "Updating repository..."
  git pull --ff-only
  exec bash "$PWD/run.sh" --updated "$@"
fi
shift
echo "Building release binary..."
cargo build --release
echo "Starting entitlement-lab..."
exec ./target/release/entitlement-lab "$@"
