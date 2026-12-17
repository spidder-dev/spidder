from spidder import component, state, on_mount, div, p, button
from stepper import Stepper


def doubled(n: int) -> int:
    result = n * 2
    return result


@component
def App():
    count, set_count = state(0)
    twice = doubled(count)
    started, set_started = state(False)
    on_mount(lambda: set_started(True))
    return div(
        p(f"Count: {count}", id="count"),
        p(f"Twice: {twice}", id="twice"),
        p("Started" if started else "Starting", id="started"),
        button("Add one", id="add", on_click=lambda: set_count(count + 1)),
        Stepper(on_step=lambda: set_count(count + 5)),
    )
