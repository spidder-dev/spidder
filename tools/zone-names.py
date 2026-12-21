#!/usr/bin/env python3
"""Write the runtime's table of time zone names, as tzdata has them.

`ZoneInfo(key).tzname(dt)` is tzdata's name for the zone at `dt`: `EST`,
`CEST`, `IST`. A browser knows each zone's offsets but not these names, so
the runtime carries the ones zones use today, for their offsets of today;
any other offset is named as tzdata names a zone with no name, `+0530`.

Run it after a tzdata release that renames a zone or changes its offsets:

    python3 tools/zone-names.py

It rewrites the table between the `// zone names` lines of runtime.js, from
this machine's tzdata, as Python's zoneinfo reads it.
"""

import json
import re
import sys
import zoneinfo
from datetime import datetime, timezone
from pathlib import Path

RUNTIME = Path(__file__).resolve().parent.parent / "crates/spidder-compiler/src/runtime.js"
BEGIN = "// zone names: begin (tools/zone-names.py writes these lines)\n"
END = "// zone names: end\n"


def table():
    groups = {}
    for key in sorted(zoneinfo.available_timezones()):
        try:
            zone = zoneinfo.ZoneInfo(key)
        except (zoneinfo.ZoneInfoNotFoundError, ValueError):
            continue
        names = []
        # This year's winter and summer, in both hemispheres.
        year = datetime.now(timezone.utc).year
        for month in (1, 7):
            moment = datetime(year, month, 15, 12, tzinfo=timezone.utc).astimezone(zone)
            name = moment.tzname()
            minutes = int(moment.utcoffset().total_seconds() // 60)
            if re.fullmatch(r"[A-Za-z]+", name) and f"{name} {minutes}" not in names:
                names.append(f"{name} {minutes}")
        if names:
            groups.setdefault(" ".join(names), []).append(key)
    lines = []
    for names, keys in sorted(groups.items()):
        # `Europe/Paris Berlin`: a key in the region of the one before it
        # is written without its region; one in no region as `/UTC`.
        written, region = [], None
        for key in keys:
            head, _, tail = key.rpartition("/")
            written.append(tail if head and head == region else key if head else "/" + key)
            region = head
        lines.append(f"  {json.dumps(names)}: {json.dumps(' '.join(written))},\n")
    return "const ZONE_NAMES = {\n" + "".join(lines) + "};\n"


def main():
    text = RUNTIME.read_text()
    start, end = text.index(BEGIN) + len(BEGIN), text.index(END)
    RUNTIME.write_text(text[:start] + table() + text[end:])
    print(f"wrote {RUNTIME.relative_to(Path.cwd()) if RUNTIME.is_relative_to(Path.cwd()) else RUNTIME}", file=sys.stderr)


if __name__ == "__main__":
    main()
