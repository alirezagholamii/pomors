#!/usr/bin/env bash
set -euo pipefail

case "$(uname -s)" in
  Darwin|Linux) ;;
  *) printf 'Pomors installer supports macOS and Linux.\n' >&2; exit 1 ;;
esac

if ! command -v cargo >/dev/null 2>&1; then
  printf 'Rust and Cargo are required. Install them from https://rustup.rs/ first.\n' >&2
  exit 1
fi

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cargo install --path "$script_dir" --force
printf 'Installed pomors. Ensure %s/bin is on your PATH.\n' "${CARGO_HOME:-$HOME/.cargo}"
