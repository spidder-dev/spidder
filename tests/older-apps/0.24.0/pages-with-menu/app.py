"""Pages with a menu.

A workspace with a sidebar: an overview, a table of projects with a page for
each, and the team. Each page has its own address, so Back, Forward, reloading
and sharing a link all work; the sidebar marks where you are, and an address
that matches no page gets a page that says so. On a phone the sidebar becomes a
drawer.
"""

from spidder import component, location, state, Router, a, aside, button, div, h1, h2, header, li, main, nav, ol, p, span, ul
from spidder.ui import Avatar, Badge, Drawer, Icon, Progress, Table

# Avatars in greys, as the rest of the app: the people are told apart by their initials.
PLAIN = "bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"

PROJECTS = [
    {"id": "apollo", "name": "Apollo", "summary": "The new onboarding flow", "status": "On track", "lead": "Ada Lovelace",
     "due": "Jan 14", "tasks": [("Map the sign-up steps", True), ("Design the welcome screens", True),
                                ("Write the empty states", True), ("Build the checklist", False), ("Test with ten new users", False)]},
    {"id": "beacon", "name": "Beacon", "summary": "Alerts when a deploy fails", "status": "At risk", "lead": "Grace Hopper",
     "due": "Jan 9", "tasks": [("Listen for failed deploys", True), ("Pick who gets paged", False),
                               ("Send alerts to chat", False), ("Quiet hours", False)]},
    {"id": "compass", "name": "Compass", "summary": "Search across every workspace", "status": "Planning", "lead": "Alan Turing",
     "due": "Feb 2", "tasks": [("Choose a search index", False), ("Index projects and people", False), ("Design the results", False)]},
    {"id": "delta", "name": "Delta", "summary": "Billing moves to usage pricing", "status": "On track", "lead": "Katherine Johnson",
     "due": "Dec 30", "tasks": [("Meter usage", True), ("Price plans", True), ("Update invoices", True), ("Email customers", False)]},
    {"id": "ember", "name": "Ember", "summary": "Dark mode for the dashboard", "status": "Shipped", "lead": "Margaret Hamilton",
     "due": "Dec 18", "tasks": [("Pick the colours", True), ("Theme the charts", True), ("Remember the choice", True)]},
]
TONES = {"On track": "green", "At risk": "amber", "Planning": "slate", "Shipped": "blue"}

TEAM = [
    {"name": "Ada Lovelace", "role": "Engineering lead", "email": "ada@orbit.dev"},
    {"name": "Grace Hopper", "role": "Engineering manager", "email": "grace@orbit.dev"},
    {"name": "Alan Turing", "role": "Research engineer", "email": "alan@orbit.dev"},
    {"name": "Katherine Johnson", "role": "Data analyst", "email": "katherine@orbit.dev"},
    {"name": "Margaret Hamilton", "role": "Product engineer", "email": "margaret@orbit.dev"},
    {"name": "Edsger Dijkstra", "role": "Staff engineer", "email": "edsger@orbit.dev"},
]

ACTIVITY = [
    ("Grace Hopper", "marked Beacon at risk", "12 min ago"),
    ("Ada Lovelace", "finished Write the empty states", "1 hour ago"),
    ("Katherine Johnson", "finished Update invoices", "3 hours ago"),
    ("Margaret Hamilton", "shipped Ember", "Yesterday"),
]

# The sidebar: each label, its icon and the path it goes to.
MENU = [("Overview", "home", "/"), ("Projects", "folder", "/projects"), ("Team", "users", "/team")]


def is_here(path: str, to: str) -> bool:
    """Whether the page at `path` belongs under the link to `to`: /projects/apollo is under Projects."""
    return path == to or (to != "/" and path.startswith(to + "/"))


def find(id: str):
    found = [project for project in PROJECTS if project["id"] == id]
    return found[0] if found else None


def done(project: dict) -> int:
    return len([task for task in project["tasks"] if task[1]])


def percent(project: dict) -> int:
    return round(done(project) * 100 / len(project["tasks"]))


