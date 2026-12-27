"""When something breaks.

An order desk where a page that fails shows a friendly error page in its
place, inside the app, instead of a blank screen. The header and the other
pages keep working, the error says what happened under "Technical details",
and an address that matches nothing gets a "not found" page instead.
"""

from urllib.parse import quote

from spidder import Router, a, component, details, div, form, h1, header, li, location, main, navigate, p, pre, span, state, summary, ul
from spidder.ui import Badge, Button, Icon, TextField

ORDERS = [
    {"number": 1048, "customer": "Grace Hopper", "placed": "Today, 9:12", "status": "Processing",
     "items": [{"name": "Standing desk", "qty": 1, "price": 489.0}, {"name": "Cable tray", "qty": 2, "price": 24.0}]},
    {"number": 1047, "customer": "Alan Turing", "placed": "Today, 8:40", "status": "Processing",
     # A record that came in damaged: its lamp has no price. Showing this order fails, as it would in Python.
     "items": [{"name": "Desk lamp", "qty": 1}, {"name": "Bulb, warm white", "qty": 2, "price": 9.0}]},
    {"number": 1046, "customer": "Katherine Johnson", "placed": "Yesterday", "status": "Shipped",
     "items": [{"name": "Monitor arm", "qty": 2, "price": 129.0}]},
    {"number": 1045, "customer": "Margaret Hamilton", "placed": "Yesterday", "status": "Delivered",
     "items": [{"name": "Office chair", "qty": 1, "price": 349.0}, {"name": "Seat cushion", "qty": 1, "price": 39.0}]},
    {"number": 1044, "customer": "Ada Lovelace", "placed": "Mon", "status": "Delivered",
     "items": [{"name": "Desk mat", "qty": 1, "price": 29.0}]},
]
TONES = {"Processing": "amber", "Shipped": "blue", "Delivered": "green"}


def money(amount: float) -> str:
    return f"${amount:,.2f}"


def total(order: dict) -> float:
    return sum(item["price"] * item["qty"] for item in order["items"])


def find(number: int):
    found = [order for order in ORDERS if order["number"] == number]
    return found[0] if found else None


@component
def Orders():
    text, set_text = state("")

    def jump():
        if text.strip():
            navigate(f"/orders/{text.strip().lstrip('#')}")

    return div(
        children=[
            div(
                className="mb-6 flex flex-wrap items-end justify-between gap-4",
                children=[
                    div(children=[
                        h1("Orders", className="text-2xl font-semibold tracking-tight text-zinc-950"),
                        p(f"{len(ORDERS)} orders this week.", className="mt-1 text-sm text-zinc-500"),
                    ]),
                    form(
                        on_submit=jump,
                        className="flex items-end gap-2",
                        children=[
                            TextField(text, on_input=set_text, label="Go to order", placeholder="1046", icon="search"),
                            Button("Open", type="submit", variant="secondary"),
                        ],
                    ),
                ],
            ),
            ul(
                className="divide-y divide-zinc-100 rounded-xl border border-zinc-200 bg-white shadow-xs",
                children=[
                    li(
                        a(
                            href=f"/orders/{order['number']}",
                            aria_label=f"Order #{order['number']}, {order['customer']}, {order['status']}",
                            className="flex items-center gap-4 px-4 py-3 hover:bg-zinc-50",
                            children=[
                                span(f"#{order['number']}", className="w-14 text-sm font-medium tabular-nums text-zinc-950"),
                                div(className="min-w-0 flex-1", children=[
                                    p(order["customer"], className="truncate text-sm text-zinc-900"),
                                    p(order["placed"], className="text-xs text-zinc-500"),
                                ]),
                                Badge(order["status"], tone=TONES[order["status"]]),
                            ],
                        ),
                        key=order["number"],
                    )
                    for order in ORDERS
                ],
            ),
        ]
    )


