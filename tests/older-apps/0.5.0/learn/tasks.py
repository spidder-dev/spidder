from typing import Callable

from spidder import component, state, div, span, button, ul, li


@component
def Badge(label: str, done: bool):
    # Full class names, so Tailwind can find them.
    return span(
        label,
        className="rounded-full bg-emerald-500/15 px-2 py-0.5 text-xs text-emerald-300"
        if done
        else "rounded-full bg-amber-500/15 px-2 py-0.5 text-xs text-amber-300",
    )


@component
def TaskRow(task: dict, on_toggle: Callable[[int], None]):
    return li(
        className="flex items-center justify-between gap-4 rounded-lg border border-white/10 px-3 py-2 text-sm",
        children=[
            span(task["text"], className="text-zinc-500 line-through" if task["done"] else "text-zinc-200"),
            div(
                className="flex items-center gap-3",
                children=[
                    Badge("done" if task["done"] else "open", task["done"]),
                    button(
                        "Toggle",
                        className="text-xs text-zinc-400 underline hover:text-white",
                        on_click=lambda: on_toggle(task["id"]),
                    ),
                ],
            ),
        ],
    )


@component
def Tasks():
    tasks, set_tasks = state([
        {"id": 1, "text": "Write the compiler", "done": True},
        {"id": 2, "text": "Add props", "done": True},
        {"id": 3, "text": "Ship the docs", "done": False},
    ])

    return ul(
        className="flex w-80 max-w-full flex-col gap-2",
        children=[
            TaskRow(
                task,
                key=task["id"],
                on_toggle=lambda id: set_tasks(
                    [{**t, "done": not t["done"]} if t["id"] == id else t for t in tasks]
                ),
            )
            for task in tasks
        ],
    )
