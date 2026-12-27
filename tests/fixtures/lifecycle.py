# on_mount, on_cleanup, every and after in a real browser:
# tests/browser/lifecycle.html. The page passes the callbacks, to record when
# each one runs.
from typing import Callable

from spidder import component, state, on_mount, on_cleanup, every, after, div, p, button, ul, li


@component
def Ticker(on_ready: Callable[[], None], on_gone: Callable[[], None]):
    ticks, set_ticks = state(0)
    every(0.05, lambda: set_ticks(ticks + 1))
    on_mount(lambda: on_ready())
    on_cleanup(lambda: on_gone())
    return p(f"ticks {ticks}", className="ticker")


@component
def Toast(name: str, on_expire: Callable[[str], None]):
    after(0.1, lambda: on_expire(name))
    return p(name, className="toast")


@component
def Row(name: str, on_gone: Callable[[str], None]):
    on_cleanup(lambda: on_gone(name))
    return li(name, className="row")


@component
def Lifecycle(
    on_ready: Callable[[], None],
    on_gone: Callable[[str], None],
    on_expire: Callable[[str], None],
):
    show, set_show = state(True)
    toast, set_toast = state(True)
    rows, set_rows = state(["a", "b", "c"])
    return div(
        className="life",
        children=[
            Ticker(on_ready=on_ready, on_gone=lambda: on_gone("ticker")) if show else None,
            Toast("kept", on_expire=on_expire),
            Toast("cancelled", on_expire=on_expire) if toast else None,
            ul([Row(r, key=r, on_gone=on_gone) for r in rows]),
            button("hide", className="hide", on_click=lambda: set_show(False)),
            button("show", className="show", on_click=lambda: set_show(True)),
            button("no toast", className="no-toast", on_click=lambda: set_toast(False)),
            button("drop b", className="drop", on_click=lambda: set_rows([r for r in rows if r != "b"])),
        ],
    )


@component
def Kid(name: str, on_event: Callable[[str], None]):
    on_mount(lambda: on_event(f"mount {name}"))
    on_cleanup(lambda: on_event(f"cleanup {name}"))
    return p(name, className="kid")


@component
def Family(on_event: Callable[[str], None]):
    # A parent's on_mount runs before its children's, and its on_cleanup too.
    on_mount(lambda: on_event("mount parent"))
    on_cleanup(lambda: on_event("cleanup parent"))
    return div(Kid("a", on_event=on_event), Kid("b", on_event=on_event), className="family")
