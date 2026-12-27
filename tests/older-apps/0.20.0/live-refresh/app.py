"""Live data that refreshes itself.

A status page that loads again every 30 seconds, says when it was last
updated, and has a Pause button for anyone who wants it to sit still. A
refresh that fails keeps what was there, and says so.
"""

from spidder import component, every, fetch, state, div, footer, h1, li, p, span, ul
from spidder.ui import Badge, Button, Skeleton

# How often to load again, in seconds.
EVERY = 30

TONES = {"Operational": "green", "Degraded": "amber", "Outage": "red"}
DOTS = {"Operational": "bg-emerald-500", "Degraded": "bg-amber-500", "Outage": "bg-red-500"}


def ago(seconds: int) -> str:
    if seconds < 5:
        return "just now"
    if seconds < 60:
        return f"{seconds}s ago"
    return f"{seconds // 60} min ago"


@component
def ServiceRow(service: dict):
    return li(
        className="flex items-center gap-3 px-5 py-3 sm:px-6",
        children=[
            span(className="size-2 shrink-0 rounded-full " + DOTS[service["status"]], aria_hidden="true"),
            p(service["name"], className="min-w-0 flex-1 truncate text-sm font-medium text-zinc-900"),
            span(f"{service['latency']} ms", className="hidden w-16 text-right text-xs tabular-nums text-zinc-500 sm:block"),
            Badge(service["status"], tone=TONES[service["status"]]),
        ],
    )


@component
def Status():
    status, loading, error, reload = fetch("/api/status")
    # Seconds since the last load started, counted by the timer below rather than read from a clock.
    since, set_since = state(0)
    paused, set_paused = state(False)

    def refresh():
        set_since(0)
        reload()

    def tick():
        if not paused and since + 1 >= EVERY:
            refresh()
        else:
            set_since(since + 1)

    every(1, lambda: tick())

    services = status["services"] if status else []
    down = [s for s in services if s["status"] != "Operational"]
    if not status:
        headline = ""
    elif not down:
        headline = "All systems operational"
    else:
        headline = f"{len(down)} {'service' if len(down) == 1 else 'services'} affected"

    if loading and status is None:
        note = ["Loading…"]
    elif loading:
        note = ["Refreshing…"]
    elif error:
        note = [f"Couldn't refresh ({error})", "Paused" if paused else f"Trying again in {EVERY - since}s"]
    elif paused:
        note = [f"Updated {ago(since)}", "Paused"]
    else:
        note = [f"Updated {ago(since)}", f"Next in {EVERY - since}s"]
    fastest = min([s["latency"] for s in services]) if services else 0
    average = round(sum([s["latency"] for s in services]) / len(services)) if services else 0

    return div(
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
        "ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="flex items-center gap-3 border-b border-zinc-100 px-5 py-5 sm:px-6",
                children=[
                    div(
                        className="min-w-0 flex-1",
                        children=[
                            h1("System status", className="text-base font-semibold tracking-tight text-zinc-950"),
                            p(headline or "Checking…", className="mt-0.5 text-sm " + ("text-amber-700" if down else "text-zinc-500")),
                        ],
                    ),
                    Badge("Live", tone="green", dot=True) if not paused else Badge("Paused", tone="slate", dot=True),
                ],
            ),
            div(
                className="grid grid-cols-3 divide-x divide-zinc-100 border-b border-zinc-100",
                children=[
                    div(
                        className="px-5 py-3.5 sm:px-6",
                        children=[p(label, className="text-xs text-zinc-500"), p(value, className="mt-0.5 text-base font-semibold tabular-nums text-zinc-950")],
                        key=label,
                    )
                    for label, value in [
                        ("Up", f"{len(services) - len(down)} of {len(services)}"),
                        ("Average", f"{average} ms"),
                        ("Fastest", f"{fastest} ms"),
                    ]
                ],
            )
            if services
            else None,
            ul(
                aria_hidden="true",
                className="divide-y divide-zinc-100",
                children=[
                    li(className="flex items-center gap-3 px-5 py-3.5 sm:px-6", children=[Skeleton("45%"), Skeleton("4.5rem", className="ml-auto")], key=str(n))
                    for n in range(6)
                ],
            )
            if status is None and not error
            else p(f"Couldn't load the status ({error}).", role="alert", className="px-6 py-12 text-center text-sm text-red-600")
            if status is None
            else ul(className="divide-y divide-zinc-100", children=[ServiceRow(service, key=service["name"]) for service in services]),
            footer(
                className="flex flex-wrap items-center gap-x-3 gap-y-2 border-t border-zinc-100 bg-zinc-50/70 px-5 py-3 sm:px-6",
                children=[
                    p(
                        className="min-w-0 flex-1 text-xs tabular-nums " + ("text-amber-700" if error else "text-zinc-500"),
                        children=[span(part if i == 0 else f" · {part}", className="whitespace-nowrap", key=str(i)) for i, part in enumerate(note)],
                    ),
                    Button("Resume" if paused else "Pause", on_click=lambda: set_paused(not paused), variant="ghost", size="sm"),
                    Button("Refresh", on_click=refresh, variant="secondary", size="sm", loading=loading),
                ],
            ),
            # Read out when the headline changes, not at every tick.
            span(headline, aria_live="polite", className="sr-only"),
        ],
    )
