#!/usr/bin/env bash
# Regenerate docs/PHASE-*.pdf from docs/PHASE-*.md.
#
# Needs: python3 with `markdown` (pip install markdown) and Google Chrome.
# The PDFs are committed, so run this whenever a Markdown doc changes. Docs
# with quoted code are checked against the code first, so a stale doc fails.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

chrome="$(command -v google-chrome || command -v chromium || command -v chromium-browser)"

for doc in "$root"/docs/PHASE-*.md; do
  name="$(basename "$doc" .md)"
  if grep -q "<!-- snippet " "$doc"; then
    python3 -I "$root/tools/sync-doc-snippets.py" "$doc" --check
  fi
  title="$(sed -n 's/^# //p' "$doc" | head -1)"
  python3 -I "$root/tools/md2pdf.py" "$doc" "$tmp/$name.html" "$title — spidder"
  "$chrome" --headless --disable-gpu --no-sandbox --no-pdf-header-footer \
    --print-to-pdf="$root/docs/$name.pdf" "file://$tmp/$name.html" 2>/dev/null
  echo "wrote docs/$name.pdf"
done
