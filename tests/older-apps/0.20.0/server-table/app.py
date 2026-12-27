"""Sorting and paging on the server.

Invoices, eight to a page, sorted and filtered by the server: a click on a
column's header asks for ?sort=, the pages below ask for ?page=. Only the
rows on show ever reach the browser, so the table is as quick with forty
invoices as with forty thousand.
"""

from typing import Callable

from spidder import component, fetch, state, button, div, h1, p, span, table, tbody, td, th, thead, tr
from spidder.ui import Badge, Button, Icon, Pagination, Skeleton, Tabs

FILTERS = ["All", "Paid", "Open", "Overdue", "Draft"]
TONES = {"Paid": "green", "Open": "blue", "Overdue": "red", "Draft": "slate"}
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
PAGE_SIZE = 8


def money(cents: int) -> str:
    return f"${cents / 100:,.2f}"


def short_date(iso: str) -> str:
    """2026-12-04 as Dec 4, 2026."""
    year, month, day = iso.split("-")
    return f"{MONTHS[int(month) - 1]} {int(day)}, {year}"


def next_sort(current: str, key: str) -> str:
    """A first click sorts by the column, A to Z or smallest first; the next click turns it round."""
    return "-" + key if current == key else key


def direction(current: str, key: str) -> str:
    """The column's aria-sort: how it is sorted now, if it is the one sorting the table."""
    if current == key:
        return "ascending"
    if current == "-" + key:
        return "descending"
    return "none"


@component
def SortHeader(label: str, column: str, sort: str, on_sort: Callable[[str], None], align: str = "left", extra: str = ""):
    sorted_as = direction(sort, column)
    return th(
        scope="col",
        aria_sort=sorted_as,
        className="px-3 py-2.5 font-medium first:pl-5 last:pr-5 sm:first:pl-6 sm:last:pr-6 " + ("text-right " if align == "right" else "text-left ") + extra,
        children=[
            button(
                type="button",
                on_click=lambda: on_sort(column),
                className="-mx-1.5 inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 hover:bg-zinc-100 hover:text-zinc-900 "
                "focus-visible:outline-3 focus-visible:outline-zinc-950/20 " + ("text-zinc-900" if sorted_as != "none" else ""),
                children=[
                    label,
                    Icon(
                        "chevron-up" if sorted_as == "ascending" else "chevron-down" if sorted_as == "descending" else "chevrons-up-down",
                        size="sm",
                        className="" if sorted_as != "none" else "text-zinc-400",
                    ),
                ],
            )
        ],
    )


@component
def InvoiceRow(invoice: dict):
    return tr(
        className="border-t border-zinc-100",
        children=[
            td(
                className="py-3 pr-3 pl-5 sm:pl-6",
                children=[
                    p(invoice["customer"], className="truncate text-sm font-medium text-zinc-900"),
                    div(
                        className="mt-0.5 flex items-center gap-2",
                        children=[
                            span(invoice["number"], className="text-xs text-zinc-500 tabular-nums"),
                            # On a phone the status sits here, and the customer's name gets the Status column's room.
                            span(Badge(invoice["status"], tone=TONES.get(invoice["status"], "slate"), dot=True), className="sm:hidden"),
                        ],
                    ),
                ],
            ),
            td(Badge(invoice["status"], tone=TONES.get(invoice["status"], "slate"), dot=True), className="hidden px-3 py-3 sm:table-cell"),
            td(short_date(invoice["issued"]), className="hidden px-3 py-3 text-sm whitespace-nowrap text-zinc-600 tabular-nums sm:table-cell"),
            td(money(invoice["amount"]), className="py-3 pr-5 pl-3 text-right text-sm font-medium whitespace-nowrap text-zinc-900 tabular-nums sm:pr-6"),
        ],
    )


@component
def LoadingRow():
    return tr(
        className="border-t border-zinc-100",
        children=[
            td(className="py-3.5 pr-3 pl-5 sm:pl-6", children=[Skeleton("8rem"), Skeleton("4rem", "0.75rem", className="mt-2")]),
            td(Skeleton("4rem", "1.25rem", className="rounded-full"), className="hidden px-3 sm:table-cell"),
            td(Skeleton("5rem"), className="hidden px-3 sm:table-cell"),
            td(Skeleton("4.5rem", className="ml-auto"), className="pr-5 pl-3 sm:pr-6"),
        ],
    )


