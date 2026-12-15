"""Refresh code blocks in a Markdown doc from the real sources they quote.

A block is marked like this in the Markdown:

    <!-- snippet file=dist/toggle.js start="__rt.when(" end="^  \\}\\);$" -->
    ```javascript
    ...replaced on every sync...
    ```
    <!-- /snippet -->

`file=` quotes lines of a file, from the first line containing `start` up to
and including the next line matching the regex `end`. Common indentation is
removed. `compile=` instead quotes the compiler's error output for a Python
file, and `explain=` the output of `spidderc explain` for one. Paths are relative to the repository root.

    python3 tools/sync-doc-snippets.py docs/CONCEPTS.md         # rewrite
    python3 tools/sync-doc-snippets.py docs/CONCEPTS.md --check # fail if stale
"""

import re
import shlex
import subprocess
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(
    r"(<!-- snippet (?P<spec>.*?) -->\n```(?P<lang>\w*)\n)(?P<body>.*?)(```\n<!-- /snippet -->)",
    re.S,
)


def quote_file(spec):
    lines = (ROOT / spec["file"]).read_text().splitlines()
    start = next(i for i, line in enumerate(lines) if spec["start"] in line)
    end_re = re.compile(spec["end"])
    end = next(i for i in range(start, len(lines)) if end_re.search(lines[i]))
    return textwrap.dedent("\n".join(lines[start : end + 1]))


def quote_compile(spec):
    source = ROOT / spec["compile"]
    result = subprocess.run(
        [str(ROOT / "target/debug/spidderc"), source.name, "--out-dir", "/dev/null"],
        cwd=source.parent, capture_output=True, text=True,
    )
    return result.stderr.rstrip()


def quote_explain(spec):
    source = ROOT / spec["explain"]
    result = subprocess.run(
        [str(ROOT / "target/debug/spidderc"), "explain", source.name],
        cwd=source.parent, capture_output=True, text=True, check=True,
    )
    return result.stdout.rstrip()


def render(match):
    spec = dict(token.split("=", 1) for token in shlex.split(match["spec"]))
    if "compile" in spec:
        body = quote_compile(spec)
    elif "explain" in spec:
        body = quote_explain(spec)
    else:
        body = quote_file(spec)
    return f"{match.group(1)}{body}\n{match.group(5)}"


def main():
    path = Path(sys.argv[1])
    original = path.read_text()
    updated = BLOCK.sub(render, original)
    count = len(BLOCK.findall(original))
    if "--check" in sys.argv:
        if updated != original:
            sys.exit(f"{path}: snippets are stale; run tools/sync-doc-snippets.py {path}")
        print(f"{path}: {count} snippets up to date")
    else:
        path.write_text(updated)
        print(f"{path}: {count} snippets synced")


if __name__ == "__main__":
    main()
