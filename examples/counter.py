from spidder import component, state, div, h1, button


@component
def Counter():
    count, set_count = state(0)

    return div(
        className="min-h-screen flex flex-col items-center justify-center gap-4 bg-slate-50",
        children=[
            h1("Clicks: " + count, className="text-4xl font-bold text-slate-800"),
            button(
                "Increment",
                className="rounded bg-blue-600 px-4 py-2 font-semibold text-white hover:bg-blue-700",
                on_click=lambda: set_count(count + 1),
            ),
        ],
    )
