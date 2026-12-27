"""A shopping list: add items with a form, tick them off, and filter what shows.

Concepts: lists and keys, forms, computed values.
"""

from spidder import button, component, div, form, h2, input, li, p, span, state, ul

FILTERS = [
    {"id": "all", "label": "All"},
    {"id": "open", "label": "To buy"},
    {"id": "bought", "label": "Bought"},
]


@component
def ShoppingList():
    items, set_items = state([
        {"id": 1, "name": "Oat milk", "qty": 2, "bought": False},
        {"id": 2, "name": "Coffee beans", "qty": 1, "bought": True},
        {"id": 3, "name": "Lemons", "qty": 6, "bought": False},
    ])
    next_id, set_next_id = state(4)
    name, set_name = state("")
    qty, set_qty = state(1)
    showing, set_showing = state("all")

    # Computed from items and showing: no list to keep in sync by hand.
    shown = [i for i in items if showing == "all" or (showing == "bought") == i["bought"]]
    left = len([i for i in items if not i["bought"]])

    return div(
        className="mx-auto flex w-full max-w-md flex-col gap-4 rounded-2xl bg-white p-6 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            div(
                className="flex items-baseline justify-between",
                children=[
                    h2("Shopping list", className="text-lg font-semibold text-zinc-900"),
                    span(f"{left} to buy", className="text-sm text-zinc-500"),
                ],
            ),
            # Enter in either field submits; the page never reloads.
            form(
                className="flex gap-2",
                on_submit=lambda: (
                    set_items(items + [{"id": next_id, "name": name.strip(), "qty": qty or 1, "bought": False}]),
                    set_next_id(next_id + 1),
                    set_name(""),
                    set_qty(1),
                )
                if name.strip()
                else None,
                children=[
                    input(
                        value=name,
                        on_input=set_name,
                        placeholder="Add an item",
                        className="min-w-0 flex-1 rounded-lg border border-zinc-300 px-3 py-2 text-sm",
                    ),
                    input(
                        type="number",
                        value=qty,
                        on_input=set_qty,
                        min="1",
                        className="w-16 rounded-lg border border-zinc-300 px-2 py-2 text-sm",
                    ),
                    button("Add", type="submit", className="rounded-lg bg-zinc-900 px-4 text-sm font-medium text-white"),
                ],
            ),
            div(
                className="flex gap-1 rounded-lg bg-zinc-100 p-1",
                children=[
                    button(
                        f["label"],
                        key=f["id"],
                        className="flex-1 rounded-md bg-white py-1.5 text-sm font-medium text-zinc-900 shadow-sm"
                        if f["id"] == showing
                        else "flex-1 rounded-md py-1.5 text-sm text-zinc-600",
                        on_click=lambda: set_showing(f["id"]),
                    )
                    for f in FILTERS
                ],
            ),
            p("Nothing here.", className="py-4 text-center text-sm text-zinc-500")
            if not shown
            else ul(
                className="flex flex-col divide-y divide-zinc-100",
                children=[
                    # key= keeps each row's identity, so ticking one never rebuilds the others.
                    li(
                        key=item["id"],
                        className="flex items-center gap-3 py-2.5",
                        children=[
                            input(
                                type="checkbox",
                                checked=item["bought"],
                                className="size-4 accent-zinc-900",
                                on_change=lambda ticked: set_items(
                                    [{**i, "bought": ticked} if i["id"] == item["id"] else i for i in items]
                                ),
                            ),
                            span(
                                item["name"],
                                className="flex-1 text-sm text-zinc-400 line-through" if item["bought"] else "flex-1 text-sm text-zinc-800",
                            ),
                            span(f"× {item['qty']}", className="text-sm text-zinc-500 tabular-nums"),
                            button(
                                "Remove",
                                className="text-xs text-zinc-400 hover:text-red-600",
                                on_click=lambda: set_items([i for i in items if i["id"] != item["id"]]),
                            ),
                        ],
                    )
                    for item in shown
                ],
            ),
            button(
                "Clear bought",
                disabled=left == len(items),
                className="self-end text-sm text-zinc-500 hover:text-zinc-900 disabled:opacity-30",
                on_click=lambda: set_items([i for i in items if not i["bought"]]),
            ),
        ],
    )
