"""Search kept in the URL.

An issue list whose search, state, label and order all live in the address:
/?q=export&state=closed. Copy the link and someone else sees the same list;
reload and nothing is lost; Back undoes the last filter. Typing replaces the
address as you go, so it doesn't fill the history one letter at a time.
"""

from urllib.parse import urlencode

from spidder import component, location, navigate, unique_id, Router, a, div, h1, h2, input, label, li, nav, p, span, ul
from spidder.ui import Badge, Icon, Select

ISSUES = [
    {"number": 214, "title": "Export to CSV drops the last row", "state": "open", "label": "bug", "author": "grace", "days": 0, "comments": 4},
    {"number": 213, "title": "Dark mode for the settings page", "state": "open", "label": "feature", "author": "hedy", "days": 1, "comments": 9},
    {"number": 211, "title": "Document the export options", "state": "open", "label": "docs", "author": "ada", "days": 2, "comments": 1},
    {"number": 209, "title": "Date picker opens behind the dialog", "state": "open", "label": "bug", "author": "linus", "days": 3, "comments": 6},
    {"number": 207, "title": "Keyboard shortcut to start a search", "state": "open", "label": "feature", "author": "alan", "days": 5, "comments": 2},
    {"number": 204, "title": "Crash when a project has no owner", "state": "closed", "label": "bug", "author": "barbara", "days": 6, "comments": 11},
    {"number": 202, "title": "Export a whole workspace at once", "state": "open", "label": "feature", "author": "grace", "days": 8, "comments": 14},
    {"number": 199, "title": "Typos in the getting started guide", "state": "closed", "label": "docs", "author": "katherine", "days": 9, "comments": 0},
    {"number": 197, "title": "Search ignores accented letters", "state": "open", "label": "bug", "author": "karen", "days": 11, "comments": 3},
    {"number": 193, "title": "Timeline view for milestones", "state": "closed", "label": "feature", "author": "frances", "days": 15, "comments": 21},
    {"number": 190, "title": "Invite emails land in spam", "state": "closed", "label": "bug", "author": "radia", "days": 18, "comments": 7},
    {"number": 186, "title": "Explain roles and permissions", "state": "open", "label": "docs", "author": "john", "days": 22, "comments": 2},
]

STATES = ["open", "closed", "all"]
LABELS = ["all", "bug", "feature", "docs"]
SORTS = {"newest": "Newest first", "oldest": "Oldest first", "comments": "Most discussed"}

# What each setting is when the address doesn't say. A setting at its default is left out of the address.
DEFAULTS = {"q": "", "state": "open", "label": "all", "sort": "newest"}

TONES = {"bug": "red", "feature": "blue", "docs": "slate"}


def read(query: dict) -> dict:
    """The settings the address asks for. Anything unknown, such as ?state=maybe, falls back to its default."""
    return {
        "q": query.get("q", "").strip(),
        "state": query.get("state") if query.get("state") in STATES else DEFAULTS["state"],
        "label": query.get("label") if query.get("label") in LABELS else DEFAULTS["label"],
        "sort": query.get("sort") if query.get("sort") in SORTS else DEFAULTS["sort"],
    }


def address(settings: dict, key: str, value: str) -> str:
    """The address with one setting changed, keeping the others and dropping any left at its default."""
    changed = {**settings, key: value}
    kept = {name: changed[name] for name in DEFAULTS if changed[name] != DEFAULTS[name]}
    return "/?" + urlencode(kept) if kept else "/"


def matches(issue: dict, settings: dict, state: str) -> bool:
    return (
        (state == "all" or issue["state"] == state)
        and (settings["label"] == "all" or issue["label"] == settings["label"])
        and settings["q"].lower() in issue["title"].lower()
    )


def ordered(issues: list, sort: str) -> list:
    if sort == "comments":
        return sorted(issues, key=lambda issue: issue["comments"], reverse=True)
    return sorted(issues, key=lambda issue: issue["days"], reverse=sort == "oldest")


def when(days: int) -> str:
    return "today" if days == 0 else "yesterday" if days == 1 else f"{days} days ago"


@component
def Issue(issue: dict):
    closed = issue["state"] == "closed"
    return li(
        className="flex gap-3 px-4 py-3.5 hover:bg-zinc-50 sm:px-5",
        children=[
            span(
                role="img",
                aria_label="Closed" if closed else "Open",
                className="mt-0.5 shrink-0 text-zinc-400" if closed else "mt-[3px] grid size-3.5 shrink-0 place-items-center rounded-full ring-2 ring-emerald-600",
                children=[Icon("success", size="sm") if closed else span(className="size-1 rounded-full bg-emerald-600")],
            ),
            div(
                className="min-w-0 flex-1",
                children=[
                    div(
                        className="flex flex-wrap items-center gap-x-2 gap-y-1",
                        children=[
                            h2(issue["title"], className="text-sm font-medium text-zinc-950"),
                            Badge(issue["label"], tone=TONES[issue["label"]]),
                        ],
                    ),
                    p(
                        f"#{issue['number']} · {'closed' if closed else 'opened'} {when(issue['days'])} by {issue['author']}",
                        className="mt-1 text-xs text-zinc-500",
                    ),
                ],
            ),
            span(
                f"{issue['comments']} comments" if issue["comments"] != 1 else "1 comment",
                className="hidden shrink-0 self-center text-xs tabular-nums text-zinc-500 sm:block",
            ),
        ],
    )


