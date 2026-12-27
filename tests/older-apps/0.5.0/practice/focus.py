"""A focus timer: 25 minutes of work, 5 of rest, and a count of what you finished.

The ticking lives in its own component, shown only while the timer runs. Pause, and the
component leaves the page, so its timer stops by itself: there is nothing to clean up.

Concepts: lifetime (every), state, conditional rendering.
"""

from typing import Callable

from spidder import button, component, div, every, h2, p, span, state
from spidder.ui import Progress

FOCUS = 25 * 60
REST = 5 * 60


def clock(seconds):
    return f"{seconds // 60:02d}:{seconds % 60:02d}"


@component
def Ticker(on_tick: Callable[[], None]):
    every(1, lambda: on_tick())
    return span("running", className="text-xs font-medium text-emerald-600")


@component
def FocusTimer():
    resting, set_resting = state(False)
    left, set_left = state(FOCUS)
    running, set_running = state(False)
    done, set_done = state(0)

    length = REST if resting else FOCUS
    percent = round((length - left) / length * 100)

    return div(
        className="mx-auto flex w-full max-w-sm flex-col items-center gap-5 rounded-2xl bg-white p-6 text-center shadow-sm ring-1 ring-zinc-950/5",
        children=[
            div(
                className="flex w-full items-center justify-between",
                children=[
                    h2("Rest" if resting else "Focus", className="text-lg font-semibold text-zinc-900"),
                    # Only on the page while running; its every() starts and stops with it.
                    # A setter changes its value at once, so resting is set last, after the calls that read it.
                    Ticker(
                        on_tick=lambda: set_left(left - 1)
                        if left > 1
                        else (set_left(FOCUS if resting else REST), set_done(done + (0 if resting else 1)), set_resting(not resting)),
                    )
                    if running
                    else span("paused", className="text-xs font-medium text-zinc-400"),
                ],
            ),
            span(clock(left), className="font-mono text-6xl font-semibold tracking-tight text-zinc-900 tabular-nums"),
            div(className="w-full", children=[Progress(percent, tone="green" if resting else "accent")]),
            div(
                className="flex gap-2",
                children=[
                    button(
                        "Pause" if running else "Start",
                        className="w-24 rounded-lg bg-zinc-900 py-2 text-sm font-medium text-white",
                        on_click=lambda: set_running(not running),
                    ),
                    button(
                        "Reset",
                        className="rounded-lg bg-zinc-100 px-4 py-2 text-sm text-zinc-700",
                        on_click=lambda: (set_running(False), set_left(length)),
                    ),
                    button(
                        "Skip",
                        className="rounded-lg bg-zinc-100 px-4 py-2 text-sm text-zinc-700",
                        on_click=lambda: (set_left(FOCUS if resting else REST), set_resting(not resting)),
                    ),
                ],
            ),
            p(
                f"{done} focus session{'' if done == 1 else 's'} done today.",
                className="text-sm text-zinc-500",
            ),
        ],
    )
