"""Python's standard library, from parts/maths.py, parts/randoms.py and parts/jsons.py.

Compiling this compiles those files too; tests/stdlib.mjs then checks every
helper there against CPython.
"""

from parts.maths import constants, disc, root
from parts.jsons import settings
from parts.randoms import dice
from spidder import component, li, ul


@component
def Stdlib():
    return ul(
        li(disc(2), className="disc"),
        li(str(root(2)), className="root"),
        li(str(constants()), className="constants"),
        li(dice(7), className="dice"),
        li(str(settings('{"theme": "dark"}')), className="settings"),
    )
