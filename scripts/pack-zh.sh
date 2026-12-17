#!/usr/bin/env bash
# One-click packaging of the Chinese editions (EPUB + PDF) into dist/.
# Diagrams are rendered online, so this needs internet access.
# PDF needs Chrome, Edge or Chromium installed.
# Usage: scripts/pack-zh.sh
set -euo pipefail

cd "$(dirname "$0")/.."
cargo xtask pack --zh
