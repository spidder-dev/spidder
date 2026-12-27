"""Load a list from an API.

Placeholder rows while the first load runs, an error with a Retry button if
it fails, and a Refresh button that keeps the list on screen while it reloads.
"""

from spidder import component, fetch, div, h1, p, span, ul, li
from spidder.ui import Avatar, Badge, Button, Icon, Skeleton

TONES = {"Paid": "green", "Pending": "amber", "Refunded": "slate"}


def money(cents: int) -> str:
    return f"${cents / 100:,.2f}"


@component
def Summary(orders: list):
    """Three figures worked out from the list: they change with it."""
    paid = sum([order["total"] for order in orders if order["status"] == "Paid"])
    pending = len([order for order in orders if order["status"] == "Pending"])
    return div(
        className="grid grid-cols-3 divide-x divide-zinc-100 border-b border-zinc-100",
        children=[
            div(
                className="px-5 py-4 sm:px-6",
                children=[
                    p(label, className="text-xs text-zinc-500"),
                    p(value, className="mt-1 text-lg font-semibold tracking-tight tabular-nums text-zinc-950 sm:text-xl"),
                ],
                key=label,
            )
            for label, value in [("Paid", money(paid)), ("Orders", str(len(orders))), ("Pending", str(pending))]
        ],
    )


@component
def OrderRow(order: dict):
    return li(
        className="flex items-center gap-3 px-5 py-3 sm:px-6",
        children=[
            Avatar(order["customer"], size="sm", className="bg-none bg-zinc-100 text-zinc-700 shadow-none"),
            div(
                className="min-w-0 flex-1",
                children=[
                    p(order["customer"], className="truncate text-sm font-medium text-zinc-900"),
                    p(f"#{order['id']} · {order['placed']}", className="text-xs text-zinc-500"),
                ],
            ),
            # The amount above its status on a phone; side by side, status first, on a wider screen.
            div(
                className="flex flex-col items-end gap-1 sm:flex-row-reverse sm:items-center sm:gap-4",
                children=[
                    span(money(order["total"]), className="text-sm font-medium tabular-nums text-zinc-900 sm:w-20 sm:text-right"),
                    Badge(order["status"], tone=TONES.get(order["status"], "slate"), dot=True),
                ],
            ),
        ],
    )


@component
def LoadingRow():
    return li(
        className="flex items-center gap-3 px-5 py-3.5 sm:px-6",
        children=[
            Skeleton("2rem", "2rem", round=True),
            div(className="flex flex-1 flex-col gap-2", children=[Skeleton("40%"), Skeleton("25%", "0.75rem")]),
            Skeleton("3.5rem"),
        ],
    )


@component
def Orders():
    # A busy server or a dropped connection is tried twice more before it is an error.
    orders, loading, error, reload = fetch("/api/orders", retries=2)

    # Which of the four views to show. The view itself picks by it, below.
    if orders is None:
        phase = "failed" if error and not loading else "loading"
    else:
        phase = "list" if orders else "empty"

    if loading and orders is None:
        status = "Loading orders…"
    elif loading:
        status = "Refreshing…"
    elif error and orders is not None:
        status = f"Couldn't refresh ({error}). Showing the list from before."
    elif orders is not None:
        status = f"{len(orders)} orders"
    else:
        status = ""

    return div(
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="flex items-start justify-between gap-4 border-b border-zinc-100 px-5 py-5 sm:px-6",
                children=[
                    div(
                        className="min-w-0",
                        children=[
                            h1("Recent orders", className="text-base font-semibold tracking-tight text-zinc-950"),
                            p(
                                status,
                                aria_live="polite",
                                className="mt-0.5 text-sm " + ("text-amber-700" if error else "text-zinc-500"),
                            ),
                        ],
                    ),
                    Button("Refresh", on_click=reload, variant="secondary", size="sm", loading=loading),
                ],
            ),
            Summary(orders) if phase == "list" else None,
            ul(
                aria_hidden="true",
                className="divide-y divide-zinc-100",
                children=[LoadingRow(key=str(n)) for n in range(5)],
            )
            if phase == "loading"
            else div(
                role="alert",
                className="flex flex-col items-center gap-2 px-6 py-14 text-center",
                children=[
                    span(Icon("error", size="lg"), className="mb-1 grid size-10 place-items-center rounded-full bg-red-50 text-red-600"),
                    p("Couldn't load the orders", className="text-sm font-semibold text-zinc-900"),
                    p(error, className="text-sm text-zinc-500"),
                    Button("Try again", on_click=reload, variant="secondary", size="sm", className="mt-3"),
                ],
            )
            if phase == "failed"
            else p("No orders yet.", className="px-6 py-14 text-center text-sm text-zinc-500")
            if phase == "empty"
            else ul(
                className="divide-y divide-zinc-100",
                children=[OrderRow(order, key=order["id"]) for order in orders],
            ),
        ],
    )
