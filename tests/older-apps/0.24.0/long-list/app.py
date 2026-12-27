"""A long list that stays fast.

Five thousand people, searchable by name or role. VirtualList builds only the
rows in view, so the list shows at once and a search answers at once, even on
a phone. Scroll it, or focus it and press End: only the rows on screen are
ever built.
"""

from spidder import component, state, div, h1, p
from spidder.ui import Avatar, TextField, VirtualList

FIRST = """Ada Alan Barbara Claude Dennis Edsger Frances Grace Hedy Ivan John Karen Linus Margaret Niklaus
Ole Radia Shafi Tim Yukihiro Annie Bjarne Carol Donald Evelyn Fran Guido Hal Ida Jean Ken Lynn Mary Noam
Olga Peter Rosalind Sophie Tony Ursula Vint Whitfield Xavier Yasmin Zia Brian Cleve Dana Erik Fei""".split()

LAST = """Lovelace Turing Liskov Shannon Ritchie Dijkstra Allen Hopper Lamarr Sutherland Backus Jones Torvalds
Hamilton Wirth Dahl Perlman Goldwasser Berners-Lee Matsumoto Easley Stroustrup Shaw Knuth Berry Bilas Rossum
Abelson Dyson Bartik Thompson Conway Wing Chomsky Taussky Naur Franklin Wilson Hoare Martin Cerf Diffie Leroy
Yao Zhang Kernighan Moler Scott Gamma Li Abbott Baker Clarke Davies Evans Foster Green Hughes Irwin Jackson
King Lewis Moore Nash Owen Parker Quinn Reed Stone Taylor Usher Vaughan Walker Young Adams Bishop Cooper Dixon
Ellis Fisher Gray Hall Ingram Jensen Knight Lane Mills Nolan Ortiz Price Rhodes Sharp Tucker Underwood Vance
Wells York Zimmer Ashby Brooks""".split()

ROLES = ["Engineering lead", "Network engineer", "Data analyst", "Research engineer", "Support specialist",
         "Compiler engineer", "Staff engineer", "Sales lead", "Engineering manager", "Product designer"]

PEOPLE = [
    {"id": i, "name": f"{FIRST[i % 50]} {LAST[i // 50]}", "role": ROLES[(i * 7) % 10]}
    for i in range(5000)
]


@component
def Person(person: dict):
    return div(
        Avatar(person["name"], size="sm"),
        div(
            p(person["name"], className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100"),
            p(person["role"], className="truncate text-xs text-zinc-500 dark:text-zinc-400"),
            className="min-w-0 flex-1",
        ),
        className="flex h-full items-center gap-3 px-3",
    )


@component
def Directory():
    query, set_query = state("")
    wanted = query.strip().lower()
    found = [person for person in PEOPLE if wanted in person["name"].lower() or wanted in person["role"].lower()]

    return div(
        h1("Team directory", className="text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
        # Read out when it changes, so a screen reader hears how many are left without leaving the box.
        p(
            f"{len(found):,} of {len(PEOPLE):,} people" if wanted else f"{len(PEOPLE):,} people",
            aria_live="polite",
            className="mt-1 mb-4 text-sm text-zinc-500 dark:text-zinc-400",
        ),
        TextField(query, set_query, label="Search", placeholder="Search by name or role", icon="search"),
        VirtualList(
            found,
            row=lambda person: Person(person),
            row_height=56,
            height=420,
            id_field="id",
            label="Team",
            empty="No one matches.",
            className="mt-3 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900",
        ),
        className="w-full max-w-lg",
    )
