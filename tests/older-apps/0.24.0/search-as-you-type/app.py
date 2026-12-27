"""Search as you type.

A team directory that narrows while you type. The match is highlighted in
each name and role, a count says how many people are left, and when no one
matches the list says so with a way back. Escape or the clear button empties
the search.
"""

from spidder import component, state, focus, unique_id, button, div, h1, input, kbd, label, li, mark, p, span, ul
from spidder.ui import Avatar, Icon

PEOPLE = [
    {"name": "Ada Lovelace", "role": "Engineering lead", "team": "Platform"},
    {"name": "Alan Turing", "role": "Research engineer", "team": "Research"},
    {"name": "Barbara Liskov", "role": "Staff engineer", "team": "Platform"},
    {"name": "Frances Allen", "role": "Compiler engineer", "team": "Platform"},
    {"name": "Grace Hopper", "role": "Engineering manager", "team": "Tools"},
    {"name": "Hedy Lamarr", "role": "Product designer", "team": "Design"},
    {"name": "John Backus", "role": "Compiler engineer", "team": "Tools"},
    {"name": "Karen Spärck Jones", "role": "Search engineer", "team": "Research"},
    {"name": "Katherine Johnson", "role": "Data analyst", "team": "Growth"},
    {"name": "Radia Perlman", "role": "Network engineer", "team": "Infrastructure"},
]


def at(text: str, query: str) -> int:
    """Where the query starts in the text, ignoring case, or -1."""
    return text.lower().find(query.lower())


@component
def Highlight(text: str, query: str):
    """The text, with the first match of the query marked."""
    start = at(text, query) if query else -1
    end = start + len(query)
    return span(
        span(text[:start] if start >= 0 else text),
        mark(text[start:end], className="rounded-[3px] bg-amber-100 dark:bg-amber-500/15 px-px text-zinc-950 dark:text-zinc-50 ring-1 ring-amber-300/60 dark:ring-amber-400/40") if start >= 0 else None,
        span(text[end:]) if start >= 0 else None,
    )


@component
def Person(person: dict, query: str):
    return li(
        Avatar(person["name"], size="sm", className="bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"),
        div(
            p(Highlight(person["name"], query), className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100"),
            p(Highlight(person["role"], query), className="truncate text-xs text-zinc-500 dark:text-zinc-400"),
            className="min-w-0 flex-1",
        ),
        span(person["team"], className="shrink-0 rounded-md border border-zinc-200 dark:border-zinc-800 px-2 py-0.5 text-xs text-zinc-600 dark:text-zinc-400"),
        className="flex items-center gap-3 rounded-lg px-3 py-2.5 hover:bg-zinc-50 dark:hover:bg-zinc-800/50",
    )


@component
def PeopleSearch():
    query, set_query = state("")
    box = unique_id("search")
    wanted = query.strip()
    found = [person for person in PEOPLE if at(person["name"], wanted) >= 0 or at(person["role"], wanted) >= 0]

    def clear():
        set_query("")
        focus(box)

    return div(
        h1("Team directory", className="text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
        p(f"Search {len(PEOPLE)} people by name or role.", className="mt-1 mb-5 text-sm text-zinc-500 dark:text-zinc-400"),
        div(
            div(
                label("Search people", for_=box, className="sr-only"),
                span(Icon("search", size="lg"), className="pointer-events-none absolute left-4 text-zinc-400 dark:text-zinc-500"),
                input(
                    id=box,
                    type="search",
                    value=query,
                    on_input=set_query,
                    on_keydown=lambda key: clear() if key == "Escape" else None,
                    placeholder="Search by name or role…",
                    autocomplete="off",
                    spellcheck="false",
                    className="h-14 w-full bg-transparent pr-24 pl-12 text-base text-zinc-950 dark:text-zinc-50 outline-none "
                    "placeholder:text-zinc-400 dark:placeholder:text-zinc-500 focus-visible:bg-zinc-50/60 dark:focus-visible:bg-zinc-800/30 [&::-webkit-search-cancel-button]:appearance-none",
                ),
                button(
                    span("Clear"),
                    kbd("Esc", className="rounded border border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-800/50 px-1 font-sans text-[10px] text-zinc-500 dark:text-zinc-400"),
                    type="button",
                    aria_label="Clear search",
                    on_click=clear,
                    className="absolute right-3 flex items-center gap-1.5 rounded-md px-1.5 py-1 text-xs text-zinc-500 dark:text-zinc-400 "
                    "transition hover:bg-zinc-100 dark:hover:bg-zinc-800 hover:text-zinc-900 dark:hover:text-zinc-100 focus-visible:outline-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100",
                )
                if query
                else None,
                className="relative flex items-center border-b border-zinc-100 dark:border-zinc-800",
            ),
            div(
                ul([Person(person, wanted, key=person["name"]) for person in found])
                if found
                else div(
                    span(Icon("search"), className="mb-2 grid size-10 place-items-center rounded-full bg-zinc-100 dark:bg-zinc-800 text-zinc-500 dark:text-zinc-400"),
                    p(f"No one matches “{wanted}”.", className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                    p("Check the spelling, or search for part of a name.", className="text-sm text-zinc-500 dark:text-zinc-400"),
                    button(
                        "Clear search",
                        type="button",
                        on_click=clear,
                        className="mt-2 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-3 py-1.5 text-sm font-medium text-zinc-900 dark:text-zinc-100 "
                        "shadow-xs hover:bg-zinc-50 dark:hover:bg-zinc-800/50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100",
                    ),
                    className="flex h-full flex-col items-center justify-center gap-2 px-6 text-center",
                ),
                className="h-[26rem] overflow-y-auto p-2",
            ),
            div(
                # Read out when it changes, so a screen reader hears how many are left without leaving the box.
                p(f"{len(found)} of {len(PEOPLE)} people" if wanted else f"{len(PEOPLE)} people", aria_live="polite"),
                p(kbd("Esc", className="rounded border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-1 font-sans text-[10px]"), span(" clears the search")),
                className="flex items-center justify-between border-t border-zinc-100 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-800/35 px-4 py-2.5 text-xs text-zinc-500 dark:text-zinc-400",
            ),
            className="overflow-hidden rounded-2xl bg-white dark:bg-zinc-900 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
            "ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
        ),
        className="w-full max-w-lg",
    )
