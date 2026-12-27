"""Types from your FastAPI backend.

A stock room. Its addresses and its types come from api.py, which
`spidder api` wrote from the server's own code. When the server renames a
field, make api.py again, and each place here that still uses the old name
is marked before anyone opens the page.
"""

from typing import Callable

from spidder import component, fetch, post, state, button, div, h1, li, p, span, ul
from spidder.ui import Badge, Button, Icon, Skeleton, Switch, TextField

from api import Movement, Product, list_products_url, move_stock_url


@component
def Step(icon: str, label: str, on_click: Callable[[], None], disabled: bool):
    return button(
        Icon(icon, size="sm"),
        on_click=on_click,
        disabled=disabled,
        aria_label=label,
        className="grid size-8 place-items-center rounded-lg text-zinc-600 ring-1 ring-zinc-950/10 transition-colors hover:bg-zinc-50 "
        "focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-accent/50 disabled:opacity-40 disabled:hover:bg-transparent "
        "dark:text-zinc-300 dark:ring-white/15 dark:hover:bg-zinc-800",
    )


@component
def ProductRow(product: Product, on_moved: Callable[[], None]):
    send, sending, error = post(move_stock_url(product["id"]), then=lambda saved: on_moved())

    def move(by: int):
        movement: Movement = {"by": by}
        send(movement)

    return li(
        div(
            div(
                div(
                    p(product["name"], className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                    Badge("Sold out", tone="red") if product["in_stock"] == 0
                    else Badge("Low", tone="amber") if product["in_stock"] <= product["reorder_at"]
                    else None,
                    className="flex flex-wrap items-center gap-x-2 gap-y-1",
                ),
                p(
                    f"Shelf {product['shelf']} · {product['supplier'] or 'No supplier yet'}",
                    className="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400",
                ),
                className="min-w-0 flex-1",
            ),
            div(
                Step("minus", f"Take one {product['name']}", on_click=lambda: move(-1), disabled=sending or product["in_stock"] == 0),
                span(
                    str(product["in_stock"]),
                    aria_label=f"{product['in_stock']} in stock",
                    role="status",
                    className="w-9 text-center text-sm font-medium tabular-nums text-zinc-900 dark:text-zinc-100",
                ),
                Step("plus", f"Add one {product['name']}", on_click=lambda: move(1), disabled=sending),
                className="flex items-center gap-1",
            ),
            className="flex items-center gap-4",
        ),
        p(f"Not saved. {error}", role="alert", className="mt-2 text-xs font-medium text-red-600 dark:text-red-400") if error else None,
        className="px-5 py-3 sm:px-6",
    )


@component
def StockRoom():
    search, set_search = state("")
    low, set_low = state(False)

    data, loading, error, reload = fetch(list_products_url(search=search or None, low=low or None))
    # The type says what the server sends, so a field that isn't there is marked.
    products: list[Product] | None = data

    return div(
        div(
            h1("Stock room", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
            p("What is on each shelf, and what to order.", className="mt-0.5 text-sm text-zinc-500 dark:text-zinc-400"),
            div(
                div(TextField(search, on_input=set_search, label="Search", placeholder="Notebook", icon="search"), className="min-w-48 flex-1"),
                div(Switch(low, set_low, label="Low stock only"), className="flex h-10 items-center"),
                className="mt-5 flex flex-wrap items-end gap-x-6 gap-y-3",
            ),
            className="px-5 pt-5 pb-5 sm:px-6",
        ),
        div(
            p("Couldn't load the stock", className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
            p(error, className="text-sm text-zinc-500 dark:text-zinc-400"),
            Button("Try again", on_click=reload, variant="secondary", size="sm", className="mt-2"),
            role="alert",
            className="flex flex-col items-center gap-1 px-6 py-12 text-center",
        )
        if error and products is None
        else ul(
            [li(Skeleton("40%"), Skeleton("25%", className="mt-2"), key=str(n), className="px-5 py-4 sm:px-6") for n in range(6)],
            aria_hidden="true",
            className="divide-y divide-zinc-100 dark:divide-zinc-800",
        )
        if products is None
        else p("Nothing here matches.", className="px-6 py-12 text-center text-sm text-zinc-500 dark:text-zinc-400")
        if len(products) == 0
        else ul(
            [ProductRow(product, on_moved=reload, key=product["id"]) for product in products],
            className="divide-y divide-zinc-100 dark:divide-zinc-800",
        ),
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white shadow-sm ring-1 ring-zinc-950/5 "
        "[&>*+*]:border-t [&>*+*]:border-zinc-100 dark:bg-zinc-900 dark:ring-white/10 dark:[&>*+*]:border-zinc-800",
    )
