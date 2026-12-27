"""Load more.

A workspace's activity, ten events at a time. Load more fetches the next page
and adds it below the last; the pages already there stay as they are. At the
end of the log the button gives way to a note saying so, and a page that
fails to load offers to try again without losing the ones above.
"""

from typing import Callable

from spidder import component, fetch, focus, state, unique_id, div, h1, li, p, span, ul
from spidder.ui import Avatar, Button, Skeleton

PLAIN = "bg-none bg-zinc-100 text-zinc-700 shadow-none"


@component
def Event(event: dict):
    return li(
        className="flex items-start gap-3 px-5 py-3 sm:px-6",
        children=[
            Avatar(event["who"], size="sm", className=PLAIN),
            div(
                className="min-w-0 flex-1",
                children=[
                    p(
                        className="text-sm text-zinc-600",
                        children=[span(event["who"], className="font-medium text-zinc-900"), f" {event['did']} ", span(event["what"], className="font-medium text-zinc-900")],
                    ),
                    p(event["when"], className="mt-0.5 text-xs text-zinc-500"),
                ],
            ),
        ],
    )


@component
def LoadingEvent():
    return li(
        className="flex items-center gap-3 px-5 py-3.5 sm:px-6",
        children=[Skeleton("2rem", "2rem", round=True), div(className="flex flex-1 flex-col gap-2", children=[Skeleton("70%"), Skeleton("20%", "0.75rem")])],
    )


@component
def Page(number: int, last: bool, anchor: str, on_more: Callable[[], None]):
    """One page of the log, which fetches itself. Only the last page shows what comes next."""
    answer, loading, error, reload = fetch(f"/api/activity?page={number}")
    more = answer is not None and answer["page"] < answer["pages"]

    return div(
        # Load more moves the keyboard focus here, so the next Tab goes on from the new events.
        id=anchor,
        tabindex="-1",
        aria_busy="true" if loading else "false",
        className="border-t border-zinc-100 focus:outline-none",
        children=[
            ul(aria_hidden="true", className="divide-y divide-zinc-100", children=[LoadingEvent(key=str(n)) for n in range(3)])
            if answer is None and not error
            else ul(className="divide-y divide-zinc-100", children=[Event(event, key=event["id"]) for event in answer["items"]])
            if answer is not None
            else None,
            div(
                className="flex flex-col items-center gap-2 border-t border-zinc-100 px-5 py-4 text-center sm:px-6",
                children=[
                    p(
                        (f"Couldn't load the activity ({error})." if number == 1 else f"Couldn't load more ({error}).") if error else f"Showing {(answer['page'] - 1) * answer['size'] + len(answer['items'])} of {answer['total']}" if answer else "Loading…",
                        role="alert" if error else None,
                        className="text-xs " + ("text-red-600" if error else "text-zinc-500"),
                    ),
                    Button("Try again", on_click=reload, variant="secondary", size="sm")
                    if error
                    else Button("Load more", on_click=on_more, variant="secondary", size="sm", end_icon="chevron-down", loading=loading)
                    if more or answer is None
                    else p("That's everything since the workspace was made.", className="text-sm text-zinc-500"),
                ],
            )
            if last
            else None,
        ],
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
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="px-5 py-5 sm:px-6",
                children=[
                    h1("Activity", className="text-base font-semibold tracking-tight text-zinc-950"),
                    p("Everything that happened in the Orbit workspace, newest first.", className="mt-0.5 text-sm text-zinc-500"),
                ],
            ),
            div(children=[Page(n, n == shown, f"{log}-{n}", on_more=more, key=str(n)) for n in range(1, shown + 1)]),
        ],
    )
