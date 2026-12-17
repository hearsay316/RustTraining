#!/usr/bin/env bash
# One-click local preview: build every book, serve http://localhost:3000
# and open the browser. Books are rebuilt automatically when a source file
# changes. Press Ctrl+C to stop.
# Usage: scripts/preview.sh
set -euo pipefail

cd "$(dirname "$0")/.."
cargo xtask serve --open
