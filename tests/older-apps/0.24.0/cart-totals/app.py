"""Shopping cart totals.

A cart where quantities go up and down, a discount code takes money off or
makes shipping free, and every amount is worked out in cents and shown as
dollars, so the totals always add up.
"""

from typing import Callable

from spidder import component, state, button, div, form, h1, h2, li, p, span, ul
from spidder.ui import Badge, Button, Icon, TextField

# Prices are whole cents: ints add up exactly, where 0.1 + 0.2 is 0.30000000000000004.
ITEMS = [
    {"id": "mug", "name": "Stoneware mug", "detail": "Speckled white · 350 ml", "price": 1800, "quantity": 2, "swatch": "bg-stone-100"},
    {"id": "notebook", "name": "Linen notebook", "detail": "A5 · Dotted", "price": 2450, "quantity": 1, "swatch": "bg-[#e6dccb]"},
    {"id": "lamp", "name": "Brass desk lamp", "detail": "Warm white", "price": 8900, "quantity": 1, "swatch": "bg-[#e8d39c]"},
]
CODES = {"WELCOME10": {"percent": 10, "label": "10% off"}, "FREESHIP": {"percent": 0, "label": "Free shipping"}}
FREE_SHIPPING_FROM = 20000
SHIPPING = 695
MAX_EACH = 10


def money(cents: int) -> str:
    """$1,234.50: dollars and cents, with a comma for the thousands. A minus goes before the dollar sign."""
    sign = "−" if cents < 0 else ""
    return f"{sign}${abs(cents) / 100:,.2f}"


