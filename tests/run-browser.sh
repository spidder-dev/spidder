#!/usr/bin/env bash
# Compile the examples and fixtures, then run every tests/browser/*.html page
# in headless Chrome against the real DOM. Exits non-zero if any check fails.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build -q --bin spidderc --bin spidder
for source in examples/*.py tests/fixtures/*.py; do
  ./target/debug/spidderc "$source" --out-dir dist >/dev/null
  # The same app as a release bundle: tree-shaken and minified.
  ./target/debug/spidderc "$source" --out-dir dist/release --release >/dev/null
done
# The whole runtime, minified, for the tests that drive it directly.
./target/debug/spidderc runtime --out-dir dist/release --release >/dev/null

chrome="$(command -v google-chrome || command -v chromium || command -v chromium-browser)"
status=0

# Pages load over http:// from a local server (tests/serve.py), as an app
# would: browsers refuse `fetch` from file:// pages, and the fetch tests need
# slow and failing responses that only a server can give.
port_file="$(mktemp)"
python3 -I tests/serve.py > "$port_file" &
server=$!
trap 'kill "$server" 2>/dev/null; rm -f "$port_file"' EXIT
for _ in $(seq 100); do
  [ -s "$port_file" ] && break
  sleep 0.05
done
base="http://127.0.0.1:$(head -1 "$port_file")"

# Every page runs twice: against the development build, then against the
# release bundles, which must behave identically.
for mode in "" "?release"; do
  for page in tests/browser/*.html; do
    # A wall-clock limit, so a page that never finishes (one that keeps
    # reloading itself, say) fails instead of hanging the run.
    output="$(timeout 180 "$chrome" --headless --disable-gpu --no-sandbox \
      --virtual-time-budget=600000 \
      --dump-dom "$base/$page$mode" 2>/dev/null || true)"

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

# The runtime's Python helpers against CPython's answers, in the source and
# the minified release runtime built above.
echo "== tests/python-semantics.mjs"
node tests/python-semantics.mjs || status=1
# Helpers with statements against CPython's answers, which must be current.
echo "== tests/helpers.mjs"
python3 tools/helpers-oracle.py --check || status=1
node tests/helpers.mjs || status=1
# Source maps: errors in a development build and a release bundle point
# at the Python lines.
echo "== tests/source-maps.mjs"
./target/debug/spidder build tests/fixtures/logic.py --out-dir dist/mapped --no-css --source-map >/dev/null || status=1
node --enable-source-maps tests/source-maps.mjs || status=1
# merge_classes, in the source and the minified release runtime.
echo "== tests/class-merge.mjs"
node tests/class-merge.mjs || status=1
exit "$status"
