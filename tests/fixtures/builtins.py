# Components named like JavaScript's built-ins: tests/browser/builtins.html.
# The runtime calls Number(), new Map() and new Set(); a component of the
# same name must not take their place, in the release bundle above all.
from spidder import component, state, div, p, button, input


@component
def Number(value: int):
    return p(f"number {value}", className="number")


@component
def Map(place: str):
    return p(f"map of {place}", className="map")


@component
def Set(size: int):
    return p(f"set of {size}", className="set")


@component
def App():
    count, set_count = state(1)
    text, set_text = state("41")
    parsed = int(text)
    return div(
        Number(parsed + count),
        Map("Paris"),
        Set(count),
        button("more", className="more", on_click=lambda: set_count(count + 1)),
        input(value=text, className="text", on_input=lambda t: set_text(t)),
    )
