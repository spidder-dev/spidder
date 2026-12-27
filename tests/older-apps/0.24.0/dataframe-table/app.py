"""A pandas DataFrame as a table.

1,240 orders stay in a DataFrame on the server. The table asks for eight at a
time, sorted and searched there, and downloads the ones that match as a file
Excel opens. A button on each row opens that order.
"""

from spidder import component, state, div, h1, p, span
from spidder.ui import Button, DataTable, Dialog

STATUSES = {"Paid": "green", "Open": "amber", "Refunded": "slate"}


def money(value: float) -> str:
    return f"${value:,.2f}"


# The server says which columns there are. These are the ones that look different, and a button of ours.
COLUMNS = [
    {"key": "customer", "avatar": True},
    {"key": "status", "badge": STATUSES},
    {"key": "total", "format": money},
    {"key": "view", "label": "", "sortable": False},
]


@component
def Fact(label: str, value: str):
    return div(
        span(label, className="text-sm text-zinc-500 dark:text-zinc-400"),
        span(value, className="text-sm font-medium text-zinc-900 dark:text-zinc-100 tabular-nums"),
        className="flex items-center justify-between border-t border-zinc-100 dark:border-zinc-800 py-2.5",
    )


@component
def Orders():
    chosen, set_chosen = state(None)

    return div(
        div(
            h1("Orders", className="text-base font-semibold text-zinc-900 dark:text-zinc-100"),
            p("Search by customer or status. Click a column to sort.", className="mt-0.5 text-sm text-zinc-500 dark:text-zinc-400"),
        ),
        DataTable(
            "/api/orders",
            columns=COLUMNS,
            label="Orders",
            search=True,
            download=True,
            page_size=8,
            cell=lambda order, key: Button(
                "View", size="sm", variant="secondary", on_click=lambda: set_chosen(order)
            ) if key == "view" else None,
        ),
        Dialog(
            f"Order {chosen['order']}",
            lambda: set_chosen(None),
            Fact("Customer", chosen["customer"]),
            Fact("Status", chosen["status"] or "–"),
            Fact("Total", money(chosen["total"])),
        ) if chosen else None,
        className="flex w-full max-w-3xl flex-col gap-4",
    )
