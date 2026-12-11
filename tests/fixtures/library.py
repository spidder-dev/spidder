# spidder.ui in a real browser: tests/browser/library.html.
from spidder import component, state, div, p, button, input
from spidder.ui import (
    Alert, AsyncView, Avatar, Badge, Button, Card, Checkbox, Dialog, Icon, Menu, Progress, Select, Skeleton, Spinner, Stack, Switch, Table, Tabs,
    TextField, Toast,
)

PEOPLE = [
    {"id": 1, "name": "Grace", "age": 45},
    {"id": 2, "name": "Ada", "age": 36},
    {"id": 3, "name": "Linus", "age": 36},
]


@component
def Library():
    name, set_name = state("Ada")
    agree, set_agree = state(False)
    on, set_on = state(False)
    size, set_size = state("M")
    tab, set_tab = state("One")
    toast, set_toast = state(True)
    closed, set_closed = state(0)
    phase, set_phase = state("loading")
    clicks, set_clicks = state(0)
    retries, set_retries = state(0)
    asking, set_asking = state(False)
    closes, set_closes = state(0)
    picked, set_picked = state("")
    people, set_people = state(PEOPLE)

    return div(
        className="library",
        children=[
            TextField(name, on_input=lambda v: set_name(v), label="Name", hint="Your name"),
            p(f"name={name}", className="out-name"),
            Checkbox(agree, on_change=lambda c: set_agree(c), label="Agree"),
            p(f"agree={agree}", className="out-agree"),
            Switch(on, on_change=lambda c: set_on(c), label="Power"),
            p(f"on={on}", className="out-on"),
            Select(size, ["S", "M", "L"], on_change=lambda s: set_size(s), label="Size"),
            p(f"size={size}", className="out-size"),
            Tabs(["One", "Two"], tab, on_select=lambda t: set_tab(t)),
            p("first panel", className="panel-one") if tab == "One" else p("second panel", className="panel-two"),
            Stack(
                horizontal=True,
                children=[
                    Button("Primary", on_click=lambda: set_clicks(clicks + 1)),
                    Button("Danger", variant="danger", size="sm"),
                    Button("Off", disabled=True, on_click=lambda: set_clicks(clicks + 100)),
                ],
            ),
            p(f"clicks={clicks}", className="out-clicks"),
            Card("Title", description="Desc", children=Badge("new", tone="green")),
            Alert("Heads up", tone="warning", children=p("Careful.")),
            Spinner("Working"),
            Toast(
                "Saved",
                on_close=lambda: (set_toast(False), set_closed(closed + 1)),
                seconds=0.2,
                tone="success",
            )
            if toast
            else None,
            p(f"closed={closed}", className="out-closed"),
            button("toast again", className="toast-again", on_click=lambda: set_toast(True)),
            AsyncView(
                phase == "loading",
                "Server said no" if phase == "error" else None,
                children=p("the content", className="async-content"),
                label="Fetching",
            ),
            button("fail", className="async-fail", on_click=lambda: set_phase("error")),
            button("done", className="async-done", on_click=lambda: set_phase("done")),
            # With `on_retry`, the error shows a Retry button.
            div(
                className="retry-box",
                children=[
                    AsyncView(False, "Offline", on_retry=lambda: set_retries(retries + 1)),
                ],
            ),
            p(f"retries={retries}", className="out-retries"),
            Icon("check"),
            Button("Saving", loading=True, on_click=lambda: set_clicks(clicks + 1000)),
            # Dialog
            button("open dialog", className="open-dialog", on_click=lambda: set_asking(True)),
            Dialog(
                "Delete project?",
                on_close=lambda: (set_asking(False), set_closes(closes + 1)),
                description="This cannot be undone.",
                icon="trash",
                tone="danger",
                className="max-w-lg",
                children=[input(className="dialog-input"), button("inside", className="dialog-inside")],
            )
            if asking
            else None,
            p(f"closes={closes}", className="out-closes"),
            # Menu
            Menu(
                "Actions",
                [
                    {"label": "Edit", "icon": "edit", "shortcut": "E"},
                    {"label": "Copy"},
                    {"label": "Delete", "danger": True},
                ],
                on_select=lambda label: set_picked(label),
            ),
            p(f"picked={picked}", className="out-picked"),
            # Table
            div(
                className="table-box",
                children=[
                    Table(
                        [
                            {"key": "name", "label": "Name"},
                            {"key": "age", "label": "Age", "align": "right"},
                            {"key": "id", "label": "ID", "sortable": False},
                        ],
                        people,
                        empty="No people",
                    ),
                ],
            ),
            button("clear people", className="clear-people", on_click=lambda: set_people([])),
            # Loading and progress
            div(
                className="extras",
                children=[
                    Spinner("Thinking", variant="dots"),
                    Skeleton("60%"),
                    Skeleton("2rem", "2rem", round=True),
                    Progress(42.4, label="Upload"),
                    Progress(150),
                    Button("Upgrade", variant="beam"),
                    Card("Pro", highlight=True),
                    Card("Plain"),
                ],
            ),
            # className= on top of the components' own classes
            div(
                className="custom",
                children=[
                    Button("Custom", className="bg-emerald-600 rounded-full px-8"),
                    TextField("", on_input=lambda v: set_name(v), label="Custom field", className="h-12 ring-amber-400"),
                    Card("Custom card", className="p-10 bg-zinc-50"),
                    Badge("custom", tone="green", className="text-sm"),
                    AsyncView(True, className="custom-async"),
                ],
            ),
            # Avatars, and a Table with avatar and badge columns
            div(
                className="avatars",
                children=[Avatar("Ada Lovelace"), Avatar("Ada Lovelace", size="sm"), Avatar("Grace Hopper"), Avatar("x")],
            ),
            div(
                className="rich-table",
                children=[
                    Table(
                        [
                            {"key": "name", "label": "Name", "avatar": True},
                            {"key": "status", "label": "Status", "badge": {"Active": "green", "Away": "amber"}},
                        ],
                        [
                            {"name": "Ada Lovelace", "status": "Active"},
                            {"name": "Grace Hopper", "status": "Away"},
                            {"name": "Linus Torvalds", "status": "Gone"},
                        ],
                    ),
                ],
            ),
        ],
    )
