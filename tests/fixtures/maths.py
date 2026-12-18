"""Python's math module, from parts/maths.py.

Compiling this compiles parts/maths.py too; tests/maths.mjs then checks every
helper there against CPython.
"""

from parts.maths import constants, disc, root
from spidder import component, li, ul


@component
def Maths():
    return ul(
        li(disc(2), className="disc"),
        li(str(root(2)), className="root"),
        li(str(constants()), className="constants"),
    )
