"""Session timeout warning.

A payroll screen that signs you out after a spell without a click or a key.
A minute before it does, a dialog asks "Still there?" and counts down;
Stay signed in starts the clock again. Here the session lasts 90 seconds,
so you can watch it happen.
"""

from typing import Callable

from spidder import component, every, state, div, h1, h2, header, li, main, p, span, ul
from spidder.ui import Avatar, Badge, Button, Dialog, Icon

# Seconds without activity before signing out, and when to warn. A real app would use 15 or 30 minutes.
SESSION = 90
WARN = 60

RUNS = [
    {"name": "Ada Lovelace", "role": "Engineering", "amount": "$8,240.00", "status": "Ready"},
    {"name": "Grace Hopper", "role": "Engineering", "amount": "$8,910.00", "status": "Ready"},
    {"name": "Alan Turing", "role": "Research", "amount": "$7,450.00", "status": "Needs review"},
    {"name": "Katherine Johnson", "role": "Analytics", "amount": "$6,980.00", "status": "Ready"},
]


def clock(seconds: int) -> str:
    return f"{seconds // 60}:{seconds % 60:02d}"


@component
def Payroll():
    approved, set_approved = state(set())
    return main(
        div(
            [
                div(
                    p(label, className="text-xs text-zinc-500 dark:text-zinc-400"),
                    p(value, className="mt-1 text-base font-semibold tabular-nums text-zinc-950 dark:text-zinc-50"),
                    className="rounded-xl bg-zinc-50 dark:bg-zinc-800/50 px-4 py-3 ring-1 ring-zinc-950/[0.05] dark:ring-white/10",
                    key=label,
                )
                for label, value in [("Next run", "Dec 31"), ("People", "4"), ("Total", "$31,580")]
            ],
            className="grid grid-cols-3 gap-3",
        ),
        h2("To approve", className="mt-1 text-sm font-semibold text-zinc-950 dark:text-zinc-50"),
        ul(
            [
                li(
                    Avatar(run["name"], size="sm", className="bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"),
                    div(
                        p(run["name"], className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                        p(f"{run['role']} · {run['amount']}", className="text-xs text-zinc-500 dark:text-zinc-400"),
                        className="min-w-0 flex-1",
                    ),
                    Badge("Approved", tone="green")
                    if run["name"] in approved
                    else Button("Approve", on_click=lambda: set_approved(approved | {run["name"]}), variant="secondary", size="sm"),
                    className="flex items-center gap-3 px-4 py-3",
                    key=run["name"],
                )
                for run in RUNS
            ],
            className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
        ),
        className="flex flex-col gap-4 p-5 sm:p-6",
    )


@component
def Session(on_sign_out: Callable[[], None], on_time_out: Callable[[], None]):
    """Only on the page while signed in, so its clock stops when it leaves."""
    left, set_left = state(SESSION)
    warning = left <= WARN

    def tick():
        if left <= 1:
            on_time_out()
        else:
            set_left(left - 1)

    every(1, lambda: tick())

    def active():
        # Activity counts until the warning is up. From then on, only an answer to it does.
        if not warning:
            set_left(SESSION)

    return div(
        header(
            span(Icon("chart", size="sm"), className="grid size-9 place-items-center rounded-lg bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900"),
            div(
                h1("Payroll", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                p("December run", className="text-xs text-zinc-500 dark:text-zinc-400"),
                className="min-w-0 flex-1",
            ),
            span(
                Icon("clock", size="sm"),
                span(f"Signs out in {clock(left)}"),
                className="hidden items-center gap-1.5 rounded-full bg-zinc-100 dark:bg-zinc-800 px-2.5 py-1 text-xs text-zinc-600 dark:text-zinc-400 tabular-nums sm:flex",
            ),
            Button("Sign out", on_click=on_sign_out, variant="ghost", size="sm", icon="log-out"),
            className="flex items-center gap-3 border-b border-zinc-100 dark:border-zinc-800 px-5 py-4 sm:px-6",
        ),
        Payroll(),
        Dialog(
            "Still there?",
            lambda: set_left(SESSION),
            div(
                Button("Sign out", on_click=on_sign_out, variant="secondary"),
                Button("Stay signed in", on_click=lambda: set_left(SESSION)),
                className="flex justify-end gap-2",
            ),
            description=f"For your security, you'll be signed out in {clock(left)}.",
            icon="clock",
            size="sm",
        )
        if warning
        else None,
        on_click=active,
        on_keydown=lambda key: active(),
        className="w-full max-w-2xl overflow-hidden rounded-2xl bg-white dark:bg-zinc-900 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
        "ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )


@component
def App():
    signed_in, set_signed_in = state(True)
    timed_out, set_timed_out = state(False)

    def sign_out():
        set_timed_out(False)
        set_signed_in(False)

    def time_out():
        set_timed_out(True)
        set_signed_in(False)

    return (
        Session(on_sign_out=sign_out, on_time_out=time_out)
        if signed_in
        else div(
            span(Icon("log-out"), className="mb-2 grid size-11 place-items-center rounded-full bg-zinc-100 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400"),
            h1("You've been signed out" if timed_out else "Signed out", className="text-base font-semibold text-zinc-950 dark:text-zinc-50"),
            p(
                "Nothing happened for a while, so we signed you out to keep payroll safe." if timed_out else "See you next time.",
                role="status",
                className="text-sm text-zinc-500 dark:text-zinc-400",
            ),
            Button("Sign in again", on_click=lambda: set_signed_in(True), className="mt-4"),
            className="flex w-full max-w-sm flex-col items-center gap-2 rounded-2xl bg-white dark:bg-zinc-900 px-6 py-10 text-center "
            "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
        )
    )
