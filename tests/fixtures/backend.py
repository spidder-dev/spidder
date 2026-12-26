# A page on the backend in tests/fixtures/backend/main.py, through the file
# `spidder api` made of it (parts/backend.py): tests/browser/backend.html.
from spidder import component, div, fetch, input, p, post, state

from parts.backend import Got, Line, add_order_url, list_products_url, order_note_url


@component
def Note(name: str):
    data, loading, error = fetch(order_note_url("7", name))
    got: Got | None = data
    return p(error or f"{got['values'] if got else ''}", className="note")


@component
def Backend():
    name, set_name = state("start")
    save, saving, failed = post(add_order_url(), headers={"x-token": "t"})
    line: Line = {"class": "a", "unit-price": 2.5}
    return div(
        input(value=name, on_input=set_name, className="name"),
        p(list_products_url(q=name, tags=[name, "b"], from_="2026-01-01"), className="address"),
        p(f"{line['class']} {line['unit-price']} {line.get('note')}", className="line", on_click=lambda: save(line)),
        div([Note(one, key=one) for one in [name]]),
    )
