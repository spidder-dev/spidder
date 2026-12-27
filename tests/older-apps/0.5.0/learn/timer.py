from typing import Callable

from spidder import component, state, every, on_mount, on_cleanup, div, p, button, span, li, ul


@component
def Stopwatch(on_event: Callable[[str], None]):
    # A timer that belongs to this component: it starts when the stopwatch
    # appears and stops by itself when it leaves. There is nothing to stop.
    seconds, set_seconds = state(0)
    every(1, lambda: set_seconds(seconds + 1))
    on_mount(lambda: on_event("on_mount: the stopwatch is on the page"))
    on_cleanup(lambda: on_event("on_cleanup: the stopwatch left, and its timer stopped"))
    return p(f"{seconds}s", className="sp-live-value font-mono text-5xl font-semibold text-white")


@component
def Timer():
    shown, set_shown = state(True)
    log, set_log = state([])

    return div(
        className="flex w-96 max-w-full flex-col items-center gap-4",
        children=[
            Stopwatch(on_event=lambda line: set_log(log + [f"{len(log) + 1}. {line}"]))
            if shown
            else p("Hidden. No timer is running.", className="text-sm text-zinc-500"),
            button(
                "Hide the stopwatch" if shown else "Show it again",
                className="sp-live-btn",
                on_click=lambda: set_shown(not shown),
            ),
            ul(
                className="w-full space-y-1 font-mono text-xs text-zinc-400",
                children=[li(line, key=line) for line in log],
            ),
        ],
    )
