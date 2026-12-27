from spidder import component, state, div, p, ul, li, span, button
from lib.money import money

TAX = 0.2


def initials(name):
    words = name.split()
    return "".join([word[0].upper() for word in words])


def subtotal(items):
    return sum([item["price"] * item["qty"] for item in items])


def change_qty(items, name, by):
    return [{**item, "qty": max(item["qty"] + by, 0)} if item["name"] == name else item for item in items]


@component
def Invoice():
    customer, set_customer = state("ada lovelace")
    items, set_items = state([
        {"name": "Tea", "price": 4.5, "qty": 2},
        {"name": "Scones", "price": 3.25, "qty": 3},
        {"name": "Jam", "price": 12.8, "qty": 1},
    ])

    return div(
        className="flex w-[26rem] max-w-full flex-col gap-4 font-mono text-sm",
        children=[
            p(f"Invoice for {customer.title()} ({initials(customer)})", className="font-sans text-base font-semibold"),
            ul(
                className="divide-y divide-white/10",
                children=[
                    li(
                        className="flex items-center gap-2 py-2",
                        children=[
                            span(f"{i}. {item['name']:<8}", className="flex-1 whitespace-pre"),
                            button("−", on_click=lambda: set_items(change_qty(items, item["name"], -1)), className="size-7 rounded-md border border-white/15 text-white hover:bg-white/10"),
                            span(f"{item['qty']:>2} × {money(item['price'])}", className="whitespace-pre"),
                            button("+", on_click=lambda: set_items(change_qty(items, item["name"], 1)), className="size-7 rounded-md border border-white/15 text-white hover:bg-white/10"),
                        ],
                        key=item["name"],
                    )
                    for i, item in enumerate(items, 1)
                ],
            ),
            p(f"Subtotal  {money(subtotal(items)):>10}", className="whitespace-pre text-zinc-300"),
            p(f"Tax {TAX:.0%}   {money(subtotal(items) * TAX):>10}", className="whitespace-pre text-zinc-300"),
            p(f"Total     {money(subtotal(items) * (1 + TAX)):>10}", className="whitespace-pre font-semibold"),
        ],
    )