@component
def OrderDetail(order: dict):
    # total() reads every item's price: for the damaged order it raises KeyError, and the router shows
    # the error page in place of this one.
    amount = total(order)
    return div(
        className="max-w-2xl",
        children=[
            a(href="/", className="mb-4 inline-flex items-center gap-1 text-sm text-zinc-500 hover:text-zinc-950",
              children=[Icon("chevron-left", size="sm"), span("All orders")]),
            div(
                className="flex flex-wrap items-center gap-3",
                children=[
                    h1(f"Order #{order['number']}", className="text-2xl font-semibold tracking-tight text-zinc-950"),
                    Badge(order["status"], tone=TONES[order["status"]], dot=True),
                ],
            ),
            p(f"{order['customer']} · placed {order['placed']}", className="mt-1 text-sm text-zinc-500"),
            div(
                className="mt-6 rounded-xl border border-zinc-200 bg-white px-5 shadow-xs",
                children=[
                    ul(
                        className="divide-y divide-zinc-100",
                        children=[
                            li(
                                className="flex items-center justify-between gap-4 py-3 text-sm",
                                children=[
                                    span(f"{item['qty']} × {item['name']}", className="text-zinc-700"),
                                    span(money(item["price"] * item["qty"]), className="tabular-nums text-zinc-900"),
                                ],
                                key=item["name"],
                            )
                            for item in order["items"]
                        ],
                    ),
                    div(
                        className="flex items-center justify-between border-t border-zinc-200 py-3",
                        children=[span("Total", className="text-sm text-zinc-600"), span(money(amount), className="font-semibold tabular-nums text-zinc-950")],
                    ),
                ],
            ),
        ],
    )


@component
def Order(number: str):
    # int() raises ValueError for /orders/abc, as it does in Python: that is a broken page, not a missing one.
    order = find(int(number))
    return OrderDetail(order) if order else NotFound()


@component
def NotFound():
    path, _ = location()
    return div(
        className="flex flex-col items-center py-14 text-center",
        children=[
            span(className="grid size-11 place-items-center rounded-full bg-zinc-100 text-zinc-500", children=[Icon("search")]),
            h1("Nothing here", className="mt-4 text-xl font-semibold tracking-tight text-zinc-950"),
            p(f"There's no order or page at {path}. Check the number, or find it in the list.", className="mt-1 max-w-sm text-sm text-zinc-500"),
            a("Back to orders", href="/", className="mt-5 rounded-lg bg-zinc-900 px-3.5 py-2 text-sm font-medium text-white hover:bg-zinc-800"),
        ],
    )


@component
def Broken(message: str):
    """The router's error page: shown in place of a page that raised, with the error as `message`."""
    path, _ = location()
    return div(
        role="alert",
        className="mx-auto flex max-w-lg flex-col items-center py-14 text-center",
        children=[
            span(className="grid size-11 place-items-center rounded-full bg-red-50 text-red-600", children=[Icon("warning")]),
            h1("This page didn't load", className="mt-4 text-xl font-semibold tracking-tight text-zinc-950"),
            p("Something went wrong while showing it. The rest of the app still works, and nothing you saved is lost.",
              className="mt-1 text-sm text-zinc-500"),
            div(
                className="mt-5 flex flex-wrap justify-center gap-2",
                children=[
                    a("Back to orders", href="/", className="rounded-lg bg-zinc-900 px-3.5 py-2 text-sm font-medium text-white hover:bg-zinc-800"),
                    a("Report it", href=f"mailto:support@dispatch.dev?subject={quote('Error on ' + path)}&body={quote(message)}",
                      className="rounded-lg px-3.5 py-2 text-sm font-medium text-zinc-700 ring-1 ring-zinc-200 hover:bg-zinc-50"),
                ],
            ),
            details(
                className="mt-6 w-full rounded-lg border border-zinc-200 bg-white text-left",
                children=[
                    summary("Technical details", className="cursor-pointer px-4 py-2.5 text-sm font-medium text-zinc-700"),
                    pre(f"{path}\n{message}", className="overflow-x-auto border-t border-zinc-100 px-4 py-3 font-mono text-xs leading-relaxed text-zinc-600"),
                ],
            ),
        ],
    )


@component
def App():
    return div(
        className="flex min-h-dvh w-full flex-col bg-zinc-50",
        children=[
            header(
                className="border-b border-zinc-200 bg-white",
                children=[
                    div(
                        className="mx-auto flex h-14 max-w-4xl items-center gap-2 px-4 sm:px-6",
                        children=[
                            span("D", aria_hidden="true", className="grid size-7 place-items-center rounded-lg bg-zinc-900 text-xs font-semibold text-white"),
                            a("Dispatch", href="/", className="text-sm font-semibold text-zinc-950"),
                            span("Order desk", className="ml-1 text-sm text-zinc-500"),
                        ],
                    )
                ],
            ),
            main(
                className="mx-auto w-full max-w-4xl flex-1 px-4 py-8 sm:px-6",
                # error= is the page for a page that raised; not_found= for an address the table doesn't have.
                children=[Router({"/": Orders, "/orders/<number>": Order}, not_found=NotFound, error=Broken)],
            ),
        ],
    )
