# A package with an __init__.py: tests/browser/imports.html. Names come
# through kit/__init__.py, which imports them from kit/badges.py, and one
# straight from the module.
from spidder import component, div, p

from kit import Badge, shout, LEVELS as Levels, Tag
from kit.badges import Badge as Same


@component
def Packaged():
    return div(
        className="packaged",
        children=[
            Badge("a"),
            Same("b", level=1),
            Tag("t", tone="red"),
            p(shout("hi"), className="shout"),
            p(str(len(Levels)), className="levels"),
        ],
    )
