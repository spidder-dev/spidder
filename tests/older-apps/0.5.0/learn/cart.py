from spidder import component, state, div, input, ul, li, span, button, p

TAX = 0.2


@component
def Cart():
    items, set_items = state([
        {"id": 1, "name": "Tea", "price": 4.5, "qty": 2},
        {"id": 2, "name": "Scones", "price": 3.25, "qty": 3},
        {"id": 3, "name": "Jam", "price": 12.8, "qty": 1},
    ])
    query, set_query = state("")

    # Computed values: each one is recalculated when what it reads changes.
    count = sum([i["qty"] for i in items])
    total = sum([i["price"] * i["qty"] for i in items])
    tax = total * TAX
    visible = [i for i in items if query.lower() in i["name"].lower()]

    return div(
        className="flex w-[26rem] max-w-full flex-col gap-4 text-sm",
        children=[
            input(
                value=query,
                placeholder="Filter by name",
                on_input=set_query,
                className="rounded-lg border border-white/15 bg-zinc-900 px-3 py-2 text-white placeholder:text-zinc-500",
            ),
            ul(
                className="divide-y divide-white/10",
                children=[
                    li(
                        className="flex items-center gap-2 py-2",
                        children=[
                            span(item["name"], className="flex-1"),
                            button(
                                "−",
                                on_click=lambda: set_items([{**i, "qty": max(i["qty"] - 1, 0)} if i["id"] == item["id"] else i for i in items]),
                                className="size-7 rounded-md border border-white/15 text-white hover:bg-white/10",
                            ),
                            span(f"{item['qty']} × {item['price']:.2f}", className="w-24 text-center font-mono"),
                            button(
                                "+",
                                on_click=lambda: set_items([{**i, "qty": i["qty"] + 1} if i["id"] == item["id"] else i for i in items]),
                                className="size-7 rounded-md border border-white/15 text-white hover:bg-white/10",
                            ),
                        ],
                        key=item["id"],
                    )
                    for item in visible
                ],
            )
            if visible
            else p(f"Nothing matches “{query}”.", className="text-zinc-400"),
            p(f"{count} items: {total:.2f} + {tax:.2f} tax = {total + tax:.2f}", className="font-mono text-zinc-200"),
            button(
                "Rename the first item",
                on_click=lambda: set_items([{**items[0], "name": items[0]["name"] + "!"}] + items[1:]),
                className="self-start rounded-lg border border-white/15 px-3 py-1.5 text-xs text-zinc-300",
            ),
        ],
    )
