#!/usr/bin/env bash
# Compile the fixtures and run the conditional-rendering tests in headless
# Chrome, against the real DOM. Exits non-zero if any check fails.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build -q --bin spidderc
./target/debug/spidderc examples/toggle.py --out-dir dist >/dev/null
./target/debug/spidderc tests/fixtures/nested.py --out-dir dist >/dev/null

chrome="$(command -v google-chrome || command -v chromium || command -v chromium-browser)"
output="$("$chrome" --headless --disable-gpu --no-sandbox \
  --allow-file-access-from-files --virtual-time-budget=20000 \
  --dump-dom "file://$root/tests/browser/conditional.html" 2>/dev/null)"

# Pull the results block out of the dumped DOM.
results="$(printf '%s' "$output" | sed -n '/<pre id="results">/,/<\/pre>/p' \
  | sed -e 's/<[^>]*>//g' -e 's/&quot;/"/g' -e 's/&gt;/>/g' -e 's/&lt;/</g' -e 's/&amp;/\&/g')"

printf '%s\n' "$results"
case "$results" in
  *"RESULT: ALL PASSED"*) exit 0 ;;
  *) exit 1 ;;
esac
