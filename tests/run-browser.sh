#!/usr/bin/env bash
# Compile the examples and fixtures, then run every tests/browser/*.html page
# in headless Chrome against the real DOM. Exits non-zero if any check fails.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build -q --bin spidderc
for source in examples/*.py tests/fixtures/*.py; do
  ./target/debug/spidderc "$source" --out-dir dist >/dev/null
  # The same app as a release bundle: tree-shaken and minified.
  ./target/debug/spidderc "$source" --out-dir dist/release --release >/dev/null
done
# The whole runtime, minified, for the tests that drive it directly.
./target/debug/spidderc runtime --out-dir dist/release --release >/dev/null

chrome="$(command -v google-chrome || command -v chromium || command -v chromium-browser)"
status=0
# Every page runs twice: against the development build, then against the
# release bundles, which must behave identically.
for mode in "" "?release"; do
  for page in tests/browser/*.html; do
    # A wall-clock limit, so a page that never finishes (one that keeps
    # reloading itself, say) fails instead of hanging the run.
    output="$(timeout 180 "$chrome" --headless --disable-gpu --no-sandbox \
      --allow-file-access-from-files --virtual-time-budget=600000 \
      --dump-dom "file://$root/$page$mode" 2>/dev/null || true)"

    # Pull the results block out of the dumped DOM.
    results="$(printf '%s' "$output" | sed -n '/<pre id="results">/,/<\/pre>/p' \
      | sed -e 's/<[^>]*>//g' -e 's/&quot;/"/g' -e 's/&gt;/>/g' -e 's/&lt;/</g' -e 's/&amp;/\&/g')"

    echo "== $page$mode"
    printf '%s\n' "$results"
    case "$results" in
      *"RESULT: ALL PASSED"*) ;;
      "") echo "FAIL  the page did not finish (timed out or reloaded itself)"; status=1 ;;
      *) status=1 ;;
    esac
  done
done
exit "$status"
