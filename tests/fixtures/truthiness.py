from spidder import component, state, div, p, button


@component
def Truthiness():
    items, set_items = state([])
    tags, set_tags = state({})

    return div(
        button("add", on_click=lambda: set_items(items + ["x"])),
        button("tag", on_click=lambda: set_tags({**tags, "k": 1})),
        # The positive form: an empty list is falsy, as in Python.
        p("has items", className="has") if items else p("no items", className="none"),
        p("has tags", className="tags") if tags else None,
        # `or` returns an operand, with Python truthiness.
        p(items or "fallback", className="or"),
    )
