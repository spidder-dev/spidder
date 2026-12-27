from typing import Callable

from spidder import component, state, after, div, p, button, span


@component
def Notice(on_timeout: Callable[[], None], on_dismiss: Callable[[], None]):
    # Fires once, two seconds after the notice appears, unless it left first.
    after(2, lambda: on_timeout())
    return div(
        className="flex items-center gap-3 rounded-lg bg-emerald-500/15 px-4 py-2 text-sm text-emerald-300",
        children=[
            span("Saved. This closes itself in 2 seconds."),
            button("Dismiss", className="text-xs text-white underline", on_click=lambda: on_dismiss()),
        ],
    )


@component
def SaveButton():
    shown, set_shown = state(False)
    timed_out, set_timed_out = state(0)
    dismissed, set_dismissed = state(0)

    return div(
        className="flex w-96 max-w-full flex-col items-center gap-4",
        children=[
            button("Save", className="sp-live-btn sp-live-btn-primary", on_click=lambda: set_shown(True)),
            Notice(
                on_timeout=lambda: (set_shown(False), set_timed_out(timed_out + 1)),
                on_dismiss=lambda: (set_shown(False), set_dismissed(dismissed + 1)),
            )
            if shown
            else p("Nothing to say yet.", className="text-sm text-zinc-500"),
            p(
                f"Closed by its timer: {timed_out} · dismissed early: {dismissed}",
                className="font-mono text-xs text-zinc-400",
            ),
        ],
    )
