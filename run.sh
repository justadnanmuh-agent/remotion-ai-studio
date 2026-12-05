#!/usr/bin/env bash
# remot2 Linux/Ubuntu portable launcher — Created by justadnan
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ARCH="$(uname -m)"

case "$ARCH" in
  x86_64|amd64) BIN="$DIR/bin/remot2-linux-x64" ;;
  aarch64|arm64) BIN="$DIR/bin/remot2-linux-arm64" ;;
  *)
    echo "[ERROR] Unsupported Linux architecture: $ARCH" >&2
    exit 1
    ;;
esac

if [ ! -f "$BIN" ]; then
  echo "[ERROR] Binary not found: $BIN" >&2
  echo "Build on Linux/WSL with: cargo build --release && mkdir -p bin && cp target/release/remot2 $BIN" >&2
  exit 1
fi

chmod +x "$BIN"
exec "$BIN" "$@"
