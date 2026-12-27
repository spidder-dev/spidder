from typing import Callable

from spidder import component, state, div, h3, p, button, span


@component
def Card(title: str, children=None):
    return div(
        className="w-80 max-w-full rounded-2xl border border-white/10 bg-zinc-900 p-5",
        children=[
            h3(title, className="text-sm font-semibold text-white"),
            div(children, className="mt-3"),
        ],
    )


@component
def Swatch(name: str, on_pick: Callable[[str], None]):
    return button(
        name,
        className="rounded-lg border border-white/15 px-3 py-1.5 text-xs capitalize text-zinc-200 hover:border-white/40",
        on_click=lambda: on_pick(name),
    )


@component
def Studio():
    color, set_color = state("red")

    return Card(
        "Pick a colour",
        children=[
            div(
                className="flex gap-2",
                children=[
                    Swatch("red", on_pick=lambda c: set_color(c)),
                    Swatch("green", on_pick=lambda c: set_color(c)),
                    Swatch("blue", on_pick=lambda c: set_color(c)),
                ],
            ),
            div(
                className="mt-4 flex items-center gap-3",
                children=[
                    span(
                        "",
                        className="size-8 rounded-full bg-red-500"
                        if color == "red"
                        else "size-8 rounded-full bg-emerald-500"
                        if color == "green"
                        else "size-8 rounded-full bg-sky-500",
                    ),
                    p(f"You picked {color}.", className="text-sm text-zinc-300"),
                ],
            ),
        ],
    )
