"""A settings page built only from spidder.ui, with no classes of its own."""

from spidder import component, state, div, h1, p
from spidder.ui import Badge, Button, Card, Checkbox, Select, Stack, Switch, Tabs, TextField, Toast


@component
def Gallery():
    tab, set_tab = state("Profile")
    name, set_name = state("Ada")
    email, set_email = state("")
    newsletter, set_newsletter = state(True)
    alerts, set_alerts = state(False)
    theme, set_theme = state("System")
    saved, set_saved = state(False)
    toast, set_toast = state(False)

    return div(
        className="mx-auto mt-12 flex max-w-lg flex-col gap-6 px-4",
        children=[
            Stack(
                horizontal=True,
                children=[
                    h1("Settings", className="text-2xl font-bold"),
                    Badge("saved" if saved else "unsaved", tone="green" if saved else "amber"),
                ],
            ),
            Tabs(["Profile", "Notifications"], tab, on_select=lambda t: set_tab(t)),
            Card(
                "Profile",
                description="How others see you.",
                children=Stack(
                    children=[
                        TextField(name, on_input=lambda v: (set_name(v), set_saved(False)), label="Name"),
                        TextField(
                            email,
                            on_input=lambda v: (set_email(v), set_saved(False)),
                            label="Email",
                            placeholder="you@example.com",
                            type="email",
                            hint="Only used for sign-in.",
                        ),
                        Select(theme, ["System", "Light", "Dark"], on_change=lambda t: set_theme(t), label="Theme"),
                    ],
                ),
            )
            if tab == "Profile"
            else Card(
                "Notifications",
                children=Stack(
                    children=[
                        Checkbox(newsletter, on_change=lambda c: set_newsletter(c), label="Monthly newsletter"),
                        Stack(
                            horizontal=True,
                            children=[Switch(alerts, on_change=lambda c: set_alerts(c), label="Alerts"), p("Security alerts")],
                        ),
                    ],
                ),
            ),
            # Closes itself after three seconds.
            Toast(f"Saved, {name}.", on_close=lambda: set_toast(False), tone="success") if toast else None,
            Stack(
                horizontal=True,
                gap="sm",
                children=[
                    Button("Save", on_click=lambda: (set_saved(True), set_toast(True))),
                    Button("Reset", variant="secondary", on_click=lambda: (set_name("Ada"), set_email(""), set_saved(False))),
                    Button("Delete account", variant="danger", size="sm", disabled=True),
                ],
            ),
        ],
    )
