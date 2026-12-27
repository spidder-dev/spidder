from spidder import component, state, div, h3, p, button, span


@component
def Faq():
    is_open, set_open = state(False)
    reads, set_reads = state(0)

    return div(
        className="flex w-80 max-w-full flex-col gap-3",
        children=[
            button(
                "Hide the answer" if is_open else "Why does the body run only once?",
                className="rounded-lg border border-white/15 px-4 py-2 text-left text-sm text-white",
                on_click=lambda: set_open(not is_open),
            ),
            div(
                h3("Because nothing needs to re-run.", className="font-semibold text-white"),
                p(f"Each value already knows what it writes. Read {reads} times.", className="mt-1 text-sm text-zinc-400"),
                button("I read it", className="mt-3 text-xs text-red-400 underline", on_click=lambda: set_reads(reads + 1)),
                className="rounded-lg bg-white/5 p-4",
            )
            if is_open
            else p("The answer is hidden, and not built yet.", className="text-sm text-zinc-500"),
            span("You really like this answer.", className="text-xs text-amber-300") if reads >= 3 else None,
        ],
    )
