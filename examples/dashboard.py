"""Components from two other files: parts.py and widgets/stat.py."""

from spidder import component, state, div, h1

from parts import Button, Card
from widgets.stat import Stat


@component
def Dashboard():
    cups, set_cups = state(0)
    steps, set_steps = state(0)

    return div(
        h1("Today", className="text-2xl font-bold"),
        Card(
            "Goals",
            Stat("Water", cups, 8),
            Stat("Steps (thousands)", steps, 10),
        ),
        div(
            Button("+1 cup", primary=True, on_click=lambda: set_cups(cups + 1)),
            Button("+1k steps", on_click=lambda: set_steps(steps + 1)),
            className="flex gap-2",
        ),
        className="mx-auto mt-16 flex max-w-md flex-col gap-4",
    )
