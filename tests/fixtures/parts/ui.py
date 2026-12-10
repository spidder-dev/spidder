# Imported by tests/fixtures/parts/cart.py and tests/fixtures/shop.py.
from typing import Callable

from spidder import component, span, button, li


@component
def Tag(text: str, tone: str = "slate"):
    return span(text, className=f"tag tone-{tone}")


@component
def Item(item: dict, on_remove: Callable[[int], None]):
    return li(
        className="item",
        children=[
            span(item["name"], className="name"),
            Tag("sale" if item["sale"] else "full", tone="red" if item["sale"] else "slate"),
            button("x", className="remove", on_click=lambda: on_remove(item["id"])),
        ],
    )
