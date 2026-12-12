#!/usr/bin/env bash
# Take a new copy of spidder.ui from https://github.com/spidder-dev/components,
# where the components are developed, one file each. Its tools/bundle.py joins
# them into crates/spidder-compiler/library/spidder_ui.py: the copy built into
# the compiler, used when the spidder-ui package is not installed beside it
# (cargo builds, the tests). Installed users get the package from PyPI.
#
#   tools/sync-components.sh              the components' main branch
#   tools/sync-components.sh v0.5.0       a tag, branch or commit there
#   COMPONENTS_REPO=~/components tools/sync-components.sh
#                                         a local checkout, as it is on disk
#
# Then run the tests (cargo test, ./tests/run-browser.sh) and commit the file.
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
out="$here/crates/spidder-compiler/library/spidder_ui.py"
url="https://github.com/spidder-dev/components.git"

if [[ -n "${COMPONENTS_REPO:-}" ]]; then
  if [[ $# -gt 0 ]]; then
    echo "error: give a ref or COMPONENTS_REPO, not both" >&2
    exit 1
  fi
  src="$COMPONENTS_REPO"
else
  ref="${1:-main}"
  src="$(mktemp -d)"
  trap 'rm -rf "$src"' EXIT
  git clone --quiet "$url" "$src"
  git -C "$src" -c advice.detachedHead=false checkout --quiet "$ref"
fi

if [[ ! -f "$src/tools/bundle.py" ]]; then
  echo "error: $src is not a checkout of spidder-dev/components" >&2
  exit 1
fi

python3 "$src/tools/bundle.py" --out "$out"
head -n 1 "$out"
git -C "$here" diff --stat -- "$out"
