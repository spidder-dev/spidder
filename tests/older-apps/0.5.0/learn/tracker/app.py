"""The entry file: the app itself, built from the other two files."""

from spidder import component, state, div, p, button, ul

from ui import Panel
from widgets.habit_row import HabitRow


@component
def Habits():
    habits, set_habits = state([
        {"id": 1, "name": "Read 10 pages", "streak": 4, "done": False},
        {"id": 2, "name": "Walk outside", "streak": 12, "done": True},
        {"id": 3, "name": "Practise Python", "streak": 0, "done": False},
    ])
    show_all, set_show_all = state(True)

    return Panel(
        "Today",
        f"{len([h for h in habits if h['done']])} of {len(habits)} habits done",
        children=[
            div(
                className="flex gap-2 text-xs",
                children=[
                    button(
                        "Show remaining" if show_all else "Show all",
                        className="rounded-lg border border-white/15 px-3 py-1.5 text-zinc-300",
                        on_click=lambda: set_show_all(not show_all),
                    ),
                    button(
                        "New day",
                        className="rounded-lg border border-white/15 px-3 py-1.5 text-zinc-300",
                        on_click=lambda: set_habits([{**h, "done": False} for h in habits]),
                    ),
                ],
            ),
            ul(
                className="flex flex-col gap-1.5",
                children=[
                    HabitRow(
                        h,
                        key=h["id"],
                        on_check=lambda id: set_habits(
                            [{**x, "done": True, "streak": x["streak"] + 1} if x["id"] == id else x for x in habits]
                        ),
                    )
                    for h in habits
                    if show_all or not h["done"]
                ],
            ),
            p("Everything is done. See you tomorrow.", className="text-sm text-emerald-300")
            if not [h for h in habits if not h["done"]]
            else None,
        ],
    )
