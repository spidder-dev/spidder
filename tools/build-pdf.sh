#!/usr/bin/env bash
# Regenerate docs/PHASE-0.pdf from docs/PHASE-0.md.
#
# Needs: python3 with `markdown` (pip install markdown) and Google Chrome.
# The PDF is committed, so run this whenever the Markdown changes.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

chrome="$(command -v google-chrome || command -v chromium || command -v chromium-browser)"

python3 -I "$root/tools/md2pdf.py" \
  "$root/docs/PHASE-0.md" "$tmp/phase0.html" "Phase 0 — spidder"

"$chrome" --headless --disable-gpu --no-sandbox --no-pdf-header-footer \
  --print-to-pdf="$root/docs/PHASE-0.pdf" "file://$tmp/phase0.html" 2>/dev/null

echo "wrote docs/PHASE-0.pdf"
