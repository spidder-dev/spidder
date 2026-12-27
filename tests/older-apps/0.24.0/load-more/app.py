"""Load more.

A workspace's activity, ten events at a time. Load more fetches the next page
and adds it below the last; the pages already there stay as they are. At the
end of the log the button gives way to a note saying so, and a page that
fails to load offers to try again without losing the ones above.
"""

from typing import Callable

from spidder import component, fetch, focus, state, unique_id, div, h1, li, p, span, ul
from spidder.ui import Avatar, Button, Skeleton

PLAIN = "bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"


@component
def Event(event: dict):
    return li(
        Avatar(event["who"], size="sm", className=PLAIN),
        div(
            p(
                span(event["who"], className="font-medium text-zinc-900 dark:text-zinc-100"),
                f" {event['did']} ",
                span(event["what"], className="font-medium text-zinc-900 dark:text-zinc-100"),
                className="text-sm text-zinc-600 dark:text-zinc-400",
            ),
            p(event["when"], className="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400"),
            className="min-w-0 flex-1",
        ),
        className="flex items-start gap-3 px-5 py-3 sm:px-6",
    )


@component
def LoadingEvent():
    return li(
        Skeleton("2rem", "2rem", round=True),
        div(Skeleton("70%"), Skeleton("20%", "0.75rem"), className="flex flex-1 flex-col gap-2"),
        className="flex items-center gap-3 px-5 py-3.5 sm:px-6",
    )


@component
def Page(number: int, last: bool, anchor: str, on_more: Callable[[], None]):
    """One page of the log, which fetches itself. Only the last page shows what comes next."""
    answer, loading, error, reload = fetch(f"/api/activity?page={number}")
    more = answer is not None and answer["page"] < answer["pages"]

    return div(
        ul([LoadingEvent(key=str(n)) for n in range(3)], aria_hidden="true", className="divide-y divide-zinc-100 dark:divide-zinc-800")
        if answer is None and not error
        else ul([Event(event, key=event["id"]) for event in answer["items"]], className="divide-y divide-zinc-100 dark:divide-zinc-800")
        if answer is not None
        else None,
        div(
            p(
                (f"Couldn't load the activity ({error})." if number == 1 else f"Couldn't load more ({error}).") if error else f"Showing {(answer['page'] - 1) * answer['size'] + len(answer['items'])} of {answer['total']}" if answer else "Loading…",
                role="alert" if error else None,
                className="text-xs " + ("text-red-600 dark:text-red-400" if error else "text-zinc-500 dark:text-zinc-400"),
            ),
            Button("Try again", on_click=reload, variant="secondary", size="sm")
            if error
            else Button("Load more", on_click=on_more, variant="secondary", size="sm", end_icon="chevron-down", loading=loading)
            if more or answer is None
            else p("That's everything since the workspace was made.", className="text-sm text-zinc-500 dark:text-zinc-400"),
            className="flex flex-col items-center gap-2 border-t border-zinc-100 dark:border-zinc-800 px-5 py-4 text-center sm:px-6",
        )
        if last
        else None,
        # Load more moves the keyboard focus here, so the next Tab goes on from the new events.
        id=anchor,
        tabindex="-1",
        aria_busy="true" if loading else "false",
        className="border-t border-zinc-100 dark:border-zinc-800 focus:outline-none",
    )


@component
def Activity():
    shown, set_shown = state(1)
    log = unique_id("log")

    def more():
        # Worked out before the setter runs: after it, `shown` already reads the new count.
        coming = shown + 1
        set_shown(coming)
        focus(f"{log}-{coming}")

    return div(
        div(
            h1("Activity", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
            p("Everything that happened in the Orbit workspace, newest first.", className="mt-0.5 text-sm text-zinc-500 dark:text-zinc-400"),
            className="px-5 py-5 sm:px-6",
        ),
        div([Page(n, n == shown, f"{log}-{n}", on_more=more, key=str(n)) for n in range(1, shown + 1)]),
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white dark:bg-zinc-900 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )
