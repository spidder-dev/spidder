"""List and detail page.

A small shop: the list at /, and a page for each product at /products/42 that
loads that one product from the server. The detail page has a link back to
the list and on to the next product; moving between products keeps the page
and fetches the new one, and an id the server doesn't know gets a page that
says so.
"""

from spidder import component, fetch, page_title, Router, a, div, h1, h2, header, li, main, p, span, ul, dl, dt, dd
from spidder.ui import Badge, Button, Icon, Skeleton

SHOP = "Inkwell Supply"


def money(cents: int) -> str:
    return f"${cents / 100:,.2f}"


@component
def Tile(mark: str, large: bool = False):
    """The product's picture: a plain tile with its mark, as a shop without photos yet would show it."""
    return div(
        aria_hidden="true",
        className="grid aspect-[4/3] place-items-center rounded-xl bg-zinc-100 ring-1 ring-zinc-950/5 ring-inset "
        + ("text-6xl" if large else "text-3xl"),
        children=[span(mark, className="font-serif font-medium tracking-tight text-zinc-400")],
    )


@component
def Problem(title: str, error: str, on_retry):
    return div(
        role="alert",
        className="flex flex-col items-center gap-2 py-16 text-center",
        children=[
            span(Icon("error", size="lg"), className="mb-1 grid size-10 place-items-center rounded-full bg-red-50 text-red-600"),
            p(title, className="text-sm font-semibold text-zinc-900"),
            p(error, className="text-sm text-zinc-500"),
            Button("Try again", on_click=on_retry, variant="secondary", size="sm", className="mt-3"),
        ],
    )


@component
def ProductCard(product: dict):
    return li(
        children=[
            a(
                href=f"/products/{product['id']}",
                # One short name for the whole card: a screen reader hears it once, not in pieces.
                aria_label=f"{product['name']}, {money(product['price'])}",
                className="group block rounded-2xl focus-visible:outline-3 focus-visible:outline-offset-4 focus-visible:outline-zinc-950/30",
                children=[
                    Tile(product["mark"]),
                    div(
                        className="mt-3 flex items-start justify-between gap-3",
                        children=[
                            div(
                                className="min-w-0",
                                children=[
                                    p(product["name"], className="truncate text-sm font-medium text-zinc-900 group-hover:underline"),
                                    p(product["kind"], className="mt-0.5 truncate text-xs text-zinc-500"),
                                ],
                            ),
                            span(money(product["price"]), className="text-sm font-medium text-zinc-900 tabular-nums"),
                        ],
                    ),
                ],
            )
        ],
    )


@component
def Products():
    page_title(f"All products · {SHOP}")
    products, loading, error, reload = fetch("/api/products")
    return div(
        children=[
            h1("All products", className="text-2xl font-semibold tracking-tight text-zinc-950"),
            p(
                f"{len(products)} things for your desk" if products else "Things for your desk",
                className="mt-1 text-sm text-zinc-500",
            ),
            ul(
                aria_hidden="true",
                className="mt-8 grid grid-cols-2 gap-x-5 gap-y-8 sm:grid-cols-3",
                children=[
                    li(key=str(n), children=[Skeleton("100%", "auto", className="aspect-[4/3] rounded-xl"), Skeleton("60%", className="mt-3")])
                    for n in range(6)
                ],
            )
            if products is None and not error
            else Problem("Couldn't load the products", error, on_retry=reload)
            if products is None
            else ul(
                className="mt-8 grid grid-cols-2 gap-x-5 gap-y-8 sm:grid-cols-3",
                children=[ProductCard(product, key=product["id"]) for product in products],
            ),
        ],
    )


@component
def Product(id: str):
    # The id comes from the address. Moving to another product keeps this page and fetches that one.
    product, loading, error, reload = fetch(f"/api/products/{id}")
    page_title(f"{product['name']} · {SHOP}" if product else SHOP)
    missing = error is not None and error.startswith("404")

    return div(
        children=[
            a(
                href="/",
                className="inline-flex items-center gap-1 text-sm text-zinc-500 hover:text-zinc-900",
                children=[Icon("chevron-left", size="sm"), "All products"],
            ),
            div(
                className="flex flex-col items-center gap-2 py-16 text-center",
                children=[
                    h1("We couldn't find that product", className="text-lg font-semibold text-zinc-900"),
                    p(f"Nothing in the shop has the number {id}. It may have been taken off sale.", className="max-w-sm text-sm text-zinc-500"),
                    a("See all products", href="/", className="mt-3 text-sm font-medium text-zinc-900 underline underline-offset-4"),
                ],
            )
            if missing
            else Problem("Couldn't load this product", error, on_retry=reload)
            if error and product is None
            else div(
                aria_hidden="true",
                className="mt-6 grid gap-8 sm:grid-cols-2",
                children=[
                    Skeleton("100%", "auto", className="aspect-[4/3] rounded-xl"),
                    div(className="flex flex-col gap-3", children=[Skeleton("70%", "1.75rem"), Skeleton("30%"), Skeleton("100%", className="mt-4"), Skeleton("90%")]),
                ],
            )
            if product is None
            else div(
                # Dimmed while the next product loads, so the page doesn't flash back to placeholders.
                aria_busy="true" if loading else "false",
                className="mt-6 grid gap-8 transition-opacity sm:grid-cols-2 " + ("opacity-50" if loading else ""),
                children=[
                    Tile(product["mark"], large=True),
                    div(
                        children=[
                            p(product["kind"], className="text-sm text-zinc-500"),
                            h1(product["name"], className="mt-1 text-2xl font-semibold tracking-tight text-zinc-950"),
                            div(
                                className="mt-3 flex items-center gap-3",
                                children=[
                                    span(money(product["price"]), className="text-lg font-medium text-zinc-900 tabular-nums"),
                                    Badge("In stock", tone="green", dot=True) if product["stock"] > 0 else Badge("Sold out", tone="slate"),
                                ],
                            ),
                            p(product["description"], className="mt-5 text-sm/6 text-pretty text-zinc-600"),
                            dl(
                                className="mt-6 divide-y divide-zinc-100 border-y border-zinc-100 text-sm",
                                children=[
                                    div(
                                        key=detail[0],
                                        className="flex justify-between gap-4 py-2.5",
                                        children=[dt(detail[0], className="text-zinc-500"), dd(detail[1], className="text-right text-zinc-900")],
                                    )
                                    for detail in product["details"]
                                ],
                            ),
                            a(
                                href=f"/products/{product['next']['id']}",
                                className="mt-6 inline-flex items-center gap-1 text-sm font-medium text-zinc-900 hover:underline",
                                children=[f"Next: {product['next']['name']}", Icon("chevron-right", size="sm")],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )


@component
def NotFound():
    page_title(f"Page not found · {SHOP}")
    return div(
        className="flex flex-col items-center gap-2 py-16 text-center",
        children=[
            h1("There's no page here", className="text-lg font-semibold text-zinc-900"),
            a("Go to the shop", href="/", className="mt-2 text-sm font-medium text-zinc-900 underline underline-offset-4"),
        ],
    )


@component
def Shop():
    return div(
        className="min-h-full w-full bg-white",
        children=[
            header(
                className="border-b border-zinc-100",
                children=[
                    div(
                        className="mx-auto flex h-14 max-w-4xl items-center justify-between px-5 sm:px-8",
                        children=[
                            a(SHOP, href="/", className="text-sm font-semibold tracking-tight text-zinc-950"),
                            span("Free delivery over $50", className="text-xs text-zinc-500"),
                        ],
                    )
                ],
            ),
            main(
                className="mx-auto max-w-4xl px-5 py-8 sm:px-8 sm:py-10",
                children=[Router({"/": Products, "/products/<id>": Product}, not_found=NotFound)],
            ),
        ],
    )
