# unique_id() and focus() in a real browser: tests/browser/ids.html.
from spidder import component, state, unique_id, focus, on_mount, div, input, span, button

NAMES = ["One", "Two", "Three"]


@component
def Field(name: str, error: str = ""):
    field = unique_id("field")
    plain = unique_id()
    # An id made from it, as a computed value.
    error_id = f"{field}-error"
    return div(
        className="field",
        children=[
            input(id=field, aria_label=name, aria_describedby=error_id, className="box"),
            span(error, id=error_id, className="error"),
            span(plain, className="plain"),
        ],
    )


@component
def Row():
    row = unique_id("row")
    selected, set_selected = state(0)
    return div(
        role="tablist",
        className="row",
        children=[
            button(
                name,
                key=name,
                id=f"{row}-{i}",
                tabindex="0" if i == selected else "-1",
                # Focus first, then the setter: focus waits for the page.
                on_keydown=lambda key: (focus(f"{row}-{(i + 1) % 3}"), set_selected((i + 1) % 3))
                if key == "ArrowRight"
                else (set_selected((i + 2) % 3), focus(f"{row}-{(i + 2) % 3}"))
                if key == "ArrowLeft"
                else None,
                className="tab",
            )
            for i, name in enumerate(NAMES)
        ],
    )


@component
def Reveal():
    panel = unique_id("panel")
    open, set_open = state(False)
    return div(
        className="reveal",
        children=[
            # The input appears in the same handler that focuses it.
            button("Before", on_click=lambda: (focus(f"{panel}-input"), set_open(True)), className="before"),
            button("After", on_click=lambda: (set_open(True), focus(f"{panel}-input")), className="after"),
            button("Close", on_click=lambda: set_open(False), className="close"),
            button("Nowhere", on_click=lambda: focus("no-such-id"), className="nowhere"),
            input(id=f"{panel}-input", aria_label="Revealed", className="revealed") if open else None,
        ],
    )


@component
def Mounted():
    box = unique_id("mounted")
    on_mount(lambda: focus(box))
    return input(id=box, aria_label="Mounted", className="mounted")


@component
def Ids(show_mounted: bool = False):
    return div(
        children=[
            Field("Name", error="Name is required"),
            Field("Email", error="Not an email"),
            Row(),
            Reveal(),
            Mounted() if show_mounted else None,
        ]
    )
