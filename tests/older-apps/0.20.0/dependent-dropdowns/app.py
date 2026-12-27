"""Dependent dropdowns.

Where to ship an order: pick a country, and the city list changes to that
country's cities. Picking another country empties the city, so an old city
can't stay chosen in the wrong place. Once both are picked, a card says when
the parcel arrives and what it costs.
"""

from spidder import component, state, focus, unique_id, div, form, h1, label, option, p, select, span
from spidder.ui import Button, Icon

# Each country's cities, with the delivery time and price from the warehouse in Rotterdam.
CITIES = {
    "Belgium": [
        {"name": "Antwerp", "days": "1 working day", "price": 4.90},
        {"name": "Brussels", "days": "1 working day", "price": 4.90},
        {"name": "Ghent", "days": "1 to 2 working days", "price": 4.90},
    ],
    "France": [
        {"name": "Lille", "days": "1 to 2 working days", "price": 6.90},
        {"name": "Lyon", "days": "2 to 3 working days", "price": 6.90},
        {"name": "Marseille", "days": "2 to 3 working days", "price": 7.90},
        {"name": "Paris", "days": "1 to 2 working days", "price": 6.90},
    ],
    "Germany": [
        {"name": "Berlin", "days": "2 working days", "price": 5.90},
        {"name": "Cologne", "days": "1 working day", "price": 5.90},
        {"name": "Hamburg", "days": "1 to 2 working days", "price": 5.90},
        {"name": "Munich", "days": "2 to 3 working days", "price": 6.90},
    ],
    "Japan": [
        {"name": "Kyoto", "days": "5 to 7 working days", "price": 24.00},
        {"name": "Osaka", "days": "5 to 7 working days", "price": 24.00},
        {"name": "Tokyo", "days": "4 to 6 working days", "price": 22.00},
    ],
    "United States": [
        {"name": "Austin", "days": "5 to 8 working days", "price": 19.00},
        {"name": "Chicago", "days": "4 to 7 working days", "price": 19.00},
        {"name": "New York", "days": "3 to 5 working days", "price": 17.00},
        {"name": "San Francisco", "days": "5 to 8 working days", "price": 19.00},
    ],
}

SUBTOTAL = 48.50  # what is in the basket


@component
def Dropdown(label_text: str, value: str, choices: list, placeholder: str, on_change, field: str, disabled: bool = False, error: str = ""):
    """A labelled select with a first, empty choice that asks for a pick: a value of "" means nothing is picked."""
    return div(
        className="flex flex-col gap-1.5",
        children=[
            label(label_text, for_=field, className="text-sm font-medium " + ("text-zinc-400" if disabled else "text-zinc-800")),
            div(
                className="relative flex items-center",
                children=[
                    select(
                        id=field,
                        value=value,
                        disabled=disabled,
                        on_change=on_change,
                        aria_invalid="true" if error else None,
                        aria_describedby=f"{field}-error" if error else None,
                        className="h-10 w-full cursor-pointer appearance-none rounded-lg bg-white pr-9 pl-3 text-sm shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                        "ring-1 ring-inset transition focus:outline-4 focus:outline-offset-0 disabled:cursor-not-allowed disabled:bg-zinc-50 "
                        "disabled:text-zinc-400 disabled:shadow-none "
                        + ("text-zinc-950 " if value else "text-zinc-500 ")
                        + ("ring-red-300 focus:ring-red-500 focus:outline-red-500/15" if error else "ring-zinc-950/12 hover:ring-zinc-950/20 focus:ring-zinc-900 focus:outline-zinc-900/10"),
                        # The empty choice can't be picked back once there are others; with none, it is the only
                        # choice there is, and the box shows it.
                        children=[option(placeholder, value="", disabled=len(choices) > 0)]
                        + [option(choice, value=choice, key=choice) for choice in choices],
                    ),
                    span(className="pointer-events-none absolute right-2.5 text-zinc-400", children=[Icon("chevrons-up-down")]),
                ],
            ),
            p(
                id=f"{field}-error",
                className="flex items-center gap-1.5 text-xs font-medium text-red-600",
                children=[Icon("error", size="sm"), span(error)],
            )
            if error
            else None,
        ],
    )


