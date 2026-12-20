"""Helpers with statements, from parts/logic.py.

Compiling this compiles parts/logic.py too; tests/helpers.mjs then checks
every helper there against CPython. The page shows a few, so the release
bundle keeps the runtime they need.
"""

from parts.logic import Color, Item, Point, Stack, Version, fib, finally_runs, grade, seen_twice, word_counts
from spidder import component, li, ul


@component
def Logic():
    return ul(
        li(grade(80), className="grade"),
        li(str(fib(7)), className="fib"),
        li(str(word_counts("a b a")), className="counts"),
        li(str(finally_runs(True)), className="finally"),
        li(str(seen_twice(["b", "a", "b", "a"])) + " " + str({1, True, (1, 2)}), className="sets"),
        li(str(Item("tea", 2.5, tags=["hot"])), className="record"),
        li(f"{Stack.of(1, 2)!r} {Color('green').label()} {Version(1, 2).bump()} {Point(1, 2) + Point(3, 4)}", className="classes"),
    )
