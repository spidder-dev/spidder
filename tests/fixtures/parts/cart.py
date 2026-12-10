# A relative import: `.ui` is parts/ui.py, beside this file.
from typing import Callable

from spidder import component, p, ul

from .ui import Item


@component
def Cart(items: list, on_remove: Callable[[int], None]):
    return p("Empty", className="empty") if not items else ul(
        className="cart",
        children=[Item(item, key=item["id"], on_remove=on_remove) for item in items],
    )