def trail(path: str) -> list:
    """The breadcrumb for `path`: each step's label and address."""
    project = find(path[len("/projects/"):]) if path.startswith("/projects/") else None
    if project:
        return [("Projects", "/projects"), (project["name"], path)]
    section = [label for label, _, to in MENU if path == to]
    return [(section[0], path)] if section else [("Page not found", path)]


@component
def Title(text: str, sub: str):
    return div(
        h1(text, className="text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
        p(sub, className="mt-1 text-sm text-zinc-500 dark:text-zinc-400"),
        className="mb-6",
    )


@component
def Stat(label: str, value: str, change: str, up: bool, note: str):
    return div(
        p(label, className="truncate text-sm text-zinc-500 dark:text-zinc-400"),
        div(
            p(value, className="text-2xl font-semibold tracking-tight tabular-nums text-zinc-950 dark:text-zinc-50"),
            span(
                Icon("trending-up" if up else "trending-down", size="sm"),
                span(change),
                className="inline-flex items-center gap-1 rounded-md border border-zinc-200 dark:border-zinc-800 px-1.5 py-0.5 text-xs font-medium text-zinc-700 dark:text-zinc-300",
            ),
            className="mt-1.5 flex flex-wrap items-center justify-between gap-2",
        ),
        p(note, className="mt-1 hidden text-xs text-zinc-500 dark:text-zinc-400 sm:block"),
        className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 p-4 shadow-xs",
    )


@component
def Overview():
    open_tasks = sum(len(project["tasks"]) - done(project) for project in PROJECTS)
    active = [project for project in PROJECTS if project["status"] != "Shipped"]
    return div(
        Title("Good morning, Ada", "Here is what moved across your projects this week."),
        div(
            Stat("Active projects", str(len(active)), "+1", True, "One more than last month"),
            Stat("Open tasks", str(open_tasks), "-4", False, "Four fewer than last week"),
            Stat("Tasks done", "12", "+20%", True, "The best week this quarter"),
            Stat("On time", "92%", "+3%", True, "Of tasks due this month"),
            className="grid grid-cols-2 gap-3 lg:grid-cols-4",
        ),
        div(
            div(
                h2("In progress", className="mb-3 text-sm font-medium text-zinc-950 dark:text-zinc-50"),
                ul(
                    [
                        li(
                            a(
                                div(
                                    p(project["name"], className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                                    p(f"Due {project['due']}", className="text-xs text-zinc-500 dark:text-zinc-400"),
                                    className="w-28 shrink-0",
                                ),
                                Progress(percent(project), className="flex-1"),
                                span(f"{percent(project)}%", className="w-10 text-right text-xs tabular-nums text-zinc-500 dark:text-zinc-400"),
                                href=f"/projects/{project['id']}",
                                className="flex items-center gap-4 px-4 py-3 hover:bg-zinc-50 dark:hover:bg-zinc-800/50",
                            ),
                            key=project["id"],
                        )
                        for project in active
                    ],
                    className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 shadow-xs",
                ),
                className="lg:col-span-3",
            ),
            div(
                h2("Recent activity", className="mb-3 text-sm font-medium text-zinc-950 dark:text-zinc-50"),
                ul(
                    [
                        li(
                            Avatar(who, size="sm", className=PLAIN),
                            div(
                                p(span(who, className="font-medium text-zinc-900 dark:text-zinc-100"), span(f" {what}", className="text-zinc-600 dark:text-zinc-400")),
                                p(
                                    Icon("clock", size="sm"),
                                    span(when),
                                    className="mt-0.5 flex items-center gap-1 text-xs text-zinc-500 dark:text-zinc-400",
                                ),
                                className="min-w-0 text-sm",
                            ),
                            className="flex gap-3",
                            key=f"{who} {what}",
                        )
                        for who, what, when in ACTIVITY
                    ],
                    className="flex flex-col gap-4",
                ),
                className="lg:col-span-2",
            ),
            className="mt-6 grid gap-6 lg:grid-cols-5",
        ),
    )


@component
def Projects():
    rows = [
        {"id": project["id"], "name": project["name"], "summary": project["summary"], "status": project["status"], "progress": percent(project),
         "lead": project["lead"], "due": project["due"]}
        for project in PROJECTS
    ]
    return div(
        Title("Projects", f"{len(PROJECTS)} projects. Click a column to sort, or a name to open it."),
        Table(
            [
                {"key": "name", "label": "Project"},
                {"key": "status", "label": "Status", "badge": TONES},
                {"key": "progress", "label": "Progress", "align": "right"},
                {"key": "lead", "label": "Lead"},
                {"key": "due", "label": "Due", "sortable": False},
            ],
            rows,
            label="Projects",
            cell=lambda row, key: div(
                [
                    a(row["name"], href=f"/projects/{row['id']}", className="font-medium text-zinc-900 dark:text-zinc-100 hover:underline"),
                    p(row["summary"], className="text-xs whitespace-nowrap text-zinc-500 dark:text-zinc-400"),
                ]
            )
            if key == "name"
            else div(
                span(
                    span(style=f"width: {row['progress']}%", className="block h-full rounded-full bg-zinc-900 dark:bg-zinc-100"),
                    aria_hidden="true",
                    className="h-1.5 w-16 overflow-hidden rounded-full bg-zinc-100 dark:bg-zinc-800",
                ),
                span(f"{row['progress']}%", className="w-9 tabular-nums"),
                className="flex items-center justify-end gap-2.5",
            )
            if key == "progress"
            else div(
                Avatar(row["lead"], size="sm", className=PLAIN),
                span(row["lead"], className="whitespace-nowrap"),
                className="flex items-center gap-2.5",
            )
            if key == "lead"
            else None,
        ),
    )


@component
def ProjectDetail(project: dict):
    return div(
        div(
            div(
                h1(project["name"], className="text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                Badge(project["status"], tone=TONES[project["status"]], dot=True),
                className="flex flex-wrap items-center gap-3",
            ),
            p(project["summary"], className="mt-1 text-sm text-zinc-500 dark:text-zinc-400"),
            className="mb-6",
        ),
        div(
            div(
                Avatar(project["lead"], size="sm", className=PLAIN),
                p(span("Lead", className="block text-xs text-zinc-500 dark:text-zinc-400"), span(project["lead"], className="font-medium text-zinc-900 dark:text-zinc-100")),
                className="flex items-center gap-3",
            ),
            div(
                span(Icon("calendar", size="sm"), className="grid size-7 place-items-center rounded-full bg-zinc-100 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400"),
                p(span("Due", className="block text-xs text-zinc-500 dark:text-zinc-400"), span(project["due"], className="font-medium text-zinc-900 dark:text-zinc-100")),
                className="flex items-center gap-3",
            ),
            Progress(percent(project), label=f"{done(project)} of {len(project['tasks'])} tasks done", className="col-span-2 mt-2"),
            className="grid grid-cols-2 gap-3 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 p-4 text-sm shadow-xs",
        ),
        h2("Tasks", className="mt-6 mb-3 text-sm font-medium text-zinc-950 dark:text-zinc-50"),
        ul(
            [
                li(
                    span(
                        Icon("check", size="sm") if finished else None,
                        className="grid size-5 place-items-center rounded-full "
                        + ("bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900" if finished else "border border-zinc-300 dark:border-zinc-700"),
                    ),
                    span(title, className="text-zinc-500 dark:text-zinc-400 line-through" if finished else "text-zinc-900 dark:text-zinc-100"),
                    span("Done" if finished else "To do", className="sr-only"),
                    className="flex items-center gap-3 px-4 py-2.5 text-sm",
                    key=title,
                )
                for title, finished in project["tasks"]
            ],
            className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 shadow-xs",
        ),
        className="max-w-2xl",
    )


@component
def Project(id: str):
    # One page for every project: /projects/apollo gives it id="apollo". Projects stays marked in the sidebar.
    project = find(id)
    return ProjectDetail(project) if project else NotFound()


@component
def Team():
    return div(
        Title("Team", f"{len(TEAM)} people across {len(PROJECTS)} projects."),
        ul(
            [
                li(
                    Avatar(person["name"], className=PLAIN),
                    div(
                        p(person["name"], className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                        p(person["role"], className="text-xs text-zinc-500 dark:text-zinc-400"),
                        a(person["email"], href=f"mailto:{person['email']}", className="mt-1 block truncate text-xs text-zinc-500 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100"),
                        className="min-w-0",
                    ),
                    className="flex items-center gap-3 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 p-4 shadow-xs",
                    key=person["name"],
                )
                for person in TEAM
            ],
            className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3",
        ),
    )


@component
def NotFound():
    path, _ = location()
    return div(
        p("404", className="text-sm font-semibold text-zinc-500 dark:text-zinc-400"),
        Title("Page not found", f"Nothing lives at {path}. It may have moved, or the link has a typo."),
        a(
            Icon("home"),
            span("Go to the overview"),
            href="/",
            className="inline-flex items-center gap-2 rounded-lg bg-zinc-900 dark:bg-zinc-100 px-3.5 py-2 text-sm font-medium text-white dark:text-zinc-900 hover:bg-zinc-800 dark:hover:bg-zinc-200",
        ),
        className="flex flex-col items-start py-10",
    )


@component
def SideLink(label: str, to: str, icon: str = "", on_go=None):
    path, _ = location()
    # aria-current tells screen readers which link is the page they are on, as the grey tells everyone else:
    # "page" on the link to this very page, "true" on the section it sits in.
    current = "page" if path == to else "true" if is_here(path, to) else None
    return a(
        Icon(icon, className="text-zinc-950 dark:text-zinc-50" if current else "text-zinc-400 dark:text-zinc-500") if icon
        else span(className="ml-1 mr-0.5 size-2 rounded-full " + ("bg-zinc-900 dark:bg-zinc-100" if current else "bg-zinc-300 dark:bg-zinc-600")),
        span(label),
        href=to,
        on_click=on_go,
        aria_current=current,
        className="flex items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm font-medium transition-colors "
        + ("bg-zinc-200/70 dark:bg-zinc-800 text-zinc-950 dark:text-zinc-50" if current else "text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200/50 dark:hover:bg-zinc-800/60 hover:text-zinc-950 dark:hover:text-zinc-50"),
    )


@component
def SideNav(on_go=None):
    """The links, in the sidebar or in the drawer. `on_go` runs on a click: the drawer closes."""
    return nav(
        ul(
            [li(SideLink(label, to, icon, on_go=on_go), key=to) for label, icon, to in MENU],
            className="flex flex-col gap-0.5",
        ),
        div(
            p("Active projects", className="mb-1 px-2.5 text-xs font-medium text-zinc-500 dark:text-zinc-400"),
            ul(
                [
                    li(SideLink(project["name"], f"/projects/{project['id']}", on_go=on_go), key=project["id"])
                    for project in PROJECTS
                    if project["status"] != "Shipped"
                ],
                className="flex flex-col gap-0.5",
            ),
        ),
        aria_label="Main",
        className="flex flex-col gap-6",
    )


@component
def Workspace():
    return a(
        span("O", aria_hidden="true", className="grid size-8 place-items-center rounded-lg bg-zinc-900 dark:bg-zinc-100 text-sm font-semibold text-white dark:text-zinc-900"),
        span(
            span("Orbit", className="block text-sm font-semibold text-zinc-950 dark:text-zinc-50"),
            span("Product team", className="block text-xs text-zinc-500 dark:text-zinc-400"),
            className="leading-tight",
        ),
        href="/",
        className="flex items-center gap-2.5 rounded-lg p-1.5 hover:bg-zinc-200/50 dark:hover:bg-zinc-800/60",
    )


@component
def Me():
    return div(
        Avatar("Ada Lovelace", size="sm", className=PLAIN),
        div(
            p("Ada Lovelace", className="text-sm font-medium text-zinc-950 dark:text-zinc-50"),
            p("ada@orbit.dev", className="truncate text-xs text-zinc-500 dark:text-zinc-400"),
            className="min-w-0 leading-tight",
        ),
        className="flex items-center gap-2.5 border-t border-zinc-200 dark:border-zinc-800 px-1.5 pt-3",
    )


@component
def Breadcrumb(steps: list):
    return nav(
        ol(
            [
                li(
                    Icon("chevron-right", size="sm", className="text-zinc-400 dark:text-zinc-500") if at > 0 else None,
                    # The last step is the page you are on: not a link.
                    span(label, aria_current="page", className="font-medium text-zinc-950 dark:text-zinc-50")
                    if at == len(steps) - 1
                    else a(label, href=to, className="hover:text-zinc-950 dark:hover:text-zinc-50"),
                    className="flex items-center gap-1.5",
                    key=to,
                )
                for at, (label, to) in enumerate(steps)
            ],
            className="flex items-center gap-1.5 text-sm text-zinc-500 dark:text-zinc-400",
        ),
        aria_label="Breadcrumb",
    )


@component
def App():
    path, _ = location()
    sidebar, set_sidebar = state(True)
    drawer, set_drawer = state(False)
    steps = trail(path)
    return div(
        aside(
            Workspace(),
            div(SideNav(), className="flex-1"),
            Me(),
            id="sidebar",
            className=("hidden md:flex" if sidebar else "hidden") + " w-60 shrink-0 flex-col gap-6 p-3",
        ),
        Drawer(
            "Orbit",
            lambda: set_drawer(False),
            div(SideNav(on_go=lambda: set_drawer(False)), className="-mx-2.5 flex-1"),
            Me(),
            side="left",
            size="sm",
        )
        if drawer
        else None,
        div(
            div(
                header(
                    button(
                        Icon("panel-left"),
                        type="button",
                        aria_label="Menu",
                        aria_haspopup="dialog",
                        aria_expanded="true" if drawer else "false",
                        on_click=lambda: set_drawer(True),
                        className="grid size-8 place-items-center rounded-lg text-zinc-600 dark:text-zinc-400 hover:bg-zinc-100 dark:hover:bg-zinc-800 hover:text-zinc-950 dark:hover:text-zinc-50 md:hidden",
                    ),
                    button(
                        Icon("panel-left"),
                        type="button",
                        aria_label="Sidebar",
                        aria_controls="sidebar",
                        aria_expanded="true" if sidebar else "false",
                        on_click=lambda: set_sidebar(not sidebar),
                        className="hidden size-8 place-items-center rounded-lg text-zinc-600 dark:text-zinc-400 hover:bg-zinc-100 dark:hover:bg-zinc-800 hover:text-zinc-950 dark:hover:text-zinc-50 md:grid",
                    ),
                    span(aria_hidden="true", className="mx-1 h-4 w-px bg-zinc-200 dark:bg-zinc-700"),
                    Breadcrumb(steps),
                    className="flex h-12 items-center gap-2 border-b border-zinc-100 dark:border-zinc-800 px-3",
                ),
                main(
                    Router(
                        {
                            "/": Overview,
                            "/projects": Projects,
                            "/projects/<id>": Project,
                            "/team": Team,
                        },
                        not_found=NotFound,
                    ),
                    className="flex-1 px-4 py-6 sm:px-8",
                ),
                className="flex flex-1 flex-col bg-white dark:bg-zinc-900 md:rounded-xl md:border md:border-zinc-200 dark:md:border-zinc-800 md:shadow-xs",
            ),
            className="flex min-w-0 flex-1 flex-col md:py-2 md:pr-2 " + ("" if sidebar else "md:pl-2"),
        ),
        # Read out when the page changes: the link keeps the focus, so a screen reader hears where it went.
        p(f"{steps[-1][0]} page", aria_live="polite", className="sr-only"),
        className="flex min-h-dvh w-full bg-white dark:bg-zinc-950 md:bg-zinc-100 dark:md:bg-zinc-950",
    )
