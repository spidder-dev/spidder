from spidder import component, state, div, ul, li, span, button


@component
def Checklist():
    steps, set_steps = state([
        {"id": 1, "text": "Install Rust", "done": True},
        {"id": 2, "text": "Write a component", "done": False},
        {"id": 3, "text": "Read its wires", "done": False},
    ])

    return div(
        className="flex w-80 max-w-full flex-col gap-3",
        children=[
            ul(
                className="flex flex-col gap-1.5",
                children=[
                    li(
                        className="flex items-center justify-between rounded-lg border border-white/10 px-3 py-2 text-sm",
                        key=s["id"],
                        children=[
                            # Whole class names, so Tailwind can find them.
                            span(s["text"], className="text-zinc-500 line-through" if s["done"] else "text-zinc-200"),
                            button(
                                "undo" if s["done"] else "done",
                                className="text-xs text-zinc-400 underline",
                                aria_label="Mark not done" if s["done"] else "Mark done",
                                on_click=lambda: set_steps([{**x, "done": not x["done"]} if x["id"] == s["id"] else x for x in steps]),
                            ),
                        ],
                    )
                    for s in steps
                ],
            ),
            button(
                "Clear finished",
                className="rounded-lg bg-red-600 px-3 py-1.5 text-xs text-white disabled:cursor-not-allowed disabled:opacity-40",
                disabled=not [s for s in steps if s["done"]],
                on_click=lambda: set_steps([s for s in steps if not s["done"]]),
            ),
        ],
    )