@component
def Invoices():
    status, set_status = state("All")
    sort, set_sort = state("-issued")
    page, set_page = state(1)
    # Every choice is part of the address, so a change fetches that page, and an old answer never lands late.
    answer, loading, error, reload = fetch(f"/api/invoices?status={status.lower()}&sort={sort}&page={page}", retries=1)

    def sort_by(key: str):
        set_sort(next_sort(sort, key))
        set_page(1)

    def show(chosen: str):
        set_status(chosen)
        set_page(1)  # A new filter, like a new sort, starts again at its first page.

    if answer is None:
        summary = "Loading invoices…"
    elif answer["total"] == 0:
        summary = "No invoices"
    else:
        first = (answer["page"] - 1) * PAGE_SIZE + 1
        last = min(answer["page"] * PAGE_SIZE, answer["total"])
        summary = f"{first}–{last} of {answer['total']} invoices"

    return div(
        className="w-full max-w-3xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="flex flex-col gap-4 px-5 pt-5 pb-4 sm:flex-row sm:items-end sm:justify-between sm:px-6",
                children=[
                    div(
                        children=[
                            h1("Invoices", className="text-base font-semibold tracking-tight text-zinc-950"),
                            p(
                                "Loading…" if loading and answer is not None else summary,
                                aria_live="polite",
                                className="mt-0.5 text-sm text-zinc-500 tabular-nums",
                            ),
                        ],
                    ),
                    div(className="-mx-1 overflow-x-auto px-1", children=[Tabs(FILTERS, status, on_select=show)]),
                ],
            ),
            div(
                role="alert",
                className="mx-5 mb-4 flex items-center justify-between gap-3 rounded-lg bg-amber-50 px-3 py-2 text-sm text-amber-800 ring-1 ring-amber-200 sm:mx-6",
                children=[
                    span(f"Couldn't load page {page} ({error})."),
                    Button("Try again", on_click=reload, variant="ghost", size="sm"),
                ],
            )
            if error and answer is not None
            else None,
            div(
                role="alert",
                className="flex flex-col items-center gap-2 border-t border-zinc-100 px-6 py-14 text-center",
                children=[
                    span(Icon("error", size="lg"), className="mb-1 grid size-10 place-items-center rounded-full bg-red-50 text-red-600"),
                    p("Couldn't load the invoices", className="text-sm font-semibold text-zinc-900"),
                    p(error, className="text-sm text-zinc-500"),
                    Button("Try again", on_click=reload, variant="secondary", size="sm", loading=loading, className="mt-3"),
                ],
            )
            if error and answer is None
            else div(
                className="overflow-x-auto",
                children=[
                    table(
                        aria_label="Invoices",
                        aria_busy="true" if loading else "false",
                        className="w-full table-fixed text-left",
                        children=[
                            thead(
                                className="bg-zinc-50/80 text-xs text-zinc-500",
                                children=[
                                    tr(
                                        children=[
                                            SortHeader("Customer", "customer", sort, on_sort=sort_by),
                                            th("Status", scope="col", className="hidden w-28 px-3 py-2.5 text-left font-medium sm:table-cell"),
                                            SortHeader("Issued", "issued", sort, on_sort=sort_by, extra="hidden w-36 sm:table-cell"),
                                            SortHeader("Amount", "amount", sort, on_sort=sort_by, align="right", extra="w-28 sm:w-32"),
                                        ],
                                    ),
                                ],
                            ),
                            tbody(aria_hidden="true", children=[LoadingRow(key=str(n)) for n in range(PAGE_SIZE)])
                            if answer is None
                            # While the next page loads, the one before stays, dimmed: the table doesn't jump.
                            else tbody(
                                className="transition-opacity " + ("opacity-50" if loading else ""),
                                children=[InvoiceRow(invoice, key=invoice["number"]) for invoice in answer["rows"]],
                            ),
                        ],
                    ),
                    p(
                        f"No {status.lower()} invoices." if status != "All" else "No invoices yet.",
                        className="border-t border-zinc-100 px-6 py-12 text-center text-sm text-zinc-500",
                    )
                    if answer is not None and answer["total"] == 0
                    else None,
                ],
            ),
            div(
                className="flex justify-center border-t border-zinc-100 px-5 py-3 sm:justify-end sm:px-6",
                children=[Pagination(page, answer["pages"], on_change=set_page, label="Invoice pages")],
            )
            if answer is not None and answer["pages"] > 1
            else None,
        ],
    )
