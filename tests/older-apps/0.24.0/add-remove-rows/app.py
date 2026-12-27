"""Add and remove rows.

An invoice you edit line by line. Add a line and the cursor is in it; remove
one and the rest keep what you typed. Each line's amount, the subtotal, the
tax and the total follow every key you press, and Send checks that every
line says what it is for.
"""

from spidder import component, state, focus, unique_id, button, div, h1, input, p, span
from spidder.ui import Badge, Button, Icon

TAX = 0.08  # sales tax, 8%

FIRST_LINES = [
    {"id": 1, "item": "Website redesign, discovery workshop", "qty": "1", "price": "1200"},
    {"id": 2, "item": "Design system, components", "qty": "24", "price": "95"},
    {"id": 3, "item": "Hosting, first year", "qty": "12", "price": "19.50"},
]

CELL = (
    "h-9 w-full rounded-md bg-white dark:bg-zinc-900 px-2.5 text-sm text-zinc-950 dark:text-zinc-50 ring-1 ring-inset ring-zinc-950/10 dark:ring-white/[0.14] transition "
    "placeholder:text-zinc-400 dark:placeholder:text-zinc-500 hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] focus:outline-4 focus:outline-offset-0 focus:outline-zinc-900/10 dark:focus:outline-white/15 focus:ring-zinc-900 dark:focus:ring-zinc-100"
)


# The columns: on a phone the description has a row of its own above the numbers.
ROW = "grid grid-cols-[4.5rem_6rem_minmax(0,1fr)_2.25rem] items-center gap-2 sm:grid-cols-[minmax(0,1fr)_4.5rem_6.5rem_6.5rem_2.25rem]"


def number(text: str) -> float:
    """What a box holds, as a number: 0 while it is empty or half typed, such as "1." or "abc"."""
    try:
        return max(float(text.replace(",", "")), 0.0)
    except ValueError:
        return 0.0


def money(amount: float) -> str:
    return f"${amount:,.2f}"


def amount(line: dict) -> float:
    return number(line["qty"]) * number(line["price"])


@component
def Line(line: dict, n: int, flagged: bool, only: bool, on_change, on_remove, ids: str):
    """One line of the invoice: what it is, how many, the price of one, and what they come to."""
    return div(
        div(
            input(
                id=f"{ids}-item-{line['id']}",
                value=line["item"],
                on_input=lambda text: on_change(line["id"], "item", text),
                placeholder="What it is for",
                aria_label=f"Line {n}, description",
                aria_invalid="true" if flagged else None,
                className=CELL + (" ring-red-300 dark:ring-red-500/50 focus:ring-red-500" if flagged else ""),
            ),
            className="col-span-4 sm:col-span-1",
        ),
        input(
            value=line["qty"],
            on_input=lambda text: on_change(line["id"], "qty", text),
            inputmode="decimal",
            aria_label=f"Line {n}, quantity",
            className=CELL + " text-right tabular-nums",
        ),
        input(
            value=line["price"],
            on_input=lambda text: on_change(line["id"], "price", text),
            inputmode="decimal",
            aria_label=f"Line {n}, price of one",
            className=CELL + " text-right tabular-nums",
        ),
        p(
            money(amount(line)),
            className="text-right text-sm font-medium tabular-nums text-zinc-950 dark:text-zinc-50",
        ),
        button(
            Icon("trash", size="sm"),
            type="button",
            aria_label=f"Remove line {n}",
            disabled=only,
            on_click=lambda: on_remove(line["id"]),
            className="grid size-9 place-items-center justify-self-end rounded-md text-zinc-400 dark:text-zinc-500 transition hover:bg-zinc-100 dark:hover:bg-zinc-800 "
            "hover:text-zinc-900 dark:hover:text-zinc-100 focus-visible:outline-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100 disabled:pointer-events-none disabled:opacity-30",
        ),
        role="group",
        aria_label=f"Line {n}",
        className=ROW + " border-b border-zinc-100 dark:border-zinc-800 py-3 sm:py-2",
    )


@component
def Total(term: str, value: str, strong: bool = False):
    return div(
        span(term, className="font-medium text-zinc-950 dark:text-zinc-50" if strong else "text-zinc-500 dark:text-zinc-400"),
        span(value, className="tabular-nums " + ("font-semibold text-zinc-950 dark:text-zinc-50" if strong else "text-zinc-700 dark:text-zinc-300")),
        className="flex items-center justify-between gap-8 " + ("border-t border-zinc-200 dark:border-zinc-800 pt-3 text-base" if strong else "text-sm"),
    )


