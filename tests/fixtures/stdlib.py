"""Python's standard library, from parts/maths.py, randoms.py, jsons.py, dates.py, counters.py, iters.py, stats.py, patterns.py,
clocks.py and queues.py.

Compiling this compiles those files too; tests/stdlib.mjs then checks every
helper there against CPython.
"""

from parts.maths import constants, disc, root
from parts.counters import word_report
from parts.dates import countdown
from parts.iters import schedule
from parts.patterns import slugify
from parts.stats import report
from parts.jsons import settings
from parts.randoms import dice
from parts.clocks import zoned
from parts.queues import window_sums
from spidder import component, li, ul


@component
def Stdlib():
    return ul(
        li(disc(2), className="disc"),
        li(str(root(2)), className="root"),
        li(str(constants()), className="constants"),
        li(dice(7), className="dice"),
        li(str(settings('{"theme": "dark"}')), className="settings"),
        li(countdown("2027-02-02", "2026-12-18"), className="countdown"),
        li(str(word_report("The cat, the hat. The end!")), className="words"),
        li(str(schedule(["Ada", "Bo", "Cy"])), className="schedule"),
        li(report([3, 1, 4, 1, 5]), className="stats"),
        li(slugify("Hello, World!"), className="slug"),
        li(str(zoned("Europe/Paris", 2024, 7, 1, 12, 0)), className="zoned"),
        li(str(window_sums([1, 2, 3, 4], 2)), className="window"),
    )
