#!/usr/bin/env bash
# One-click packaging of every book, English and Chinese (EPUB + PDF), into dist/.
# Diagrams are rendered online, so this needs internet access.
# PDF needs Chrome, Edge or Chromium installed.
# Usage: scripts/pack-all.sh
set -euo pipefail

cd "$(dirname "$0")/.."
cargo xtask pack
