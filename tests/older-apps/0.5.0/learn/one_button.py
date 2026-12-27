from spidder import component, state, div, p
from spidder.ui import Button


@component
def Clicks():
    count, set_count = state(0)

    return div(
        className="flex flex-col items-center gap-3",
        children=[
            p(f"Clicks: {count}"),
            Button("Click me", on_click=lambda: set_count(count + 1)),
        ],
    )
