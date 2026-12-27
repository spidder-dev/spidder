"""One habit. `ui` is found from the entry file's folder, not from this one."""

from typing import Callable

from spidder import component, div, span, button, li

from ui import Streak


@component
def HabitRow(habit: dict, on_check: Callable[[int], None]):
    return li(
        className="flex items-center justify-between gap-3 rounded-lg border border-white/10 px-3 py-2 text-sm",
        children=[
            span(habit["name"], className="text-zinc-500 line-through" if habit["done"] else "text-zinc-200"),
            div(
                className="flex items-center gap-2",
                children=[
                    Streak(habit["streak"], habit["done"]),
                    button(
                        "Done",
                        className="rounded-md bg-red-600 px-2 py-0.5 text-xs text-white disabled:opacity-30",
                        disabled=habit["done"],
                        on_click=lambda: on_check(habit["id"]),
                    ),
                ],
            ),
        ],
    )
