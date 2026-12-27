"""Shared cart across pages.

A small shop with three pages: the catalogue, a page for each product, and
the cart. Add something on any of them and the count in the header updates
at once, and a toast says what went in; go from page to page and the cart
is still there, because it belongs to the app, not to the page that shows
it.
"""

from spidder import Router, a, button, component, div, h1, h2, header, li, location, main, nav, p, span, state, ul
from spidder.ui import Badge, Button, Icon, Toast

# The cart, for the whole app: a list of {"id", "qty"}. Made at the top of the file, it is shared by every
# component that reads it, and it lives as long as the app, whichever page is showing.
cart, set_cart = state([])
# What the catalogue last added, for the toast that says so: `n` counts the adds, so each one starts a new toast.
added_note, set_added_note = state({"n": 0, "name": ""})

PRODUCTS = [
    {"id": "dot-grid", "name": "Dot grid notebook", "price": 18.0, "colour": "bg-stone-300", "note": "A5, 160 pages, lay-flat binding",
     "about": "Cream paper with a faint 5 mm dot grid, thick enough for a fountain pen. The binding opens flat on the desk."},
    {"id": "brass-pen", "name": "Brass pen", "price": 42.0, "colour": "bg-amber-200", "note": "Solid brass, refillable",
     "about": "Machined from one bar of brass. It darkens as you use it, and takes any standard refill."},
    {"id": "linen-journal", "name": "Linen journal", "price": 28.0, "colour": "bg-emerald-900/80", "note": "Cloth cover, ribbon marker",
     "about": "A green linen cover over 200 lined pages, with two ribbons to keep your place."},
    {"id": "desk-pad", "name": "Desk pad", "price": 24.0, "colour": "bg-zinc-800", "note": "50 tear-off sheets",
     "about": "A week on every sheet, to plan in pencil and tear off on Friday."},
    {"id": "ink", "name": "Fountain pen ink", "price": 16.0, "colour": "bg-sky-900/80", "note": "Blue-black, 50 ml",
     "about": "A quick-drying blue-black that stays put on cheap paper and washes out of shirts."},
    {"id": "pencils", "name": "Pencil set", "price": 12.0, "colour": "bg-orange-200", "note": "Six pencils, 2H to 4B",
     "about": "Cedar pencils in six grades, from a light 2H for plans to a soft 4B for sketches."},
]


def find(id: str):
    found = [product for product in PRODUCTS if product["id"] == id]
    return found[0] if found else None


def money(amount: float) -> str:
    return f"${amount:,.2f}"


def added(lines: list, id: str, qty: int) -> list:
    """The cart with `qty` more of `id`: a new list, so everything that shows the cart hears about it."""
    if [line for line in lines if line["id"] == id]:
        return [{"id": line["id"], "qty": line["qty"] + qty} if line["id"] == id else line for line in lines]
    return lines + [{"id": id, "qty": qty}]


def count(lines: list) -> int:
    return sum(line["qty"] for line in lines)


def subtotal(lines: list) -> float:
    return sum(find(line["id"])["price"] * line["qty"] for line in lines)


@component
def Swatch(product: dict, big: bool = False):
    return div(
        aria_hidden="true",
        className="relative overflow-hidden rounded-xl bg-zinc-100 " + ("aspect-[3/2] sm:aspect-[4/3]" if big else "aspect-[4/3]"),
        children=[
            div(className="absolute inset-x-[22%] top-[16%] bottom-[16%] rounded-md shadow-md " + product["colour"]),
            div(className="absolute top-[16%] bottom-[16%] left-[28%] w-px bg-black/10"),
        ],
    )


@component
def Card(product: dict):
    def add():
        set_cart(added(cart, product["id"], 1))
        set_added_note({"n": added_note["n"] + 1, "name": product["name"]})

    return li(
        className="flex flex-col",
        children=[
            # The link is named by the product alone: the picture is hidden from screen readers.
            a(href=f"/products/{product['id']}", className="group block", children=[
                Swatch(product),
                p(product["name"], className="mt-3 text-sm font-medium text-zinc-900 group-hover:underline"),
            ]),
            p(product["note"], className="text-xs text-zinc-500"),
            div(
                className="mt-2 flex items-center justify-between",
                children=[
                    span(money(product["price"]), className="text-sm tabular-nums text-zinc-900"),
                    Button("Add", on_click=add, variant="secondary", size="sm", icon="plus"),
                ],
            ),
        ],
    )


