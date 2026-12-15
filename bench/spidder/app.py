# The js-framework-benchmark app in spidder: the same page, button ids and
# row markup as the reference implementations in bench/frameworks, written
# the way the docs teach. Rows are a keyed list; each row's label and class
# are wires, so an update writes only what changed.
from spidder import component, state, div, h1, button, table, tbody, tr, td, a, span

ADJECTIVES = [
    "pretty", "large", "big", "small", "tall", "short", "long", "handsome", "plain", "quaint",
    "clean", "elegant", "easy", "angry", "crazy", "helpful", "mushy", "odd", "unsightly",
    "adorable", "important", "inexpensive", "cheap", "expensive", "fancy",
]
COLOURS = ["red", "yellow", "blue", "green", "pink", "brown", "purple", "brown", "white", "black", "orange"]
NOUNS = [
    "table", "chair", "house", "bbq", "desk", "car", "pony", "cookie", "sandwich", "burger",
    "pizza", "mouse", "keyboard",
]


def build(start: int, count: int) -> list:
    # Labels from the row's id: the same words as the reference apps, picked
    # by a cheap hash instead of a random number generator.
    rows = []
    for id in range(start, start + count):
        n = (id * 1103515245 + 12345) % 2147483648
        label = f"{ADJECTIVES[n % 25]} {COLOURS[n // 25 % 11]} {NOUNS[n // 275 % 13]}"
        rows.append({"id": id, "label": label})
    return rows


def update_every_10th(rows: list) -> list:
    return [{"id": row["id"], "label": row["label"] + " !!!"} if i % 10 == 0 else row for i, row in enumerate(rows)]


def swap(rows: list) -> list:
    if len(rows) <= 998:
        return rows
    swapped = list(rows)
    swapped[1] = rows[998]
    swapped[998] = rows[1]
    return swapped


@component
def Action(id: str, title: str, on_click):
    return div(
        className="col-sm-6 smallpad",
        children=[button(title, type="button", className="btn btn-primary btn-block", id=id, on_click=on_click)],
    )


@component
def Bench():
    rows, set_rows = state([])
    next_id, set_next_id = state(1)
    selected, set_selected = state(0)

    return div(
        className="container",
        children=[
            div(
                className="jumbotron",
                children=[
                    div(
                        className="row",
                        children=[
                            div(className="col-md-6", children=[h1("spidder keyed")]),
                            div(
                                className="col-md-6",
                                children=[
                                    div(
                                        className="row",
                                        children=[
                                            Action("run", "Create 1,000 rows", lambda: (set_rows(build(next_id, 1000)), set_next_id(next_id + 1000))),
                                            Action("runlots", "Create 10,000 rows", lambda: (set_rows(build(next_id, 10000)), set_next_id(next_id + 10000))),
                                            Action("add", "Append 1,000 rows", lambda: (set_rows(rows + build(next_id, 1000)), set_next_id(next_id + 1000))),
                                            Action("update", "Update every 10th row", lambda: set_rows(update_every_10th(rows))),
                                            Action("clear", "Clear", lambda: set_rows([])),
                                            Action("swaprows", "Swap Rows", lambda: set_rows(swap(rows))),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
            table(
                className="table table-hover table-striped test-data",
                children=[
                    tbody(
                        children=[
                            tr(
                                key=row["id"],
                                className="danger" if row["id"] == selected else "",
                                children=[
                                    td(str(row["id"]), className="col-md-1"),
                                    td(className="col-md-4", children=[a(row["label"], on_click=lambda: set_selected(row["id"]))]),
                                    td(
                                        className="col-md-1",
                                        children=[
                                            a(
                                                on_click=lambda: set_rows([r for r in rows if r["id"] != row["id"]]),
                                                children=[span(className="glyphicon glyphicon-remove", aria_hidden="true")],
                                            ),
                                        ],
                                    ),
                                    td(className="col-md-6"),
                                ],
                            )
                            for row in rows
                        ],
                    ),
                ],
            ),
            span(className="preloadicon glyphicon glyphicon-remove", aria_hidden="true"),
        ],
    )
