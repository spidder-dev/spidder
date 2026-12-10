# spidder.ui in a real browser: tests/browser/library.html.
from spidder import component, state, div, p
from spidder.ui import Alert, Badge, Button, Card, Checkbox, Select, Stack, Switch, Tabs, TextField


@component
def Library():
    name, set_name = state("Ada")
    agree, set_agree = state(False)
    on, set_on = state(False)
    size, set_size = state("M")
    tab, set_tab = state("One")
    clicks, set_clicks = state(0)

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
        ],
    )
