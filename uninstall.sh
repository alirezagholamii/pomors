#!/usr/bin/env bash
set -euo pipefail

case "$(uname -s)" in
  Darwin|Linux) ;;
  *) printf 'Pomors uninstaller supports macOS and Linux.\n' >&2; exit 1 ;;
esac

binary="${CARGO_HOME:-$HOME/.cargo}/bin/pomors"
if [[ -f "$binary" ]]; then
  rm -- "$binary"
  printf 'Removed %s\n' "$binary"
else
  printf 'Pomors binary was not found at %s\n' "$binary"
fi
printf 'Session history was left in your user configuration directory.\n'
