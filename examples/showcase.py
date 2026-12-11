"""Every spidder.ui component on one page, for seeing how they look.

    spidder dev examples/showcase.py
"""

from spidder import component, state, div, h1, h2, p, section
from spidder.ui import (
    Alert, AsyncView, Avatar, Badge, Button, Card, Checkbox, Dialog, Icon, Menu, Progress, Select, Skeleton, Spinner, Stack, Switch, Table, Tabs,
    TextField, Toast,
)

PEOPLE = [
    {"id": 1, "name": "Ada Lovelace", "role": "Engineer", "status": "Active", "commits": 1204},
    {"id": 2, "name": "Grace Hopper", "role": "Admiral", "status": "Away", "commits": 873},
    {"id": 3, "name": "Linus Torvalds", "role": "Maintainer", "status": "Active", "commits": 4410},
]


@component
def Showcase():
    name, set_name = state("Ada Lovelace")
    email, set_email = state("ada@")
    news, set_news = state(True)
    alerts, set_alerts = state(False)
    plan, set_plan = state("Pro")
    tab, set_tab = state("Overview")
    tab2, set_tab2 = state("Account")
    asking, set_asking = state(False)
    toast, set_toast = state(True)
    picked, set_picked = state("")

    return div(
        className="min-h-screen bg-zinc-50 px-6 py-12",
        children=[
            div(
                className="mx-auto flex max-w-4xl flex-col gap-10",
                children=[
                    div(
                        className="flex flex-col gap-2",
                        children=[
                            h1("spidder.ui", className="text-3xl font-semibold tracking-tight text-zinc-950"),
                            p("Every component, as it looks out of the box.", className="text-zinc-500"),
                        ],
                    ),
                    section(
                        className="flex flex-col gap-4",
                        children=[
                            h2("Buttons", className="text-sm font-medium text-zinc-500"),
                            Stack(
                                horizontal=True,
                                gap="sm",
                                children=[
                                    Button("Primary", icon="plus"),
                                    Button("Secondary", variant="secondary"),
                                    Button("Soft", variant="soft"),
                                    Button("Ghost", variant="ghost"),
                                    Button("Delete", variant="danger", icon="trash"),
                                    Button("Saving", loading=True),
                                    Button("Small", size="sm", variant="secondary"),
                                    Button("Large", size="lg", end_icon="arrow-right"),
                                ],
                            ),
                            Stack(
                                horizontal=True,
                                gap="sm",
                                children=[
                                    Badge("Neutral"),
                                    Badge("Active", tone="green", dot=True),
                                    Badge("Pending", tone="amber", dot=True),
                                    Badge("Failed", tone="red"),
                                    Badge("Info", tone="blue"),
                                    Badge("New", tone="indigo"),
                                    Spinner("Loading"),
                                    Spinner("Thinking", variant="dots"),
                                    Button("Upgrade to Pro", variant="beam", end_icon="arrow-right"),
                                ],
                            ),
                            Stack(
                                horizontal=True,
                                gap="sm",
                                children=[
                                    Avatar("Ada Lovelace", size="lg"),
                                    Avatar("Grace Hopper"),
                                    Avatar("Linus Torvalds"),
                                    Avatar("Margaret Hamilton", size="sm"),
                                ],
                            ),
                        ],
                    ),
                    div(
                        className="grid gap-6 md:grid-cols-2",
                        children=[
                            Card(
                                "Profile",
                                description="How others see you on the team.",
                                icon="user",
                                children=Stack(
                                    children=[
                                        TextField(name, on_input=lambda v: set_name(v), label="Name", icon="user"),
                                        TextField(
                                            email,
                                            on_input=lambda v: set_email(v),
                                            label="Email",
                                            icon="mail",
                                            error="Enter a full email address" if "." not in email else "",
                                            hint="Only used for sign-in.",
                                        ),
                                        Select(plan, ["Free", "Pro", "Team"], on_change=lambda v: set_plan(v), label="Plan"),
                                        Stack(
                                            horizontal=True,
                                            justify="end",
                                            gap="sm",
                                            children=[
                                                Button("Cancel", variant="secondary"),
                                                Button("Save changes", icon="check"),
                                            ],
                                        ),
                                    ],
                                ),
                            ),
                            Card(
                                "Notifications",
                                description="Choose what reaches your inbox.",
                                icon="mail",
                                children=Stack(
                                    children=[
                                        Checkbox(news, on_change=lambda c: set_news(c), label="Product news",
                                                 description="A short email once a month."),
                                        Checkbox(not news, on_change=lambda c: set_news(not c), label="Weekly digest"),
                                        Switch(alerts, on_change=lambda c: set_alerts(c), label="Security alerts",
                                               description="Sign-ins from new devices."),
                                        Switch(not alerts, on_change=lambda c: set_alerts(not c), label="Mentions"),
                                    ],
                                ),
                            ),
                        ],
                    ),
                    div(
                        className="grid gap-6 md:grid-cols-3",
                        children=[
                            Card(
                                "Starter",
                                description="For trying things out.",
                                children=Progress(35, label="Storage used"),
                            ),
                            Card(
                                "Pro",
                                description="Recommended for growing teams.",
                                icon="success",
                                highlight=True,
                                children=Progress(100, label="Setup complete", tone="green"),
                            ),
                            Card(
                                children=div(
                                    className="flex items-center gap-3",
                                    children=[
                                        Skeleton("2.5rem", "2.5rem", round=True),
                                        div(
                                            className="flex flex-1 flex-col gap-2",
                                            children=[Skeleton("70%"), Skeleton("45%", "0.75rem")],
                                        ),
                                    ],
                                ),
                            ),
                        ],
                    ),
                    section(
                        className="flex flex-col gap-4",
                        children=[
                            h2("Made yours with className=", className="text-sm font-medium text-zinc-500"),
                            Stack(
                                horizontal=True,
                                gap="sm",
                                children=[
                                    Button("Green pill", className="bg-emerald-600 ring-emerald-700 rounded-full px-6"),
                                    Button("Square", variant="secondary", className="rounded-none"),
                                    Badge("Big badge", tone="amber", className="px-4 py-1 text-sm"),
                                ],
                            ),
                        ],
                    ),
                    section(
                        className="flex flex-col gap-4",
                        children=[
                            h2("Tabs and menu", className="text-sm font-medium text-zinc-500"),
                            Stack(
                                horizontal=True,
                                justify="between",
                                children=[
                                    Tabs(["Overview", "Activity", "Settings"], tab, on_select=lambda t: set_tab(t)),
                                    Menu(
                                        "Actions",
                                        [
                                            {"label": "Edit", "icon": "edit", "shortcut": "E"},
                                            {"label": "Duplicate", "icon": "copy", "shortcut": "D"},
                                            {"label": "Delete", "icon": "trash", "danger": True},
                                        ],
                                        on_select=lambda l: set_picked(l),
                                        align="end",
                                    ),
                                ],
                            ),
                            Tabs(["Account", "Billing", "Team"], tab2, on_select=lambda t: set_tab2(t), variant="underline"),
                        ],
                    ),
                    Table(
                        [
                            {"key": "name", "label": "Name", "avatar": True},
                            {"key": "role", "label": "Role"},
                            {"key": "status", "label": "Status", "badge": {"Active": "green", "Away": "amber"}},
                            {"key": "commits", "label": "Commits", "align": "right"},
                        ],
                        PEOPLE,
                    ),
                    div(
                        className="grid gap-4 md:grid-cols-2",
                        children=[
                            Alert("Update available", children=p("Version 0.4 brings dialogs and tables.")),
                            Alert("Payment received", tone="success", children=p("Thanks! Your plan is active.")),
                            Alert("Storage almost full", tone="warning", children=p("You have used 92% of 10 GB.")),
                            AsyncView(False, "The server did not answer.", on_retry=lambda: set_toast(True)),
                        ],
                    ),
                    Button("Open dialog", variant="secondary", on_click=lambda: set_asking(True)),
                    Dialog(
                        "Delete project?",
                        description="This removes the project and its 31 tasks. It cannot be undone.",
                        icon="trash",
                        tone="danger",
                        on_close=lambda: set_asking(False),
                        children=Stack(
                            horizontal=True,
                            justify="end",
                            gap="sm",
                            children=[
                                Button("Cancel", variant="secondary", on_click=lambda: set_asking(False)),
                                Button("Delete project", variant="danger", on_click=lambda: set_asking(False)),
                            ],
                        ),
                    )
                    if asking
                    else None,
                    Toast("Your changes were saved.", title="Saved", tone="success", seconds=600,
                          on_close=lambda: set_toast(False))
                    if toast
                    else None,
                ],
            ),
        ],
    )
