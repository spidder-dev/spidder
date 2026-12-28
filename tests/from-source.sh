#!/bin/sh
# pip installs spidder from its source package, on a system with Python and
# nothing else, and a new app builds with the right CSS. Run in a container by
# .github/workflows/tailwind.yml, with the repository at /spidder.
#
# First with Rust but no C compiler, to show whether spidder needs one: Rust
# itself does on Linux, to put a program together. Then with one.

set -eu

if command -v apk > /dev/null; then
  apk add --quiet --no-progress curl libgcc libstdc++
  compiler="apk add --quiet --no-progress gcc musl-dev"
else
  apt-get -qq update && apt-get -qq install --yes curl > /dev/null
  compiler="apt-get -qq install --yes gcc libc6-dev"
fi
curl --proto '=https' --silent --show-error --fail https://sh.rustup.rs | sh -s -- -y -q --profile minimal
. "$HOME/.cargo/env"

if pip install --quiet --no-binary spidder /spidder/dist/spidder-*.tar.gz > without-compiler.log 2>&1; then
  needs="needs no C compiler"
  pip uninstall --quiet --yes spidder
else
  needs="needs a C compiler"
  grep -m 3 -i "linker\|not found\|failed to find tool" without-compiler.log || tail -n 20 without-compiler.log
fi

$compiler > /dev/null
started=$(date +%s)
pip install --quiet --no-binary spidder /spidder/dist/spidder-*.tar.gz
echo "::notice title=Tailwind: from source ($IMAGE)::$needs, and takes $(($(date +%s) - started)) seconds to install"

# The CSS is Tailwind's own program's, and is made where nothing can be downloaded.
spidder new app && cd app
HTTPS_PROXY=http://127.0.0.1:9 spidder build --no-prerender --no-inline --out-dir ours
[ -s ours/styles.css ]
case "$IMAGE" in *alpine) name=tailwindcss-linux-x64-musl ;; *) name=tailwindcss-linux-x64 ;; esac
version=$(sed -n 's/^pub const VERSION: &str = "\(.*\)";/\1/p' /spidder/crates/spidder-compiler/src/cli/tailwind.rs)
curl --silent --show-error --fail --location --remote-name "https://github.com/tailwindlabs/tailwindcss/releases/download/v$version/$name"
grep "  $name\$" /spidder/tests/tailwindcss.sha256 | sha256sum -c
chmod +x "$name"
SPIDDER_TAILWIND="$PWD/$name" spidder build --no-prerender --no-inline --out-dir official
cmp ours/styles.css official/styles.css
