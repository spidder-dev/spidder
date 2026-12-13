# Props that build elements: tests/browser/cells.html. A component calls
# `cell(row, key)` in its view; the caller's lambda builds what goes there,
# or gives None for the component's own.
from typing import Callable
from spidder import component, state, Element, div, table, tr, td, span, button, ul, li


@component
def Grid(columns: list, rows: list, cell: Callable[[dict, str], Element] = None):
    return table(
        className="grid",
        children=[
            tr(
                children=[
                    td(
                        cell(row, column) or span(str(row[column]), className="own")
                        if cell
                        else span(str(row[column]), className="own"),
                        key=column,
                    )
                    for column in columns
                ],
                key=row["id"],
            )
            for row in rows
        ],
    )


@component
def Framed(rows: list, cell: Callable[[dict, str], Element] = None):
    # Passes the caller's lambda on, to a component that calls it.
    return div(Grid(["name", "score"], rows, cell=cell), className="framed")


@component
def Star(name: str):
    return span("★ " + name, className="star")


@component
def Names(items: list, item: Callable[[str], Element] = None):
    return ul([li(item(name) or span(name, className="plain"), key=name) for name in items])


@component
def NoGuard(cell: Callable[[str], Element] = None):
    # Calls the prop without checking it was given: Python's TypeError.
    return div(cell("x"))


@component
def App():
    people, set_people = state([
        {"id": 1, "name": "Ada", "score": 3, "vip": False},
        {"id": 2, "name": "Grace", "score": 5, "vip": True},
    ])
    deleted, set_deleted = state(0)
    return div(
        div(f"deleted {deleted}", className="deleted"),
        button("rename", className="rename", on_click=lambda: set_people(
            [{**p, "name": p["name"] + "!"} if p["id"] == 1 else p for p in people])),
        button("crown", className="crown", on_click=lambda: set_people(
            [{**p, "vip": not p["vip"]} if p["id"] == 1 else p for p in people])),
        div(
            Grid(
                ["name", "score", "id"],
                people,
                cell=lambda row, key: button(
                    "Delete " + row["name"],
                    className="delete",
                    on_click=lambda: (
                        set_people([p for p in people if p["id"] != row["id"]]),
                        set_deleted(deleted + 1),
                    ),
                )
                if key == "id"
                else Star(row["name"])
                if key == "name" and row["vip"]
                else None,
            ),
            className="custom",
        ),
        div(Grid(["name", "score"], people), className="plain-grid"),
        Framed(people, cell=lambda row, key: span(f"{row[key]} pts", className="pts") if key == "score" else None),
        Names(["a", "b"], item=lambda name: span(name.upper(), className="upper") if name == "b" else None),
    )
