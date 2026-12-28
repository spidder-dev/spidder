#!/usr/bin/env python3
"""Copy Tailwind's class finder into crates/, or check that the copy is exact.

    python3 tools/tailwind-finder.py            copy it, from the release that
                                                VERSION in tailwind.rs names
    python3 tools/tailwind-finder.py --check    fail if a file differs

Tailwind publishes the finder as a part of a larger package, which reads files
and folders too and brings 30 more packages with it. These files are the part
that finds class names in a text, exactly as Tailwind has them. What spidder
wrote around them is in OURS below.
"""

import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRATES = ROOT / "crates"
VERSION = re.search(r'VERSION: &str = "(.*?)"', (CRATES / "spidder-compiler/src/cli/tailwind.rs").read_text(encoding="utf-8")).group(1)

# Where each folder's files come from, in Tailwind's repository.
COPIED = {"tailwind-finder": "crates/oxide", "classification-macros": "crates/classification-macros"}
OURS = {
    "tailwind-finder/Cargo.toml",
    "tailwind-finder/README.md",
    "tailwind-finder/src/lib.rs",
    "tailwind-finder/src/extractor/pre_processors/mod.rs",
    "classification-macros/Cargo.toml",
    "classification-macros/README.md",
}


def tailwinds(path: str) -> bytes:
    url = f"https://raw.githubusercontent.com/tailwindlabs/tailwindcss/v{VERSION}/{path}"
    with urllib.request.urlopen(url, timeout=30) as answer:
        return answer.read()


wrong = []
count = 0
for folder, source in COPIED.items():
    if f'version = "{VERSION}"' not in (CRATES / folder / "Cargo.toml").read_text(encoding="utf-8"):
        wrong.append(f"crates/{folder}/Cargo.toml: its version is not {VERSION}")
    for file in sorted((CRATES / folder).rglob("*")):
        name = file.relative_to(CRATES).as_posix()
        if not file.is_file() or name in OURS:
            continue
        # The licence is the whole repository's.
        theirs = tailwinds("LICENSE" if file.name == "LICENSE" else f"{source}/{file.relative_to(CRATES / folder).as_posix()}")
        count += 1
        if "--check" not in sys.argv:
            file.write_bytes(theirs)
        elif file.read_bytes().replace(b"\r\n", b"\n") != theirs:
            wrong.append(f"crates/{name}: not the file of Tailwind {VERSION}")

print("\n".join(wrong) or f"{count} files are Tailwind {VERSION}'s own")
sys.exit(1 if wrong else 0)
