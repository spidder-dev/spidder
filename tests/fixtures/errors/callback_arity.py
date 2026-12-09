from typing import Callable

from spidder import component, button


@component
def DeleteButton(on_delete: Callable[[int], None]):
    return button("Delete", on_click=lambda: on_delete())
