from typing import Optional

from spidder import component, state, div, span, p, button


@component
def FileCard(file: dict):
    # Worked out from a prop: must not run once the parent has closed the card.
    size = file["size"] * 2
    return span(f"{file['name']} {size}", className="card")


@component
def Upload(file: Optional[dict], busy: bool):
    # A branch inside a branch. When an upload ends, `busy` and `file` change
    # together: the inner branch must not be rebuilt for a file that is gone.
    return (
        div(children=[span(file["name"]), span("busy", className="busy") if busy else span(f"size {file['size']}", className="size")])
        if file
        else p("no file", className="empty")
    )


@component
def Closing():
    file, set_file = state({"name": "a.png", "size": 3})
    busy, set_busy = state(True)
    return div(
        children=[
            button("clear", className="clear-btn", on_click=lambda: set_file(None)),
            button("again", className="again-btn", on_click=lambda: (set_file({"name": "b.png", "size": 5}), set_busy(True))),
            button("done", className="done-btn", on_click=lambda: (set_busy(False), set_file(None))),
            FileCard(file) if file else p("none", className="none"),
            Upload(file, busy),
        ]
    )
