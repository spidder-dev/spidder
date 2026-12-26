"""What an editor says of a page that uses the file `spidder api` made of
tests/fixtures/backend/main.py.

    pyright -p tests/types

As in uses.py: the first half is right code, and each line of the second is
wrong, and marked so.
"""

from typing import Any

from backend import Line, LineInput, Node, add_order_url, list_orders_url
from spidder import component, div, fetch, p, post


@component
def Orders() -> Any:
    data, loading, error, reload = fetch(list_orders_url())
    lines: list[Line] | None = data["items"] if data else None
    add, adding, add_error = post(add_order_url(), then=reload)

    def again() -> None:
        # What has a default can be left out of what is sent.
        new: LineInput = {"class": "a", "unit-price": 2.5}
        add(new)

    # What has a default is always there in what arrives.
    return div([p(f"{line['class']} x{line['count']}", key=str(i)) for i, line in enumerate(lines or [])], on_click=again)


def sizes(node: Node) -> list[str]:
    return [node["size"], *(size for child in node["children"] for size in sizes(child))]


def wrong(line: Line, node: Node) -> Any:
    line["amount"]  # type: ignore
    # It may be missing, as far as the backend's description says.
    line["note"]  # type: ignore
    partly: Line = {"class": "a", "unit-price": 2.5}  # type: ignore
    return partly, node["size"] + 1  # type: ignore
