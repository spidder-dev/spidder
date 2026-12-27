# A row for tests/fixtures/places/app.py, in a file of its own.
from typing import Callable

from spidder import button, component, li


@component
def Row(todo: dict, on_delete: Callable[[int], None]):
    return li(  # @row
        todo["text"],
        button("x", id="delete", on_click=lambda: on_delete(todo["id"])),  # @delete
        id="row",
    )
