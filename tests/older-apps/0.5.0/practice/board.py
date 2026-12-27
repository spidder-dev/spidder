"""A task board: cards move between columns, and the board, not the card, decides what moving means.

Concepts: components and props, callbacks, lists.
"""

from typing import Callable

from spidder import button, component, div, form, h3, input, p, span, state
from spidder.ui import Badge

STAGES = [
    {"stage": 0, "title": "To do"},
    {"stage": 1, "title": "Doing"},
    {"stage": 2, "title": "Done"},
]


@component
def TaskCard(task: dict, on_move: Callable[[int, int], None]):
    # The card only says "move me one step"; it has no idea how tasks are stored.
    return div(
        className="flex flex-col gap-2 rounded-lg bg-white p-3 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            span(task["title"], className="text-sm text-zinc-900"),
            div(
                className="flex flex-wrap items-center justify-between gap-1",
                children=[
                    Badge(task["tag"], tone="blue" if task["tag"] == "Feature" else "amber"),
                    div(
                        className="flex gap-1",
                        children=[
                            button(
                                "←",
                                disabled=task["stage"] == 0,
                                className="size-7 rounded-md text-zinc-500 hover:bg-zinc-100 disabled:opacity-25",
                                on_click=lambda: on_move(task["id"], -1),
                            ),
                            button(
                                "→",
                                disabled=task["stage"] == 2,
                                className="size-7 rounded-md text-zinc-500 hover:bg-zinc-100 disabled:opacity-25",
                                on_click=lambda: on_move(task["id"], 1),
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )


@component
def Column(title: str, tasks: list, on_move: Callable[[int, int], None]):
    return div(
        className="flex min-w-0 flex-col gap-2 rounded-xl bg-zinc-100 p-2.5",
        children=[
            div(
                className="flex items-center justify-between px-1",
                children=[
                    h3(title, className="text-xs font-semibold tracking-wide text-zinc-600 uppercase"),
                    span(str(len(tasks)), className="text-xs text-zinc-500 tabular-nums"),
                ],
            ),
            p("Empty", className="py-3 text-center text-xs text-zinc-400")
            if not tasks
            else div(
                className="flex flex-col gap-2",
                # A component as a row, keyed like an element. on_move is passed on unchanged.
                children=[TaskCard(task, on_move=on_move, key=task["id"]) for task in tasks],
            ),
        ],
    )


@component
def Board():
    tasks, set_tasks = state([
        {"id": 1, "title": "Sketch the settings page", "tag": "Feature", "stage": 0},
        {"id": 2, "title": "Fix the login redirect", "tag": "Bug", "stage": 1},
        {"id": 3, "title": "Add dark mode", "tag": "Feature", "stage": 0},
        {"id": 4, "title": "Write release notes", "tag": "Feature", "stage": 2},
    ])
    title, set_title = state("")
    next_id, set_next_id = state(5)

    return div(
        className="mx-auto flex w-full max-w-2xl flex-col gap-4",
        children=[
            form(
                className="flex gap-2",
                on_submit=lambda: (
                    set_tasks(tasks + [{"id": next_id, "title": title.strip(), "tag": "Feature", "stage": 0}]),
                    set_next_id(next_id + 1),
                    set_title(""),
                )
                if title.strip()
                else None,
                children=[
                    input(
                        value=title,
                        on_input=set_title,
                        placeholder="New task",
                        className="min-w-0 flex-1 rounded-lg border border-zinc-300 bg-white px-3 py-2 text-sm",
                    ),
                    button("Add", type="submit", className="rounded-lg bg-zinc-900 px-4 text-sm font-medium text-white"),
                ],
            ),
            div(
                className="grid grid-cols-3 gap-3",
                children=[
                    Column(
                        s["title"],
                        [t for t in tasks if t["stage"] == s["stage"]],
                        # The board owns the tasks, so it is the one that moves them.
                        on_move=lambda task_id, step: set_tasks(
                            [{**t, "stage": t["stage"] + step} if t["id"] == task_id else t for t in tasks]
                        ),
                        key=s["stage"],
                    )
                    for s in STAGES
                ],
            ),
        ],
    )
