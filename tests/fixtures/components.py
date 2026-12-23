# Exercises props and composition in a real browser: tests/browser/components.html.
from typing import Callable

from spidder import component, state, div, p, span, button, ul, li, input


@component
def Label(text: str, tone: str = "slate"):
    return span(text, className=f"label tone-{tone}")


@component
def Counter(start: int = 0):
    # Each instance owns its own state.
    count, set_count = state(start)
    return div(
        className="counter",
        children=[
            span(f"{count}", className="value"),
            button("+", className="inc", on_click=lambda: set_count(count + 1)),
        ],
    )


@component
def Panel(title: str, children=None, open: bool = True):
    return div(
        className="panel",
        children=[
            p(title, className="title"),
            div(children, className="body") if open else None,
        ],
    )


@component
def Section(title: str, *children):
    # `*children` takes the extra positional arguments, as in Python.
    return div(p(title, className="section-title"), children, className="section")


@component
def Column(*items, children=None, gap: str = "md"):
    # Content by position, by `children=`, or both: by position first.
    return div(items, children, className=f"column gap-{gap}")


@component
def Picker(items: list, on_pick: Callable[[str], None]):
    return p("No items", className="empty") if not items else ul(
        className="picker",
        children=[li(button(item, on_click=lambda: on_pick(item)), key=item) for item in items],
    )


@component
def Toolbar(on_pick: Callable[[str], None]):
    # Passes its callback on, unchanged.
    return Picker(["a", "b", "c"], on_pick=on_pick)


@component
def Row(item: dict, on_remove: Callable[[int], None]):
    return li(
        className="row",
        children=[
            span(item["name"], className="done" if item["done"] else "open"),
            button("x", className="remove", on_click=lambda: on_remove(item["id"])),
        ],
    )


@component
def Dialog(on_close=None):
    # Without a callback, the button simply has no handler.
    return button("close", className="close", on_click=on_close)


@component
def Components():
    count, set_count = state(0)
    show, set_show = state(True)
    picked, set_picked = state("none")
    busy, set_busy = state(False)
    rows, set_rows = state([
        {"id": 1, "name": "one", "done": False},
        {"id": 2, "name": "two", "done": True},
        {"id": 3, "name": "three", "done": False},
    ])

    return div(
        className="app",
        children=[
            Label(f"Count {count}", tone="red" if count > 2 else "slate"),
            Label("static"),
            Counter(),
            Counter(start=10),
            Panel(
                "Panel",
                open=show,
                children=[p(f"inside {count}", className="inside"), span("second", className="second")],
            ),
            Section("Section", p(f"first {count}", className="first"), "loose text", span("third", className="third")),
            Section("Empty section"),
            Column(p("by position", className="pos"), children=[p("by name", className="kw")], gap="lg"),
            Column(children=[p("only by name", className="only-kw")]),
            button("toggle", className="toggle", on_click=lambda: set_show(not show)),
            button("inc", className="app-inc", on_click=lambda: set_count(count + 1)),
            # A setter passed straight on, as a callback prop.
            Toolbar(on_pick=set_picked),
            Picker([], on_pick=lambda value: set_picked(value)),
            p(f"picked {picked}", className="picked"),
            ul(
                className="rows",
                children=[
                    Row(r, key=r["id"], on_remove=lambda id: set_rows([x for x in rows if x["id"] != id]))
                    for r in rows
                ],
            ),
            button("reverse", className="reverse", on_click=lambda: set_rows(list(reversed(rows)))),
            button("finish", className="finish", on_click=lambda: set_rows([{**x, "done": True} for x in rows])),
            button(
                "save",
                className="save",
                disabled=busy,
                aria_label=None if busy else "save now",
                on_click=lambda: set_busy(True),
            ),
            button("unbusy", className="unbusy", on_click=lambda: set_busy(False)),
            Dialog(),
            input(type="checkbox", className="check", checked=busy),
            input(className="name", value=picked),
        ],
    )
