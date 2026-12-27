from typing import Callable

from spidder import component, state, div, h2, p, span, button, ul, li


@component
def Panel(title: str, subtitle: str, children=None):
    return div(
        className="w-[22rem] max-w-full rounded-2xl border border-white/10 bg-zinc-900 p-5",
        children=[
            h2(title, className="text-lg font-semibold text-white"),
            p(subtitle, className="text-xs text-zinc-400"),
            div(children, className="mt-4 flex flex-col gap-3"),
        ],
    )


@component
def Streak(days: int, done: bool):
    return span(
        f"{days} day streak",
        className="rounded-full bg-emerald-500/15 px-2 py-0.5 text-xs text-emerald-300"
        if done
        else "rounded-full bg-white/5 px-2 py-0.5 text-xs text-zinc-400",
    )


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
