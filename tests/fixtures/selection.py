# 1,000 component rows sharing a `selected` prop: tests/browser/selection.html
# counts the exact DOM work each change costs.
from typing import Callable

from spidder import component, ul, li, span, button


@component
def Row(item: dict, selected: int, on_pick: Callable[[int], None]):
    return li(
        className="selected" if item["id"] == selected else "",
        children=[span(item["label"]), button("pick", on_click=lambda: on_pick(item["id"]))],
    )


@component
def Selection(rows: list, selected: int, on_pick: Callable[[int], None]):
    return ul([Row(r, selected, key=r["id"], on_pick=on_pick) for r in rows])
