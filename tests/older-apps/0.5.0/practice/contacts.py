"""Find someone: search as you type, filter by city, and sort the results.

Concepts: forms, lists, sorting.
"""

from spidder import component, div, h2, input, li, option, p, select, span, state, ul
from spidder.ui import Avatar

CONTACTS = [
    {"id": 1, "name": "Ada Lovelace", "city": "London", "role": "Engineering"},
    {"id": 2, "name": "Grace Hopper", "city": "New York", "role": "Compilers"},
    {"id": 3, "name": "Alan Turing", "city": "London", "role": "Research"},
    {"id": 4, "name": "Katherine Johnson", "city": "Hampton", "role": "Navigation"},
    {"id": 5, "name": "Margaret Hamilton", "city": "Boston", "role": "Flight software"},
    {"id": 6, "name": "Linus Torvalds", "city": "Portland", "role": "Kernels"},
    {"id": 7, "name": "Barbara Liskov", "city": "Boston", "role": "Languages"},
    {"id": 8, "name": "Dennis Ritchie", "city": "New York", "role": "Systems"},
]

CITIES = ["Everywhere", "Boston", "Hampton", "London", "New York", "Portland"]


@component
def ContactFinder():
    query, set_query = state("")
    city, set_city = state("Everywhere")
    sort_by, set_sort_by = state("name")

    found = sorted(
        [
            c
            for c in CONTACTS
            if query.strip().lower() in c["name"].lower() and (city == "Everywhere" or c["city"] == city)
        ],
        key=lambda c: c[sort_by],
    )

    return div(
        className="mx-auto flex w-full max-w-md flex-col gap-4 rounded-2xl bg-white p-6 shadow-sm ring-1 ring-zinc-950/5",
        children=[
            h2("Contacts", className="text-lg font-semibold text-zinc-900"),
            input(
                value=query,
                on_input=set_query,
                placeholder="Search by name",
                className="rounded-lg border border-zinc-300 px-3 py-2 text-sm",
            ),
            div(
                className="flex gap-2",
                children=[
                    select(
                        value=city,
                        on_change=set_city,
                        className="flex-1 rounded-lg border border-zinc-300 px-2 py-2 text-sm",
                        children=[option(c, value=c, key=c) for c in CITIES],
                    ),
                    select(
                        value=sort_by,
                        on_change=set_sort_by,
                        className="rounded-lg border border-zinc-300 px-2 py-2 text-sm",
                        children=[option("Sort by name", value="name"), option("Sort by city", value="city")],
                    ),
                ],
            ),
            span(f"{len(found)} of {len(CONTACTS)}", className="text-xs text-zinc-500"),
            p(f"No one called “{query}” here.", className="py-4 text-center text-sm text-zinc-500")
            if not found
            else ul(
                className="flex flex-col gap-1",
                children=[
                    li(
                        key=c["id"],
                        className="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-zinc-50",
                        children=[
                            Avatar(c["name"], size="sm"),
                            div(
                                className="flex flex-1 flex-col",
                                children=[
                                    span(c["name"], className="text-sm font-medium text-zinc-900"),
                                    span(c["role"], className="text-xs text-zinc-500"),
                                ],
                            ),
                            span(c["city"], className="text-xs text-zinc-500"),
                        ],
                    )
                    for c in found
                ],
            ),
        ],
    )