@component
def Invoice():
    lines, set_lines = state(FIRST_LINES)
    next_id, set_next_id = state(len(FIRST_LINES) + 1)  # ids are never reused, so a key always means one line
    tried, set_tried = state(False)
    sent, set_sent = state(False)
    ids = unique_id("invoice")

    subtotal = sum([amount(line) for line in lines])
    tax = round(subtotal * TAX, 2)
    blank = [line["id"] for line in lines if not line["item"].strip()]

    def change(line_id, field, text):
        # A new list with a new dict for the line that changed: state is never changed in place.
        set_lines([{**line, field: text} if line["id"] == line_id else line for line in lines])
        set_sent(False)

    def add():
        new = next_id
        set_lines(lines + [{"id": new, "item": "", "qty": "1", "price": ""}])
        set_next_id(new + 1)
        focus(f"{ids}-item-{new}")  # into the new line's first box, once it is on the page

    def remove(line_id):
        set_lines([line for line in lines if line["id"] != line_id])
        focus(f"{ids}-add")

    def send():
        set_tried(True)
        if blank:
            focus(f"{ids}-item-{blank[0]}")
        else:
            set_sent(True)

    # A div, not a form: Enter in a box shouldn't send the whole invoice.
    return div(
        div(
            div(
                div(
                    h1("Invoice INV-0042", className="text-lg font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                    Badge("Sent" if sent else "Draft", tone="green" if sent else "slate"),
                    className="flex items-center gap-2",
                ),
                p("Northwind Traders · Due 31 January", className="mt-0.5 text-sm text-zinc-500 dark:text-zinc-400"),
            ),
            p(
                span("Amount due", className="block text-xs text-zinc-500 dark:text-zinc-400"),
                span(money(subtotal + tax), className="block text-lg font-semibold tabular-nums text-zinc-950 dark:text-zinc-50"),
                className="sm:text-right",
            ),
            className="flex flex-wrap items-start justify-between gap-4 border-b border-zinc-100 dark:border-zinc-800 px-5 py-5 sm:px-7",
        ),
        div(
            # Column headings for the eye; each box has its own label for a screen reader.
            div(
                span("Description", className="hidden sm:block"),
                span("Qty", className="sm:text-right"),
                span("Price", className="sm:text-right"),
                span("Amount", className="text-right"),
                span(""),
                aria_hidden="true",
                className=ROW + " border-b border-zinc-100 dark:border-zinc-800 pt-4 pb-2 text-xs font-medium text-zinc-500 dark:text-zinc-400",
            ),
            div(
                [
                    Line(line, n + 1, tried and line["id"] in blank, len(lines) == 1, on_change=change, on_remove=remove, ids=ids, key=line["id"])
                    for n, line in enumerate(lines)
                ],
            ),
            div(
                button(
                    Icon("plus", size="sm"),
                    span("Add line"),
                    id=f"{ids}-add",
                    type="button",
                    on_click=add,
                    className="inline-flex items-center gap-1.5 self-start rounded-md px-2 py-1.5 text-sm font-medium text-zinc-700 dark:text-zinc-300 "
                    "transition hover:bg-zinc-100 dark:hover:bg-zinc-800 hover:text-zinc-950 dark:hover:text-zinc-50 focus-visible:outline-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100",
                ),
                div(
                    Total("Subtotal", money(subtotal)),
                    Total(f"Tax ({round(TAX * 100)}%)", money(tax)),
                    Total("Total", money(subtotal + tax), strong=True),
                    className="flex flex-col gap-2 sm:w-64",
                ),
                className="flex flex-col-reverse gap-5 py-5 sm:flex-row sm:items-start sm:justify-between",
            ),
            className="px-5 sm:px-7",
        ),
        div(
            p(
                f"{len(blank)} line needs a description." if len(blank) == 1 else f"{len(blank)} lines need a description.",
                role="alert",
                className="flex items-center gap-1.5 text-sm font-medium text-red-600 dark:text-red-400",
            )
            if tried and blank
            else p(f"{len(lines)} line" if len(lines) == 1 else f"{len(lines)} lines", className="text-sm text-zinc-500 dark:text-zinc-400"),
            Button("Sent to Northwind" if sent else "Send invoice", on_click=send, icon="check" if sent else "mail", variant="secondary" if sent else "primary"),
            className="flex flex-col gap-3 rounded-b-2xl border-t border-zinc-100 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-800/35 px-5 py-4 sm:flex-row sm:items-center sm:justify-between sm:px-7",
        ),
        className="w-full max-w-2xl rounded-2xl bg-white dark:bg-zinc-900 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )
