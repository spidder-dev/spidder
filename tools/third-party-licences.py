#!/usr/bin/env python3
"""Write LICENSE-THIRD-PARTY: the licences of what is inside spidder's program.

    python3 tools/third-party-licences.py            write the file
    python3 tools/third-party-licences.py --check    fail if it is out of date

It lists every Rust package in the program, on any of the systems spidder is
published for, and what comes with them. Packages that only run while spidder
is compiled are not in the program, so they are not listed.

Maturin puts the file in every wheel and source package, beside LICENSE.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = ROOT / "LICENSE-THIRD-PARTY"
# What release.yml publishes for.
SYSTEMS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
]
# Texts that a package leaves out. `ruff.txt` is the LICENSE of ruff's repository
# at the commit its packages were made from, and has more notices for them.
TEXTS = ROOT / "tools/licences"
RUFF_COMMIT = "a7ba68b4919e56b6af949a42b2da38fe4eec67a9"
# Lightning CSS has two version numbers.
ALSO_AT = {"lightningcss": "https://github.com/parcel-bundler/lightningcss/tree/v1.33.0"}

INTRODUCTION = """\
spidder is under the MIT licence: see LICENSE.

Its program contains the works below. Each is unchanged, and stays under its
own licence.
"""

MPL = """\
Under the Mozilla Public License 2.0
====================================

The source code of each, in exactly the version used, is at the address given.
None of these files is changed. The text of the licence is at the end.
"""

# The licence text everyone has to be shown once.
RULE = "-" * 72


def cargo(*args: str) -> str:
    return subprocess.run(["cargo", *args], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def in_program() -> set[tuple[str, str]]:
    """The name and version of every package in the program, on some system."""
    found = set()
    for system in SYSTEMS:
        tree = cargo("tree", "--locked", "--package", "spidder-compiler", "--target", system, "--edges", "normal,no-proc-macro", "--prefix", "none")
        for line in tree.splitlines():
            # spidder's own is the first.
            if line and not line.startswith("spidder-compiler "):
                name, version = line.split()[:2]
                found.add((name, version.removeprefix("v")))
    return found


def licence_of(package: dict) -> tuple[str, str]:
    """The licence spidder uses `package` under, and its text."""
    name, folder = package["name"], Path(package["manifest_path"]).parent
    # `(MIT OR Apache-2.0) AND Unicode-3.0`: the second is for its tables.
    choices, _, tables = package["license"].partition(" AND ")
    licence = next((ours for ours in ("MIT", "Zlib", "BSL-1.0", "MPL-2.0") if ours in re.split(r" OR |/|[()]", choices)), None)
    if licence is None or tables not in ("", "Unicode-3.0", "Unicode-DFS-2016"):
        sys.exit(f"{name} is under {package['license']}: check that spidder can ship it, then add it here")
    if name.startswith("ruff_") and name != "ruff_unicode_names2":
        if json.loads((folder / ".cargo_vcs_info.json").read_text(encoding="utf-8"))["git"]["sha1"] != RUFF_COMMIT:
            sys.exit("ruff has a new version: update tools/licences/ruff.txt, and RUFF_COMMIT here")
        return licence, (TEXTS / "ruff.txt").read_text(encoding="utf-8").strip()
    # rquickjs's packages share one file, in the first of them.
    if name in ("rquickjs-core", "rquickjs-sys"):
        folder = folder.with_name(folder.name.replace(name, "rquickjs"))
    files = ("LICENSE-MIT", "LICENSE-MIT.md", "LICENSE-BOOST", "LICENSE", "LICENSE.md", "LICENSE.txt")
    file = next((folder / file for file in files if (folder / file).exists()), None)
    if file is None and licence != "MPL-2.0":
        sys.exit(f"{name} has no licence file: find its text")
    text = file.read_text(encoding="utf-8").strip() if file else ""
    if tables:
        unicode = folder / "LICENSE-UNICODE" if tables == "Unicode-3.0" else TEXTS / f"{tables}.txt"
        text += f"\n\nIts Unicode tables are under this licence:\n\n{unicode.read_text(encoding='utf-8').strip()}"
    return licence, text


def written() -> str:
    packages = {(package["name"], package["version"]): package for package in json.loads(cargo("metadata", "--locked", "--format-version", "1"))["packages"]}
    contents = sorted(in_program())

    # The same text is shown once, with everything that is under it.
    others: dict[str, list[str]] = {}
    mpl: list[str] = []
    mpl_text = ""
    for name, version in contents:
        licence, text = licence_of(packages[name, version])
        if licence == "MPL-2.0":
            mpl.append(f"{name} {version}\n    https://static.crates.io/crates/{name}/{name}-{version}.crate")
            if name in ALSO_AT:
                mpl.append(f"    {ALSO_AT[name]}")
            mpl_text = mpl_text or text
        else:
            others.setdefault(text, []).append(f"{name} {version}")

    engine = Path(packages["rquickjs-sys", dict(contents)["rquickjs-sys"]]["manifest_path"]).parent / "quickjs/LICENSE"
    others[engine.read_text(encoding="utf-8").strip()] = ["QuickJS (quickjs-ng), the JavaScript engine in rquickjs-sys"]
    browser = ROOT / "crates/spidder-compiler/vendor/tailwindcss-browser-LICENSE"
    tailwind = others.setdefault(browser.read_text(encoding="utf-8").strip(), [])
    tailwind.append("Tailwind CSS's in-browser compiler, @tailwindcss/browser")

    parts = [INTRODUCTION, MPL + "\n" + "\n".join(mpl) + "\n", "Under the MIT licence, or one like it (Zlib, Boost, Unicode)\n============================================================\n"]
    parts += [f"{RULE}\n" + "\n".join(names) + f"\n{RULE}\n\n{text}\n" for text, names in sorted(others.items(), key=lambda item: item[1])]
    parts.append(f"The Mozilla Public License 2.0\n==============================\n\n{mpl_text}\n")
    return "\n".join(line.rstrip() for line in "\n\n".join(parts).splitlines()) + "\n"


if __name__ == "__main__":
    text = written()
    if "--check" not in sys.argv:
        FILE.write_text(text, encoding="utf-8")
    elif not FILE.exists() or FILE.read_text(encoding="utf-8") != text:
        sys.exit("LICENSE-THIRD-PARTY is out of date: run python3 tools/third-party-licences.py")
