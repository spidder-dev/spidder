from spidder import component, state, div, form, input, button, ul, li, p


@component
def Todos():
    text, set_text = state("")
    todos, set_todos = state(["Water the plants"])

    return div(
        className="flex w-[22rem] max-w-full flex-col gap-3",
        children=[
            form(
                className="flex gap-2",
                on_submit=lambda: (set_todos(todos + [text]), set_text("")) if text else None,
                children=[
                    input(
                        value=text,
                        placeholder="Add a task, press Enter",
                        on_input=lambda t: set_text(t),
                        className="min-w-0 flex-1 rounded-lg border border-white/15 bg-zinc-900 px-3 py-1.5 text-sm text-white placeholder:text-zinc-500",
                    ),
                    button(
                        "Add",
                        type="submit",
                        disabled=not text,
                        className="rounded-lg bg-red-600 px-3 py-1.5 text-sm text-white disabled:opacity-30",
                    ),
                ],
            ),
            p(f"You typed: {text}" if text else "Nothing typed yet", className="text-xs text-zinc-500"),
            ul(
                [li(t, className="rounded-lg border border-white/10 px-3 py-2 text-sm text-zinc-200") for t in todos],
                className="flex flex-col gap-1.5",
            ),
            button(
                "Clear all",
                className="self-start rounded-lg border border-white/15 px-3 py-1.5 text-xs text-zinc-300",
                on_click=lambda: set_todos([]),
            ),
        ],
    )
