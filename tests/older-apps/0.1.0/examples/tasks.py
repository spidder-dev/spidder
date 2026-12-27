from typing import Callable

from spidder import component, state, div, h1, h2, p, ul, li, button, span


@component
def Badge(label: str, tone: str = "slate"):
    # `tone` reads like any value, so the classes follow it.
    return span(label, className=f"rounded-full px-2 py-0.5 text-xs bg-{tone}-100 text-{tone}-700")


@component
def Button(label: str, on_click: Callable[[], None], primary: bool = False):
    return button(
        label,
        className="rounded bg-slate-900 px-3 py-1 text-white" if primary else "rounded border px-3 py-1",
        on_click=on_click,
    )


@component
def Card(title: str, children=None):
    return div(
        className="flex flex-col gap-3 rounded-xl border p-6",
        children=[h2(title, className="text-lg font-semibold"), children],
    )


@component
def TaskRow(task: dict, on_toggle: Callable[[int], None], on_delete: Callable[[int], None]):
    return li(
        className="flex items-center justify-between gap-2 rounded border px-3 py-2",
        children=[
            # Finished tasks are struck through: one effect, one attribute.
            span(task["text"], className="text-slate-400 line-through" if task["done"] else ""),
            Badge("done" if task["done"] else "open", tone="green" if task["done"] else "amber"),
            button("Toggle", className="text-sm underline", on_click=lambda: on_toggle(task["id"])),
            button("Delete", className="text-sm text-red-600", on_click=lambda: on_delete(task["id"])),
        ],
    )


@component
def Tasks():
    tasks, set_tasks = state([
        {"id": 1, "text": "Ship dynamic classes", "done": True},
        {"id": 2, "text": "Ship props", "done": True},
        {"id": 3, "text": "Ship a component library", "done": False},
    ])
    next_id, set_next_id = state(4)

    return div(
        className="mx-auto mt-16 flex max-w-md flex-col gap-4",
        children=[
            h1(f"Tasks ({len(tasks)})", className="text-2xl font-bold"),
            Card(
                "Actions",
                children=div(
                    className="flex gap-2",
                    children=[
                        Button(
                            "Add",
                            primary=True,
                            on_click=lambda: set_tasks(
                                tasks + [{"id": next_id, "text": f"Task {next_id}", "done": False}]
                            ),
                        ),
                        Button("Bump id", on_click=lambda: set_next_id(next_id + 1)),
                        Button("Clear done", on_click=lambda: set_tasks([t for t in tasks if not t["done"]])),
                    ],
                ),
            ),
            p("Nothing to do.", className="text-slate-500") if not tasks else ul(
                className="flex flex-col gap-1",
                children=[
                    TaskRow(
                        task,
                        key=task["id"],
                        on_toggle=lambda id: set_tasks([
                            {**t, "done": not t["done"]} if t["id"] == id else t for t in tasks
                        ]),
                        on_delete=lambda id: set_tasks([t for t in tasks if t["id"] != id]),
                    )
                    for task in tasks
                ],
            ),
        ],
    )
