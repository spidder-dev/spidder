from spidder import component, state, div, h2, p, button, span


@component
def Toggle():
    is_open, set_open = state(False)
    count, set_count = state(0)

    return div(
        className="mx-auto mt-16 flex max-w-md flex-col gap-4 rounded-xl border p-6",
        children=[
            div(
                className="flex gap-2",
                children=[
                    button(
                        "Hide details" if is_open else "Show details",
                        className="rounded bg-slate-900 px-4 py-2 text-white",
                        on_click=lambda: set_open(not is_open),
                    ),
                    button(
                        "Add one",
                        className="rounded border px-4 py-2",
                        on_click=lambda: set_count(count + 1),
                    ),
                ],
            ),
            # A whole subtree, swapped in and out. Its own `count` text stays
            # surgical while it is shown.
            div(
                h2("Details", className="text-lg font-semibold"),
                p(f"Count is {count}, open is {is_open}"),
                className="rounded bg-slate-100 p-4",
            )
            if is_open
            else p("Details are hidden.", className="text-slate-500"),
            # `else None` renders nothing at all.
            span("That is a lot of clicks.", className="text-amber-600")
            if count >= 3
            else None,
        ],
    )