@component
def Estimate(country: str, place: dict):
    return div(
        className="flex items-start gap-3 rounded-xl border border-zinc-200 bg-zinc-50/60 p-4",
        children=[
            span(className="grid size-9 shrink-0 place-items-center rounded-lg bg-white text-zinc-700 ring-1 ring-zinc-950/10", children=[Icon("clock")]),
            div(
                className="min-w-0 flex-1",
                children=[
                    p(f"{place['name']}, {country}", className="text-sm font-medium text-zinc-950"),
                    p(f"Arrives in {place['days']}", className="mt-0.5 text-sm text-zinc-500"),
                ],
            ),
            p(f"€{place['price']:.2f}", className="text-sm font-semibold tabular-nums text-zinc-950"),
        ],
    )


@component
def Line(term: str, amount: str, strong: bool = False):
    return div(
        className="flex items-center justify-between",
        children=[
            span(term, className="font-medium text-zinc-950" if strong else "text-zinc-500"),
            span(amount, className="tabular-nums " + ("font-semibold text-zinc-950" if strong else "text-zinc-700")),
        ],
    )


@component
def ShipTo():
    country, set_country = state("")
    city, set_city = state("")
    tried, set_tried = state(False)
    confirmed, set_confirmed = state(False)
    ids = unique_id("ship")

    cities = [place["name"] for place in CITIES.get(country, [])]
    found = [place for place in CITIES.get(country, []) if place["name"] == city]
    place = found[0] if found else None

    def pick_country(picked):
        set_country(picked)
        # The old city belongs to the old country: empty it, so the list asks again.
        set_city("")
        set_confirmed(False)

    def pick_city(picked):
        set_city(picked)
        set_confirmed(False)

    def submit():
        set_tried(True)
        if not country:
            focus(f"{ids}-country")
        elif not place:
            focus(f"{ids}-city")
        else:
            set_confirmed(True)

    return form(
        on_submit=submit,
        className="flex w-full max-w-md flex-col gap-5 rounded-2xl bg-white p-6 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
        "ring-1 ring-zinc-950/[0.07] sm:p-8",
        children=[
            div(
                children=[
                    p("Checkout · Shipping", className="text-sm text-zinc-500"),
                    h1("Where should we send it?", className="mt-0.5 text-lg font-semibold tracking-tight text-zinc-950"),
                ]
            ),
            div(
                className="grid gap-4 sm:grid-cols-2",
                children=[
                    Dropdown(
                        "Country", country, list(CITIES), "Choose a country", on_change=pick_country, field=f"{ids}-country",
                        error="Choose a country." if tried and not country else "",
                    ),
                    Dropdown(
                        "City", city, cities, "Choose a city", on_change=pick_city,
                        field=f"{ids}-city", disabled=not country,
                        error="Choose a city." if tried and country and not place else "",
                    ),
                ],
            ),
            # Read out as it changes, so a screen reader hears the estimate after each pick.
            div(
                aria_live="polite",
                children=[
                    Estimate(country, place)
                    if place
                    else p(
                        f"{len(cities)} cities in {country}. Pick one to see when it arrives." if country
                        else "Delivery times and prices show here once you pick a city.",
                        className="rounded-xl border border-dashed border-zinc-200 p-4 text-center text-sm text-zinc-500",
                    ),
                ],
            ),
            div(
                className="flex flex-col gap-2 border-t border-zinc-100 pt-5 text-sm",
                children=[
                    Line("Subtotal", f"€{SUBTOTAL:.2f}"),
                    Line("Shipping", f"€{place['price']:.2f}" if place else "Pick a city"),
                    Line("Total", f"€{SUBTOTAL + place['price']:.2f}" if place else f"€{SUBTOTAL:.2f}", strong=True),
                ],
            ),
            p(
                className="flex items-center gap-2 rounded-lg bg-zinc-900 px-3 py-2 text-sm text-white",
                role="status",
                children=[Icon("check", size="sm"), span(f"Shipping to {city}, {country}.")],
            )
            if confirmed
            else Button("Continue to payment", type="submit", className="w-full"),
        ],
    )
