from datetime import date

from spidder import button, component, div, state
from spidder.ui import Badge, Stat


@component
def Named(label: str):
    return div(label, id="named")


@component
def App():
    # Each of these is a number or a date where the component says `str`. It
    # worked in 0.24.0, so it works until a warning has said otherwise.
    count, set_count = state(3)
    return div(
        Stat(label="Orders", value=count),
        Badge(count),
        Named(label=date(2027, 1, 5)),
        button("Add", on_click=lambda: set_count(count + 1)),
    )
