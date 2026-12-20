"""Methods of the standard library's values in a real browser: tests/browser/records.html.

A release bundle keeps a method of a date, a Counter or a pattern only when
the app calls it, and a date's format spec only when the app formats one.
This calls some of each, so the page can check that the ones kept still
work, in the development build and the release bundle alike.
"""

import re
from collections import Counter
from datetime import date, datetime, timedelta

from spidder import component, li, ul


@component
def Records():
    day = date.fromisoformat("2026-12-20")
    later = day + timedelta(days=12)
    moment = datetime(2026, 12, 20, 9, 30, 15)
    words = Counter("the cat the hat the end".split())
    found = re.search(r"(\d+)-(\d+)", "call 555-1234 now")
    # A pattern's split is called as a str's, which hands it to the
    # pattern's own method by name.
    commas = re.compile(r",\s*")
    return ul(
        li(later.isoformat(), className="later"),
        li(str(day.weekday()), className="weekday"),
        li(f"{day:%d %b %Y}", className="spec"),
        li(day.strftime("%A"), className="strftime"),
        li(str(later - day), className="delta"),
        li(str(day < date(2027, 1, 1)), className="less"),
        li(moment.isoformat(timespec="minutes"), className="moment"),
        li(str(words.most_common(1)), className="common"),
        li(found.group(2) if found else "", className="group"),
        li(str(commas.split("a, b,c")), className="split"),
        li(date.today().isoformat(), className="today"),
    )
