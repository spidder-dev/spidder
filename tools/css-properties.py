"""Write the list of CSS properties that spidder has inside, from MDN's data.

    curl -sO https://registry.npmjs.org/@mdn/browser-compat-data/-/browser-compat-data-<version>.tgz
    tar -xzf browser-compat-data-<version>.tgz
    python3 -I tools/css-properties.py package

`spidder check` warns about a name in `style={...}` that is no property, and
says which one was meant (`src/style_names.rs`). A property is one that
Chrome, Firefox or Safari has without a prefix or a setting. Run this again
about twice a year: `tests/browser/styles.html` fails when Chrome or Firefox
has more than a few that the list doesn't.
"""

import json
import sys
import textwrap
from pathlib import Path

FILE = Path(__file__).resolve().parent.parent / "crates/spidder-compiler/vendor/css-properties.txt"

# Older names that browsers still take, and MDN's data leaves out.
ALSO = """
grid-column-gap grid-gap grid-row-gap mask-position-x mask-position-y perspective-origin-x perspective-origin-y
scroll-snap-margin scroll-snap-margin-bottom scroll-snap-margin-left scroll-snap-margin-right scroll-snap-margin-top
transform-origin-x transform-origin-y transform-origin-z word-wrap
"""


def is_out(support):
    """Whether a browser's released versions have a property, by its own name."""
    for each in support if isinstance(support, list) else [support]:
        renamed = {"prefix", "alternative_name", "flags", "version_removed"} & each.keys()
        if each.get("version_added") not in (False, None, "preview") and not renamed:
            return True
    return False


package = Path(sys.argv[1])
version = json.loads((package / "package.json").read_text(encoding="utf-8"))["version"]
data = json.loads((package / "data.json").read_text(encoding="utf-8"))["css"]["properties"]
names = set(ALSO.split())
for name, about in data.items():
    support = about.get("__compat", {}).get("support", {})
    if name != "custom-property" and not name.startswith("-"):
        if any(is_out(support[browser]) for browser in ("chrome", "firefox", "safari") if browser in support):
            names.add(name)

text = f"""# CSS's properties, for src/style_names.rs. Written by tools/css-properties.py from
# @mdn/browser-compat-data {version} (CC0): don't edit it.
"""
FILE.write_text(text + textwrap.fill(" ".join(sorted(names)), 118, break_on_hyphens=False) + "\n", encoding="utf-8")
print(f"{len(names)} properties, {FILE.stat().st_size / 1000:.1f} KB")