@component
def Issues():
    _, query = location()
    settings = read(query)
    box = unique_id("search")
    found = ordered([issue for issue in ISSUES if matches(issue, settings, settings["state"])], settings["sort"])
    counts = {state: len([issue for issue in ISSUES if matches(issue, settings, state)]) for state in STATES}
    filtered = settings != {**DEFAULTS, "state": settings["state"]}

    return div(
        className="mx-auto w-full max-w-3xl px-4 py-8 sm:px-8",
        children=[
            div(
                className="mb-5 flex items-end justify-between gap-4",
                children=[
                    div(
                        children=[
                            p("orbit / web", className="text-sm text-zinc-500"),
                            h1("Issues", className="text-xl font-semibold tracking-tight text-zinc-950"),
                        ]
                    ),
                    a("Clear filters", href="/", className="text-sm font-medium text-zinc-600 underline-offset-4 hover:text-zinc-950 hover:underline")
                    if filtered
                    else None,
                ],
            ),
            div(
                className="flex flex-col gap-3 sm:flex-row sm:items-end",
                children=[
                    div(
                        className="relative flex-1",
                        children=[
                            label("Search issues", for_=box, className="sr-only"),
                            span(className="pointer-events-none absolute top-2.5 left-3 text-zinc-400", children=[Icon("search")]),
                            input(
                                id=box,
                                type="search",
                                # The box shows what the address says; typing changes the address, not a state.
                                value=query.get("q", ""),
                                on_input=lambda text: navigate(address(settings, "q", text), replace=True),
                                placeholder="Search titles…",
                                autocomplete="off",
                                className="h-10 w-full rounded-lg bg-white pr-3 pl-9.5 text-sm text-zinc-950 shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                                "ring-1 ring-inset ring-zinc-950/12 placeholder:text-zinc-500 hover:ring-zinc-950/20 focus:outline-4 "
                                "focus:outline-offset-0 focus:outline-zinc-900/10 focus:ring-zinc-900 [&::-webkit-search-cancel-button]:appearance-none",
                            ),
                        ],
                    ),
                    div(
                        className="grid grid-cols-2 gap-3 sm:flex",
                        children=[
                            Select(
                                settings["label"].capitalize() if settings["label"] != "all" else "All labels",
                                ["All labels", "Bug", "Feature", "Docs"],
                                on_change=lambda picked: navigate(address(settings, "label", "all" if picked == "All labels" else picked.lower())),
                                label="Label",
                                className="sm:w-36",
                            ),
                            Select(
                                SORTS[settings["sort"]],
                                list(SORTS.values()),
                                on_change=lambda picked: navigate(address(settings, "sort", [key for key, name in SORTS.items() if name == picked][0])),
                                label="Order",
                                className="sm:w-40",
                            ),
                        ],
                    ),
                ],
            ),
            div(
                className="mt-5 overflow-hidden rounded-xl bg-white ring-1 ring-zinc-950/[0.08] shadow-[0_1px_2px_rgb(24_24_27/0.04)]",
                children=[
                    nav(
                        aria_label="Issue state",
                        className="flex gap-1 border-b border-zinc-100 bg-zinc-50/70 px-2 py-1.5",
                        children=[
                            # Plain links: each is a real address, so it can be opened in a new tab or copied.
                            a(
                                href=address(settings, "state", state),
                                aria_current="page" if state == settings["state"] else None,
                                aria_label=f"{state.capitalize()}, {counts[state]}",
                                className="flex items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium transition "
                                + ("bg-white text-zinc-950 shadow-xs ring-1 ring-zinc-950/10" if state == settings["state"] else "text-zinc-500 hover:text-zinc-950"),
                                children=[span(state.capitalize()), span(str(counts[state]), className="tabular-nums text-zinc-400")],
                                key=state,
                            )
                            for state in STATES
                        ],
                    ),
                    ul(className="divide-y divide-zinc-100", children=[Issue(issue, key=issue["number"]) for issue in found])
                    if found
                    else div(
                        className="flex flex-col items-center gap-1.5 px-6 py-14 text-center",
                        children=[
                            p("No issues match.", className="text-sm font-medium text-zinc-950"),
                            p(
                                children=[span("Try other words, or "), a("clear the filters", href="/", className="font-medium text-zinc-950 underline underline-offset-4"), span(".")],
                                className="text-sm text-zinc-500",
                            ),
                        ],
                    ),
                ],
            ),
            p(
                f"{len(found)} issue" if len(found) == 1 else f"{len(found)} issues",
                aria_live="polite",
                className="mt-3 text-xs text-zinc-500",
            ),
        ],
    )


@component
def NotFound():
    return div(
        className="mx-auto flex max-w-md flex-col items-center gap-2 px-6 py-24 text-center",
        children=[
            h1("No page here", className="text-lg font-semibold text-zinc-950"),
            a("Go to the issues", href="/", className="text-sm font-medium text-zinc-600 underline underline-offset-4 hover:text-zinc-950"),
        ],
    )


@component
def App():
    # One page, at /: the router keeps the address in step with the page, and the preview shows it above.
    return div(className="min-h-full w-full bg-zinc-50", children=[Router({"/": Issues}, not_found=NotFound)])