@component
def Shop():
    return div(
        children=[
            h1("Stationery", className="text-2xl font-semibold tracking-tight text-zinc-950"),
            p("Paper, pens and ink for the desk.", className="mt-1 text-sm text-zinc-500"),
            ul(
                className="mt-6 grid grid-cols-2 gap-x-4 gap-y-8 sm:grid-cols-3",
                children=[Card(product, key=product["id"]) for product in PRODUCTS],
            ),
        ]
    )


@component
def ProductDetail(product: dict):
    # Going from one product to the next keeps this page, and its state with it. So the quantity and the
    # "Added" note say which product they are for, and another product starts at 1 with no note.
    choice, set_choice = state({"id": "", "qty": 1, "added": False})
    mine = choice["id"] == product["id"]
    qty = choice["qty"] if mine else 1
    just_added = mine and choice["added"]
    in_cart = sum(line["qty"] for line in cart if line["id"] == product["id"])

    def set_qty(n):
        set_choice({"id": product["id"], "qty": n, "added": False})

    def add():
        set_cart(added(cart, product["id"], qty))
        set_choice({"id": product["id"], "qty": 1, "added": True})

    return div(
        children=[
            a(href="/", className="mb-5 inline-flex items-center gap-1 text-sm text-zinc-500 hover:text-zinc-950",
              children=[Icon("chevron-left", size="sm"), span("All stationery")]),
            div(
                className="grid gap-6 sm:grid-cols-2 sm:gap-8",
                children=[
                    Swatch(product, big=True),
                    div(
                        className="flex flex-col",
                        children=[
                            h1(product["name"], className="text-2xl font-semibold tracking-tight text-zinc-950"),
                            p(money(product["price"]), className="mt-1 text-lg tabular-nums text-zinc-900"),
                            p(product["about"], className="mt-4 text-sm leading-relaxed text-zinc-600"),
                            div(
                                className="mt-6 flex items-center gap-3",
                                children=[
                                    div(
                                        role="group",
                                        aria_label="Quantity",
                                        className="flex items-center rounded-lg ring-1 ring-zinc-200",
                                        children=[
                                            button(type="button", aria_label="One fewer", disabled=qty <= 1,
                                                   on_click=lambda: set_qty(qty - 1),
                                                   className="grid size-9 place-items-center text-zinc-600 hover:text-zinc-950 disabled:opacity-40",
                                                   children=[Icon("minus", size="sm")]),
                                            span(str(qty), aria_live="polite", className="w-8 text-center text-sm tabular-nums text-zinc-900"),
                                            button(type="button", aria_label="One more", on_click=lambda: set_qty(qty + 1),
                                                   className="grid size-9 place-items-center text-zinc-600 hover:text-zinc-950",
                                                   children=[Icon("plus", size="sm")]),
                                        ],
                                    ),
                                    Button("Add to cart", on_click=add, className="flex-1"),
                                ],
                            ),
                            p(
                                role="status",
                                className="mt-3 flex min-h-5 items-center gap-1.5 text-sm text-zinc-600",
                                # Always on the page, so screen readers hear what appears in it.
                                children=[
                                    Icon("check", size="sm", className="text-zinc-900") if just_added else None,
                                    span(f"Added. {in_cart} in your cart. ") if just_added else None,
                                    a("View cart", href="/cart", className="font-medium text-zinc-950 underline") if just_added else None,
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ]
    )


@component
def Product(id: str):
    product = find(id)
    return ProductDetail(product) if product else NotFound()


@component
def Line(line: dict):
    product = find(line["id"])
    return li(
        className="flex items-center gap-4 py-4",
        children=[
            div(Swatch(product), className="w-20 shrink-0"),
            div(
                className="min-w-0 flex-1",
                children=[
                    a(product["name"], href=f"/products/{product['id']}", className="text-sm font-medium text-zinc-900 hover:underline"),
                    p(money(product["price"]), className="text-xs text-zinc-500"),
                    div(
                        className="mt-2 flex items-center gap-1",
                        children=[
                            button(type="button", aria_label=f"One fewer {product['name']}",
                                   on_click=lambda: set_cart(added(cart, line["id"], -1) if line["qty"] > 1
                                                             else [other for other in cart if other["id"] != line["id"]]),
                                   className="grid size-7 place-items-center rounded-md text-zinc-600 ring-1 ring-zinc-200 hover:text-zinc-950",
                                   children=[Icon("minus", size="sm")]),
                            span(str(line["qty"]), className="w-7 text-center text-sm tabular-nums"),
                            button(type="button", aria_label=f"One more {product['name']}",
                                   on_click=lambda: set_cart(added(cart, line["id"], 1)),
                                   className="grid size-7 place-items-center rounded-md text-zinc-600 ring-1 ring-zinc-200 hover:text-zinc-950",
                                   children=[Icon("plus", size="sm")]),
                        ],
                    ),
                ],
            ),
            div(
                className="flex flex-col items-end gap-2",
                children=[
                    span(money(product["price"] * line["qty"]), className="text-sm tabular-nums text-zinc-900"),
                    button("Remove", type="button", aria_label=f"Remove {product['name']}",
                           on_click=lambda: set_cart([other for other in cart if other["id"] != line["id"]]),
                           className="text-xs text-zinc-500 underline hover:text-zinc-950"),
                ],
            ),
        ],
    )


@component
def Cart():
    return div(
        className="mx-auto max-w-2xl",
        children=[
            h1("Your cart", className="text-2xl font-semibold tracking-tight text-zinc-950"),
            div(
                className="mt-6 rounded-xl border border-zinc-200 bg-white px-5 shadow-xs",
                children=[
                    ul(className="divide-y divide-zinc-100", children=[Line(line, key=line["id"]) for line in cart]),
                    div(
                        className="flex items-center justify-between border-t border-zinc-200 py-4",
                        children=[
                            span("Subtotal", className="text-sm text-zinc-600"),
                            span(money(subtotal(cart)), className="text-base font-semibold tabular-nums text-zinc-950"),
                        ],
                    ),
                ],
            )
            if cart
            else div(
                className="mt-6 flex flex-col items-center rounded-xl border border-dashed border-zinc-300 px-6 py-14 text-center",
                children=[
                    p("Your cart is empty", className="text-sm font-medium text-zinc-900"),
                    p("Add something from any page and it waits here.", className="mt-1 text-sm text-zinc-500"),
                    a("Browse stationery", href="/", className="mt-5 rounded-lg bg-zinc-900 px-3.5 py-2 text-sm font-medium text-white hover:bg-zinc-800"),
                ],
            ),
        ],
    )


@component
def NotFound():
    path, _ = location()
    return div(
        className="py-16 text-center",
        children=[
            h2("Page not found", className="text-xl font-semibold tracking-tight text-zinc-950"),
            p(f"Nothing lives at {path}.", className="mt-1 text-sm text-zinc-500"),
            a("Back to the shop", href="/", className="mt-4 inline-block text-sm font-medium text-zinc-950 underline"),
        ],
    )


@component
def CartLink():
    # Any component can read the cart: this one, in the header, sits outside the Router and every page.
    items = count(cart)
    return a(
        href="/cart",
        aria_label=f"Cart, {items} {'item' if items == 1 else 'items'}",
        className="relative flex items-center gap-2 rounded-lg px-2.5 py-1.5 text-sm font-medium text-zinc-700 ring-1 ring-zinc-200 hover:bg-zinc-50",
        children=[
            span("Cart"),
            span(str(items), aria_hidden="true",
                 className="grid h-5 min-w-5 place-items-center rounded-full px-1 text-xs tabular-nums "
                 + ("bg-zinc-900 text-white" if items else "bg-zinc-100 text-zinc-500")),
        ],
    )


@component
def App():
    return div(
        className="flex min-h-dvh w-full flex-col bg-white",
        children=[
            header(
                className="border-b border-zinc-200",
                children=[
                    div(
                        className="mx-auto flex h-14 max-w-4xl items-center justify-between px-4 sm:px-6",
                        children=[
                            a(href="/", className="text-sm font-semibold tracking-tight text-zinc-950", children=[span("Fieldnote")]),
                            nav(aria_label="Main", className="flex items-center gap-3", children=[
                                a("Shop", href="/", className="text-sm text-zinc-600 hover:text-zinc-950"),
                                CartLink(),
                            ]),
                        ],
                    )
                ],
            ),
            main(
                className="mx-auto w-full max-w-4xl flex-1 px-4 py-8 sm:px-6",
                children=[Router({"/": Shop, "/products/<id>": Product, "/cart": Cart}, not_found=NotFound)],
            ),
            # Outside the Router too, so it stays while you go to the cart. It is keyed by the count of adds, so
            # each add starts a toast, and its time, afresh: a list of one, since only a list's rows take a key.
            div(
                children=[
                    Toast(
                        f"{note['name']}. {count(cart)} in your cart.",
                        title="Added to cart",
                        tone="success",
                        seconds=4,
                        on_close=lambda: set_added_note({"n": added_note["n"], "name": ""}),
                        key=note["n"],
                    )
                    for note in ([added_note] if added_note["name"] else [])
                ]
            ),
        ],
    )
