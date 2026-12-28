#!/usr/bin/env python3
"""Write LICENSE-THIRD-PARTY: the licences of what Tailwind inside spidder is made of.

    python3 tools/third-party-licences.py            write the file
    python3 tools/third-party-licences.py --check    fail if it is out of date

It lists every package that the `tailwind-inside` feature adds to the program,
on any of the systems spidder is published for: `cargo tree` with the feature,
less `cargo tree` without it. Packages that only run while spidder is compiled
are not in the program, so they are not listed.

Maturin puts the file in every wheel and source package, beside LICENSE.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = ROOT / "LICENSE-THIRD-PARTY"
FEATURE = "tailwind-inside"
# What release.yml publishes for.
SYSTEMS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
]
# Lightning CSS has two version numbers, and no file of its own in one package.
ALSO_AT = {"lightningcss": "https://github.com/parcel-bundler/lightningcss/tree/v1.33.0"}

INTRODUCTION = f"""\
spidder is under the MIT licence: see LICENSE.

spidder can be built with Tailwind CSS inside it (the `{FEATURE}` feature
of its compiler, off unless this package was built with it). It then contains
the works below. Each is unchanged, and stays under its own licence.

The packages on PyPI are built without that feature so far.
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


def in_program(*features: str) -> set[tuple[str, str]]:
    """The name and version of every package in the program, on some system."""
    found = set()
    for system in SYSTEMS:
        tree = cargo("tree", "--locked", "--package", "spidder-compiler", "--target", system, "--edges", "normal,no-proc-macro", "--prefix", "none", *features)
        for line in tree.splitlines():
            if line:
                name, version = line.split()[:2]
                found.add((name, version.removeprefix("v")))
    return found


def licence_of(package: dict) -> tuple[str, str]:
    """The licence spidder uses `package` under, and its text."""
    folder = Path(package["manifest_path"]).parent
    choices = package["license"].replace("/", " OR ").split(" OR ")
    licence = next((ours for ours in ("MIT", "Zlib", "MPL-2.0") if ours in choices), None)
    if licence is None:
        sys.exit(f"{package['name']} is under {package['license']}: check that spidder can ship it, then add it here")
    # rquickjs's packages share one file, in the first of them.
    if package["name"] in ("rquickjs-core", "rquickjs-sys"):
        folder = folder.with_name(folder.name.replace(package["name"], "rquickjs"))
    for name in ("LICENSE-MIT", "LICENSE", "LICENSE.md", "LICENSE.txt"):
        if (folder / name).exists():
            return licence, (folder / name).read_text(encoding="utf-8").strip()
    if licence == "MPL-2.0":
        return licence, ""
    sys.exit(f"{package['name']} has no licence file: find its text")


def written() -> str:
    packages = {(package["name"], package["version"]): package for package in json.loads(cargo("metadata", "--locked", "--all-features", "--format-version", "1"))["packages"]}
    added = sorted(in_program("--features", FEATURE) - in_program())

    # The same text is shown once, with everything that is under it.
    others: dict[str, list[str]] = {}
    mpl: list[str] = []
    mpl_text = ""
    for name, version in added:
        licence, text = licence_of(packages[name, version])
        if licence == "MPL-2.0":
            mpl.append(f"{name} {version}\n    https://static.crates.io/crates/{name}/{name}-{version}.crate")
            if name in ALSO_AT:
                mpl.append(f"    {ALSO_AT[name]}")
            mpl_text = mpl_text or text
        else:
            others.setdefault(text, []).append(f"{name} {version}")

    engine = Path(packages["rquickjs-sys", dict(added)["rquickjs-sys"]]["manifest_path"]).parent / "quickjs/LICENSE"
    others[engine.read_text(encoding="utf-8").strip()] = ["QuickJS (quickjs-ng), the JavaScript engine in rquickjs-sys"]
    browser = ROOT / "crates/spidder-compiler/vendor/tailwindcss-browser-LICENSE"
    tailwind = others.setdefault(browser.read_text(encoding="utf-8").strip(), [])
    tailwind.append("Tailwind CSS's in-browser compiler, @tailwindcss/browser (in every build: `spidder dev` serves it)")

    parts = [INTRODUCTION, MPL + "\n" + "\n".join(mpl) + "\n", "Under the MIT licence, or the Zlib licence, which is like it\n===========================================================\n"]
    parts += [f"{RULE}\n" + "\n".join(names) + f"\n{RULE}\n\n{text}\n" for text, names in sorted(others.items(), key=lambda item: item[1])]
    parts.append(f"The Mozilla Public License 2.0\n==============================\n\n{mpl_text}\n")
    return "\n".join(line.rstrip() for line in "\n\n".join(parts).splitlines()) + "\n"


if __name__ == "__main__":
    text = written()
    if "--check" not in sys.argv:
        FILE.write_text(text, encoding="utf-8")
    elif not FILE.exists() or FILE.read_text(encoding="utf-8") != text:
        sys.exit("LICENSE-THIRD-PARTY is out of date: run python3 tools/third-party-licences.py")
