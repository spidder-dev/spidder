"""`style=` as a dict, for tests/browser/styles.html."""

from spidder import button, circle, component, div, input, p, span, state, svg, ul, li

BASE = {"padding": 16, "border_radius": 8}


def box(color: str) -> dict:
    return {"background_color": color, "width": 120}


def joined(look: dict, more: dict) -> dict:
    return look | more


@component
def Card(text: str, look: dict, plain="color: green"):
    return div(p(text, className="card-text", style=look), p("Plain", className="card-plain", style=plain), className="card")


@component
def Styles():
    big, set_big = state(False)
    color, set_color = state("red")
    look, set_look = state({"color": "purple"})
    count, set_count = state(0)
    dark = "navy" if big else "teal"

    return div(
        p("Constant", className="constant", style={"color": "red", "font-size": 20, "fontWeight": 700, "opacity": 0.5, "margin_top": None}),
        p("Empty", className="empty", style={"color": None, "margin": ""}),
        p("Text", className="text", style="color: blue; margin: 0 2px"),
        p("Changing", className="changing", style={"color": color, "font_size": 32 if big else 16, "line_height": 2 if big else 1.5}),
        p("Local", className="local", style={"color": dark}),
        p("Spread", className="spread", style={**BASE, "padding": 24}),
        p("Named", className="named", style=BASE),
        p("Joined", className="joined", style=BASE | {"padding": 24}),
        p("Joined", className="joined-props", style=joined({"color": "red", "padding": 4}, {"color": "green"})),
        p("Helper", className="helper", style=box(color)),
        p("Either", className="either", style={"color": "red"} if big else "color: blue"),
        p("Off", className="off", style={"color": "red"} if big else None),
        p("State", className="whole", style=look),
        p("Variable", className="variable", style={"--gap": 4, "--Tone": color, "margin": "calc(var(--gap) * 1px)"}),
        p("Important", className="important", style={"color": f"{color} !important"}),
        p("Quotes", className="quotes", style={"font_family": '"Courier New", monospace', "background": "url(data:image/gif;base64,R0lGODlhAQABAAAAACw=)"}),
        svg(circle(r=5, className="dot", style={"fill": color, "stroke_width": 3}), circle(className="ring", style={"r": 7, "cx": 9}), className="chart"),
        ul([li(size, key=size, style={"font_size": size, "color": color}) for size in [10, 20]], className="sizes"),
        Card("Card", look={"color": color, "padding": 4}),
        span(count, className="count", style={"color": "black"}),
        input(value=color, className="typed", on_change=set_color),
        button("Big", className="big", on_click=lambda: set_big(not big)),
        button("Look", className="look", on_click=lambda: set_look({"color": "orange", "padding": count + 2})),
        button("Count", className="add", on_click=lambda: set_count(count + 1)),
    )
