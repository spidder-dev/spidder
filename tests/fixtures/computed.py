"""Values computed in a component body. tests/browser/computed.html checks
what they show, and how often each text is written."""

from spidder import button, component, div, input, li, p, span, state, ul

TAX = 0.2


@component
def Line(item: dict, rate: float):
    # A computed value from props, inside a list row.
    cost = item["price"] * item["qty"]
    taxed = cost * (1 + rate)
    return li(f"{item['name']}: {cost:.2f} ({taxed:.2f})", className="line")


@component
def Cart():
    items, set_items = state([
        {"id": 1, "name": "Tea", "price": 4.5, "qty": 2, "done": False},
        {"id": 2, "name": "Cake", "price": 3.25, "qty": 1, "done": True},
    ])
    note, set_note = state("")
    query, set_query = state("")
    count = len(items)
    total = sum([i["price"] * i["qty"] for i in items])
    tax = total * TAX
    grand = total + tax
    is_empty = count == 0
    visible = [i for i in items if query.lower() in i["name"].lower()]
    label: str = "item" if count == 1 else "items"
    done_ids = [i["id"] for i in items if i["done"]]
    return div(
        p(f"{count} {label}, {grand:.2f}", className="summary"),
        p(f"{total:.2f} + {tax:.2f}", className="parts"),
        p(note, className="note"),
        p(f"done: {done_ids}", className="done"),
        p("Empty" if is_empty else "Has items", className="empty"),
        span("!", className="big" if grand > 20 else "small"),
        ul([Line(i, TAX, key=i["id"]) for i in visible], className="lines"),
        input(className="search", value=query, on_input=lambda text: set_query(text)),
        button("add", className="add", on_click=lambda: set_items(items + [{"id": count + 1, "name": "Pie", "price": 5, "qty": 1, "done": False}])),
        button("rename", className="rename", on_click=lambda: set_items([{**items[0], "name": "Green tea"}] + items[1:])),
        button("note", className="set-note", on_click=lambda: set_note(f"grand was {grand:.2f}")),
        button("clear", className="clear", on_click=lambda: set_items([])),
    )
