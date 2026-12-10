# Components from two other files, one under another name:
# tests/browser/imports.html.
from spidder import component, state, div, button

from parts.cart import Cart as Basket
from parts.ui import Tag


@component
def Shop():
    items, set_items = state([
        {"id": 1, "name": "tea", "sale": False},
        {"id": 2, "name": "jam", "sale": True},
    ])
    next_id, set_next_id = state(3)

    return div(
        className="shop",
        children=[
            Tag(f"{len(items)} items", tone="blue"),
            Basket(items, on_remove=lambda id: set_items([i for i in items if i["id"] != id])),
            button(
                "add",
                className="add",
                on_click=lambda: set_items(items + [{"id": next_id, "name": f"item {next_id}", "sale": True}]),
            ),
            button("next", className="next", on_click=lambda: set_next_id(next_id + 1)),
            button("sale", className="all-sale", on_click=lambda: set_items([{**i, "sale": True} for i in items])),
        ],
    )
