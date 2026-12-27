from spidder import component, state, div, h1, p, ul, li, button, span


@component
def Todos():
    todos, set_todos = state([
        {"id": 1, "text": "Write the README", "done": True},
        {"id": 2, "text": "Ship conditional rendering", "done": True},
        {"id": 3, "text": "Ship keyed lists", "done": False},
    ])
    next_id, set_next_id = state(4)

    return div(
        className="mx-auto mt-16 flex max-w-md flex-col gap-4",
        children=[
            h1(f"Todos ({len(todos)})", className="text-2xl font-bold"),
            div(
                className="flex gap-2",
                children=[
                    # Lists are values: build a new one and hand it to the setter.
                    button(
                        "Add",
                        className="rounded bg-slate-900 px-3 py-1 text-white",
                        on_click=lambda: set_todos(
                            todos + [{"id": next_id, "text": f"Task {next_id}", "done": False}]
                        ),
                    ),
                    button(
                        "Bump id",
                        className="rounded border px-3 py-1",
                        on_click=lambda: set_next_id(next_id + 1),
                    ),
                    button(
                        "Reverse",
                        className="rounded border px-3 py-1",
                        on_click=lambda: set_todos(list(reversed(todos))),
                    ),
                    button(
                        "Clear done",
                        className="rounded border px-3 py-1",
                        on_click=lambda: set_todos([t for t in todos if not t["done"]]),
                    ),
                ],
            ),
            p("Nothing to do.", className="text-slate-500") if not todos else ul(
                className="flex flex-col gap-1",
                children=[
                    li(
                        className="flex items-center justify-between rounded border px-3 py-2",
                        key=todo["id"],
                        children=[
                            span(todo["text"]),
                            span("done" if todo["done"] else "open", className="text-xs"),
                            button(
                                "Toggle",
                                className="text-sm underline",
                                on_click=lambda: set_todos([
                                    {**t, "done": not t["done"]} if t["id"] == todo["id"] else t
                                    for t in todos
                                ]),
                            ),
                            button(
                                "Delete",
                                className="text-sm text-red-600",
                                on_click=lambda: set_todos(
                                    [t for t in todos if t["id"] != todo["id"]]
                                ),
                            ),
                        ],
                    )
                    for todo in todos
                ],
            ),
        ],
    )
