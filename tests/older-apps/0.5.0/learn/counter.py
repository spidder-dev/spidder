from spidder import component, state, div, p, button


@component
def Counter():
    count, set_count = state(0)

    return div(
        className="flex flex-col items-center gap-4",
        children=[
            p(f"Clicks: {count}", className="font-mono text-4xl font-semibold text-white"),
            p("Keep going." if count < 5 else "That's plenty.", className="text-sm text-zinc-400"),
            button(
                "Click me",
                className="rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-500",
                on_click=lambda: set_count(count + 1),
            ),
        ],
    )