@component
def ItemRow(item: dict, on_quantity: Callable[[int], None], on_remove: Callable[[], None]):
    step = (
        "grid size-8 cursor-pointer place-items-center text-zinc-600 dark:text-zinc-400 transition hover:bg-zinc-100 dark:hover:bg-zinc-800 disabled:cursor-not-allowed "
        "disabled:text-zinc-300 dark:disabled:text-zinc-600 disabled:hover:bg-transparent focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100"
    )
    return li(
        # The product's colour, standing in for its photo.
        span(className="size-16 shrink-0 rounded-xl ring-1 ring-inset ring-zinc-950/[0.06] dark:ring-white/10 " + item["swatch"], aria_hidden="true"),
        div(
            div(
                div(
                    p(item["name"], className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                    p(item["detail"], className="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400"),
                    className="min-w-0",
                ),
                p(money(item["price"] * item["quantity"]), className="text-sm font-medium tabular-nums text-zinc-900 dark:text-zinc-100"),
                className="flex items-start justify-between gap-3",
            ),
            div(
                div(
                    button(
                        Icon("minus", size="sm"),
                        type="button",
                        aria_label="One fewer",
                        disabled=item["quantity"] <= 1,
                        on_click=lambda: on_quantity(item["quantity"] - 1),
                        className=step,
                    ),
                    span(str(item["quantity"]), className="w-8 text-center text-sm tabular-nums text-zinc-900 dark:text-zinc-100"),
                    button(
                        Icon("plus", size="sm"),
                        type="button",
                        aria_label="One more",
                        disabled=item["quantity"] >= MAX_EACH,
                        on_click=lambda: on_quantity(item["quantity"] + 1),
                        className=step,
                    ),
                    role="group",
                    aria_label=f"Quantity of {item['name']}",
                    className="flex items-center overflow-hidden rounded-lg ring-1 ring-zinc-950/10 dark:ring-white/[0.14]",
                ),
                span(f"{money(item['price'])} each", className="hidden text-xs text-zinc-500 dark:text-zinc-400 sm:inline") if item["quantity"] > 1 else None,
                button("Remove", type="button", on_click=on_remove,
                       className="ml-auto cursor-pointer text-xs font-medium text-zinc-500 dark:text-zinc-400 underline-offset-4 hover:text-zinc-900 dark:hover:text-zinc-100 hover:underline"),
                className="flex items-center gap-3",
            ),
            className="flex min-w-0 flex-1 flex-col gap-3",
        ),
        className="flex gap-4 py-5",
    )


@component
def Placed(count: int, total: int):
    return div(
        span(Icon("check"), className="mb-2 grid size-11 place-items-center rounded-full bg-emerald-50 dark:bg-emerald-500/10 text-emerald-600 dark:text-emerald-400"),
        h1("Order placed", className="text-base font-semibold text-zinc-950 dark:text-zinc-50"),
        p(f"{count} items, {money(total)}. A receipt is on its way.", className="text-sm text-zinc-500 dark:text-zinc-400"),
        role="status",
        className="flex w-full max-w-md flex-col items-center gap-2 rounded-2xl bg-white dark:bg-zinc-900 px-6 py-10 text-center "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )


@component
def Cart():
    items, set_items = state(ITEMS)
    typed, set_typed = state("")
    code, set_code = state("")
    code_error, set_code_error = state("")
    placed, set_placed = state(False)

    # Every amount in cents, worked out again whenever the cart or the code changes.
    count = sum([item["quantity"] for item in items])
    subtotal = sum([item["price"] * item["quantity"] for item in items])
    offer = CODES.get(code)
    # Whole cents, rounded down, so 10% off never takes off more than 10%.
    discount = subtotal * offer["percent"] // 100 if offer else 0
    free = code == "FREESHIP" or subtotal >= FREE_SHIPPING_FROM
    shipping = 0 if free or not items else SHIPPING
    total = subtotal - discount + shipping

    def set_quantity(id: str, quantity: int):
        set_items([{**item, "quantity": quantity} if item["id"] == id else item for item in items])

    def apply():
        wanted = typed.strip().upper()
        if wanted in CODES:
            set_code(wanted)
            set_typed("")
            set_code_error("")
        else:
            set_code_error("That code isn't valid. Check the spelling, or try WELCOME10.")

    return Placed(count, total) if placed else div(
        div(
            div(
                h1("Your cart", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                span(f"{count} {'item' if count == 1 else 'items'}", className="text-sm text-zinc-500 dark:text-zinc-400 tabular-nums"),
                className="flex items-baseline justify-between border-b border-zinc-100 dark:border-zinc-800 py-5",
            ),
            ul(
                [
                    ItemRow(
                        item,
                        on_quantity=lambda quantity: set_quantity(item["id"], quantity),
                        on_remove=lambda: set_items([other for other in items if other["id"] != item["id"]]),
                        key=item["id"],
                    )
                    for item in items
                ],
                className="divide-y divide-zinc-100 dark:divide-zinc-800",
            )
            if items
            else p("Your cart is empty.", className="py-12 text-center text-sm text-zinc-500 dark:text-zinc-400"),
            className="rounded-2xl bg-white dark:bg-zinc-900 px-5 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
            "ring-1 ring-zinc-950/[0.07] dark:ring-white/10 sm:px-6",
        ),
        div(
            h2("Summary", className="text-sm font-semibold text-zinc-950 dark:text-zinc-50"),
            form(
                TextField(typed, on_input=set_typed, label="Discount code", placeholder="WELCOME10", error=code_error,
                          autocomplete="off", className=""),
                Button("Apply", type="submit", variant="secondary", className="mt-[1.625rem]"),
                on_submit=apply,
                className="flex items-start gap-2",
            )
            if not code
            else div(
                Badge(f"{code} · {offer['label']}", tone="green"),
                button("Remove", type="button", on_click=lambda: set_code(""),
                       className="cursor-pointer text-xs font-medium text-zinc-500 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100 hover:underline"),
                className="flex items-center justify-between gap-2",
            ),
            div(
                div(span("Subtotal", className="text-zinc-500 dark:text-zinc-400"), span(money(subtotal), className="tabular-nums text-zinc-900 dark:text-zinc-100"), className="flex justify-between"),
                div(span(f"Discount ({offer['label']})", className="text-zinc-500 dark:text-zinc-400"), span(money(-discount), className="tabular-nums text-emerald-700 dark:text-emerald-300"), className="flex justify-between")
                if discount
                else None,
                div(
                    span("Shipping", className="text-zinc-500 dark:text-zinc-400"),
                    span("Free" if shipping == 0 else money(shipping), className="tabular-nums text-zinc-900 dark:text-zinc-100"),
                    className="flex justify-between",
                ),
                p(f"Add {money(FREE_SHIPPING_FROM - subtotal)} more for free shipping.", className="text-xs text-zinc-500 dark:text-zinc-400")
                if shipping and subtotal < FREE_SHIPPING_FROM
                else None,
                className="flex flex-col gap-2 border-t border-zinc-100 dark:border-zinc-800 pt-4 text-sm",
            ),
            div(
                span("Total", className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                span(money(total), aria_live="polite", className="text-xl font-semibold tracking-tight tabular-nums text-zinc-950 dark:text-zinc-50"),
                className="flex items-baseline justify-between border-t border-zinc-100 dark:border-zinc-800 pt-4",
            ),
            Button("Check out", on_click=lambda: set_placed(True), disabled=not items, end_icon="arrow-right", className="w-full"),
            className="flex flex-col gap-4 rounded-2xl bg-white dark:bg-zinc-900 p-5 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
            "ring-1 ring-zinc-950/[0.07] dark:ring-white/10 sm:p-6",
        ),
        className="grid w-full max-w-4xl items-start gap-6 md:grid-cols-[1fr_20rem]",
    )
