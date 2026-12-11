"""A cart: values computed from state, with no dependency lists.

    spidder dev examples/cart.py
    spidder explain examples/cart.py
"""

from spidder import button, component, div, li, p, state, ul

TAX = 0.2


@component
def Cart():
    items, set_items = state([{"id": 1, "name": "Tea", "price": 4.5, "qty": 2}])
    count = sum([i["qty"] for i in items])
    total = sum([i["price"] * i["qty"] for i in items])
    tax = total * TAX
    return div(
        ul([li(f"{i['qty']} × {i['name']}", key=i["id"]) for i in items]),
        p(f"{count} items: {total:.2f} + {tax:.2f} tax = {total + tax:.2f}"),
        button(
            "Add cake",
            on_click=lambda: set_items(items + [{"id": len(items) + 1, "name": "Cake", "price": 3.25, "qty": 1}]),
        ),
    )
