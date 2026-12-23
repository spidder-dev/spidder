"""A project list from spidder.ui's Table, Menu and Dialog, with no classes of
its own beyond the page layout.

    spidder dev examples/projects.py
"""

from spidder import component, state, div, h1, p
from spidder.ui import Badge, Button, Dialog, Menu, Stack, Table, Toast

PROJECTS = [
    {"id": 1, "name": "Website", "owner": "Ada", "tasks": 12},
    {"id": 2, "name": "Mobile app", "owner": "Grace", "tasks": 31},
    {"id": 3, "name": "Billing", "owner": "Linus", "tasks": 7},
    {"id": 4, "name": "Onboarding", "owner": "Ada", "tasks": 18},
]

COLUMNS = [
    {"key": "name", "label": "Project"},
    {"key": "owner", "label": "Owner"},
    {"key": "tasks", "label": "Open tasks", "align": "right"},
]


@component
def Projects():
    projects, set_projects = state(PROJECTS)
    confirming, set_confirming = state(False)
    notice, set_notice = state("")
    open_tasks = sum([project["tasks"] for project in projects])

    return div(
        Stack(
            Stack(
                h1("Projects", className="text-2xl font-semibold tracking-tight"),
                Badge(f"{open_tasks} open tasks", tone="indigo"),
                horizontal=True,
                gap="sm",
            ),
            Menu(
                "Actions",
                [
                    {"label": "New project", "icon": "plus", "shortcut": "N"},
                    {"label": "Export", "icon": "download"},
                    {"label": "Delete all", "icon": "trash", "danger": True},
                ],
                on_select=lambda label: set_confirming(True)
                if label == "Delete all"
                else set_notice(f"{label}: not in this example"),
                align="end",
            ),
            horizontal=True,
            justify="between",
        ),
        # Click a header to sort; click again to reverse.
        Table(COLUMNS, projects, empty="No projects left"),
        p("Tip: open the menu and use the arrow keys.", className="text-sm text-zinc-500"),
        Dialog(
            "Delete all projects?",
            lambda: set_confirming(False),
            Stack(
                Button("Cancel", variant="secondary", on_click=lambda: set_confirming(False)),
                Button(
                    "Delete all",
                    variant="danger",
                    on_click=lambda: (set_projects([]), set_confirming(False), set_notice("Deleted")),
                ),
                horizontal=True,
                justify="end",
                gap="sm",
            ),
            description=f"This removes {len(projects)} projects. It cannot be undone.",
            size="sm",
        )
        if confirming
        else None,
        Toast(notice, on_close=lambda: set_notice("")) if notice else None,
        className="mx-auto mt-12 flex max-w-2xl flex-col gap-6 px-4",
    )
