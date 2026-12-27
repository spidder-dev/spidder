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
        [
            div(
                p(label, className="text-xs text-zinc-500 dark:text-zinc-400"),
                p(value, className="mt-1 text-lg font-semibold tracking-tight tabular-nums text-zinc-950 dark:text-zinc-50 sm:text-xl"),
                className="px-5 py-4 sm:px-6",
                key=label,
            )
            for label, value in [("Paid", money(paid)), ("Orders", str(len(orders))), ("Pending", str(pending))]
        ],
        className="grid grid-cols-3 divide-x divide-zinc-100 dark:divide-zinc-800 border-b border-zinc-100 dark:border-zinc-800",
    )


@component
def OrderRow(order: dict):
    return li(
        Avatar(order["customer"], size="sm", className="bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"),
        div(
            p(order["customer"], className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100"),
            p(f"#{order['id']} · {order['placed']}", className="text-xs text-zinc-500 dark:text-zinc-400"),
            className="min-w-0 flex-1",
        ),
        # The amount above its status on a phone; side by side, status first, on a wider screen.
        div(
            span(money(order["total"]), className="text-sm font-medium tabular-nums text-zinc-900 dark:text-zinc-100 sm:w-20 sm:text-right"),
            Badge(order["status"], tone=TONES.get(order["status"], "slate"), dot=True),
            className="flex flex-col items-end gap-1 sm:flex-row-reverse sm:items-center sm:gap-4",
        ),
        className="flex items-center gap-3 px-5 py-3 sm:px-6",
    )


@component
def LoadingRow():
    return li(
        Skeleton("2rem", "2rem", round=True),
        div(Skeleton("40%"), Skeleton("25%", "0.75rem"), className="flex flex-1 flex-col gap-2"),
        Skeleton("3.5rem"),
        className="flex items-center gap-3 px-5 py-3.5 sm:px-6",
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
        div(
            div(
                h1("Recent orders", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                p(
                    status,
                    aria_live="polite",
                    className="mt-0.5 text-sm " + ("text-amber-700 dark:text-amber-300" if error else "text-zinc-500 dark:text-zinc-400"),
                ),
                className="min-w-0",
            ),
            Button("Refresh", on_click=reload, variant="secondary", size="sm", loading=loading),
            className="flex items-start justify-between gap-4 border-b border-zinc-100 dark:border-zinc-800 px-5 py-5 sm:px-6",
        ),
        Summary(orders) if phase == "list" else None,
        ul(
            [LoadingRow(key=str(n)) for n in range(5)],
            aria_hidden="true",
            className="divide-y divide-zinc-100 dark:divide-zinc-800",
        )
        if phase == "loading"
        else div(
            span(Icon("error", size="lg"), className="mb-1 grid size-10 place-items-center rounded-full bg-red-50 dark:bg-red-500/10 text-red-600 dark:text-red-400"),
            p("Couldn't load the orders", className="text-sm font-semibold text-zinc-900 dark:text-zinc-100"),
            p(error, className="text-sm text-zinc-500 dark:text-zinc-400"),
            Button("Try again", on_click=reload, variant="secondary", size="sm", className="mt-3"),
            role="alert",
            className="flex flex-col items-center gap-2 px-6 py-14 text-center",
        )
        if phase == "failed"
        else p("No orders yet.", className="px-6 py-14 text-center text-sm text-zinc-500 dark:text-zinc-400")
        if phase == "empty"
        else ul(
            [OrderRow(order, key=order["id"]) for order in orders],
            className="divide-y divide-zinc-100 dark:divide-zinc-800",
        ),
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white dark:bg-zinc-900 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )
