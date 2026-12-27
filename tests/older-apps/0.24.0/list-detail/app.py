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
        span(mark, className="font-serif font-medium tracking-tight text-zinc-400 dark:text-zinc-500"),
        aria_hidden="true",
        className="grid aspect-[4/3] place-items-center rounded-xl bg-zinc-100 dark:bg-zinc-800 ring-1 ring-zinc-950/5 dark:ring-white/10 ring-inset "
        + ("text-6xl" if large else "text-3xl"),
    )


@component
def Problem(title: str, error: str, on_retry):
    return div(
        span(Icon("error", size="lg"), className="mb-1 grid size-10 place-items-center rounded-full bg-red-50 dark:bg-red-500/10 text-red-600 dark:text-red-400"),
        p(title, className="text-sm font-semibold text-zinc-900 dark:text-zinc-100"),
        p(error, className="text-sm text-zinc-500 dark:text-zinc-400"),
        Button("Try again", on_click=on_retry, variant="secondary", size="sm", className="mt-3"),
        role="alert",
        className="flex flex-col items-center gap-2 py-16 text-center",
    )


@component
def ProductCard(product: dict):
    return li(
        a(
            Tile(product["mark"]),
            div(
                div(
                    p(product["name"], className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100 group-hover:underline"),
                    p(product["kind"], className="mt-0.5 truncate text-xs text-zinc-500 dark:text-zinc-400"),
                    className="min-w-0",
                ),
                span(money(product["price"]), className="text-sm font-medium text-zinc-900 dark:text-zinc-100 tabular-nums"),
                className="mt-3 flex items-start justify-between gap-3",
            ),
            href=f"/products/{product['id']}",
            # One short name for the whole card: a screen reader hears it once, not in pieces.
            aria_label=f"{product['name']}, {money(product['price'])}",
            className="group block rounded-2xl focus-visible:outline-3 focus-visible:outline-offset-4 focus-visible:outline-zinc-950/30 dark:focus-visible:outline-white/30",
        ),
    )


@component
def Products():
    page_title(f"All products · {SHOP}")
    products, loading, error, reload = fetch("/api/products")
    return div(
        h1("All products", className="text-2xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
        p(
            f"{len(products)} things for your desk" if products else "Things for your desk",
            className="mt-1 text-sm text-zinc-500 dark:text-zinc-400",
        ),
        ul(
            [
                li(Skeleton("100%", "auto", className="aspect-[4/3] rounded-xl"), Skeleton("60%", className="mt-3"), key=str(n))
                for n in range(6)
            ],
            aria_hidden="true",
            className="mt-8 grid grid-cols-2 gap-x-5 gap-y-8 sm:grid-cols-3",
        )
        if products is None and not error
        else Problem("Couldn't load the products", error, on_retry=reload)
        if products is None
        else ul(
            [ProductCard(product, key=product["id"]) for product in products],
            className="mt-8 grid grid-cols-2 gap-x-5 gap-y-8 sm:grid-cols-3",
        ),
    )


@component
def Product(id: str):
    # The id comes from the address. Moving to another product keeps this page and fetches that one.
    product, loading, error, reload = fetch(f"/api/products/{id}")
    page_title(f"{product['name']} · {SHOP}" if product else SHOP)
    missing = error is not None and error.startswith("404")

    return div(
        a(
            Icon("chevron-left", size="sm"),
            "All products",
            href="/",
            className="inline-flex items-center gap-1 text-sm text-zinc-500 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100",
        ),
        div(
            h1("We couldn't find that product", className="text-lg font-semibold text-zinc-900 dark:text-zinc-100"),
            p(f"Nothing in the shop has the number {id}. It may have been taken off sale.", className="max-w-sm text-sm text-zinc-500 dark:text-zinc-400"),
            a("See all products", href="/", className="mt-3 text-sm font-medium text-zinc-900 dark:text-zinc-100 underline underline-offset-4"),
            className="flex flex-col items-center gap-2 py-16 text-center",
        )
        if missing
        else Problem("Couldn't load this product", error, on_retry=reload)
        if error and product is None
        else div(
            Skeleton("100%", "auto", className="aspect-[4/3] rounded-xl"),
            div(Skeleton("70%", "1.75rem"), Skeleton("30%"), Skeleton("100%", className="mt-4"), Skeleton("90%"), className="flex flex-col gap-3"),
            aria_hidden="true",
            className="mt-6 grid gap-8 sm:grid-cols-2",
        )
        if product is None
        else div(
            Tile(product["mark"], large=True),
            div(
                p(product["kind"], className="text-sm text-zinc-500 dark:text-zinc-400"),
                h1(product["name"], className="mt-1 text-2xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                div(
                    span(money(product["price"]), className="text-lg font-medium text-zinc-900 dark:text-zinc-100 tabular-nums"),
                    Badge("In stock", tone="green", dot=True) if product["stock"] > 0 else Badge("Sold out", tone="slate"),
                    className="mt-3 flex items-center gap-3",
                ),
                p(product["description"], className="mt-5 text-sm/6 text-pretty text-zinc-600 dark:text-zinc-400"),
                dl(
                    [
                        div(
                            dt(detail[0], className="text-zinc-500 dark:text-zinc-400"),
                            dd(detail[1], className="text-right text-zinc-900 dark:text-zinc-100"),
                            key=detail[0],
                            className="flex justify-between gap-4 py-2.5",
                        )
                        for detail in product["details"]
                    ],
                    className="mt-6 divide-y divide-zinc-100 dark:divide-zinc-800 border-y border-zinc-100 dark:border-zinc-800 text-sm",
                ),
                a(
                    f"Next: {product['next']['name']}",
                    Icon("chevron-right", size="sm"),
                    href=f"/products/{product['next']['id']}",
                    className="mt-6 inline-flex items-center gap-1 text-sm font-medium text-zinc-900 dark:text-zinc-100 hover:underline",
                ),
            ),
            # Dimmed while the next product loads, so the page doesn't flash back to placeholders.
            aria_busy="true" if loading else "false",
            className="mt-6 grid gap-8 transition-opacity sm:grid-cols-2 " + ("opacity-50" if loading else ""),
        ),
    )


@component
def NotFound():
    page_title(f"Page not found · {SHOP}")
    return div(
        h1("There's no page here", className="text-lg font-semibold text-zinc-900 dark:text-zinc-100"),
        a("Go to the shop", href="/", className="mt-2 text-sm font-medium text-zinc-900 dark:text-zinc-100 underline underline-offset-4"),
        className="flex flex-col items-center gap-2 py-16 text-center",
    )


@component
def Shop():
    return div(
        header(
            div(
                a(SHOP, href="/", className="text-sm font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                span("Free delivery over $50", className="text-xs text-zinc-500 dark:text-zinc-400"),
                className="mx-auto flex h-14 max-w-4xl items-center justify-between px-5 sm:px-8",
            ),
            className="border-b border-zinc-100 dark:border-zinc-800",
        ),
        main(
            Router({"/": Products, "/products/<id>": Product}, not_found=NotFound),
            className="mx-auto max-w-4xl px-5 py-8 sm:px-8 sm:py-10",
        ),
        className="min-h-full w-full bg-white dark:bg-zinc-900",
    )
