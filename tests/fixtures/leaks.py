# What tests/leaks.mjs mounts and removes thousands of times, to check that
# nothing stays behind: elements, effects, timers or listeners. Panel holds
# one of each kind of thing that must be let go: a wire to shared state, an
# every() timer, and an element handed to JavaScript with use=.
from parts.store import cart, set_cart
from spidder import Router, button, component, div, every, js, li, navigate, p, span, state, ul


@js("./js/tracked.js")
def track(element, label: str): ...


@component
def Panel(name: str):
    ticks, set_ticks = state(0)
    every(0.05, lambda: set_ticks(ticks + 1))
    return div(
        className="panel",
        children=[
            span(f"{len(cart)} in cart", className="badge"),
            p(f"{name}: ticks {ticks}", className="ticks"),
            div(className="tracked", use=lambda el: track(el, name)),
            button("Add", className="add", on_click=lambda: set_cart(cart + [name])),
        ],
    )


@component
def Row(item: dict):
    return li(item["label"], className="row")


@component
def Leaks():
    shown, set_shown = state(False)
    rows, set_rows = state([])
    return div(
        button("Toggle", className="toggle", on_click=lambda: set_shown(not shown)),
        button("Fill", className="fill", on_click=lambda: set_rows([{"id": i, "label": f"row {i}"} for i in range(200)])),
        button("Clear", className="clear", on_click=lambda: set_rows([])),
        Panel("shown") if shown else None,
        ul(children=[Row(row, key=row["id"]) for row in rows]),
    )


@component
def First():
    return div(Panel("first"), button("Next", className="next", on_click=lambda: navigate("/leaks/second")))


@component
def Second():
    return div(Panel("second"), button("Back", className="back", on_click=lambda: navigate("/leaks/first")))


@component
def Pages():
    return Router({"/leaks/first": First, "/leaks/second": Second})
