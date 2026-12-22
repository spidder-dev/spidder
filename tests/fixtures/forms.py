# Event values and forms in a real browser: tests/browser/forms.html.
from spidder import component, state, div, form, input, button, ul, li, p, select, option


@component
def Forms():
    text, set_text = state("")
    todos, set_todos = state([])
    agree, set_agree = state(False)
    size, set_size = state("m")
    qty, set_qty = state(1)
    last_key, set_last_key = state("")
    level, set_level = state(250)
    country, set_country = state("")

    return div(
        className="forms",
        children=[
            # Enter in the field submits the form; the page must not reload.
            form(
                className="add-form",
                on_submit=lambda: (set_todos(todos + [text]), set_text("")) if text else None,
                children=[
                    input(className="text", value=text, on_input=lambda t: set_text(t), placeholder="New"),
                    button("Add", type="submit", className="add"),
                ],
            ),
            p(f"typed: {text}", className="typed"),
            ul([li(t) for t in todos], className="todos"),
            input(type="checkbox", className="agree", checked=agree, on_change=set_agree),
            p("agreed" if agree else "not agreed", className="agreed"),
            select(
                className="size",
                value=size,
                on_change=set_size,  # a setter gets the value directly
                children=[option("S", value="s"), option("M", value="m"), option("L", value="l")],
            ),
            p(f"size {size}", className="size-out"),
            # Options from a comprehension, one with value="": it must keep
            # that value, so the select starts on it (#233).
            select(
                className="country",
                value=country,
                on_change=set_country,
                children=[option("Pick one" if c == "" else c, value=c, key=c) for c in ["", "India", "Japan"]],
            ),
            p(f"country {country}", className="country-out"),
            input(type="number", className="qty", value=qty, on_input=lambda n: set_qty(n)),
            p(f"qty {qty}", className="qty-out"),
            # The else branch runs too: Escape is recorded as "esc".
            input(
                className="keys",
                on_keydown=lambda key: set_last_key(key) if key != "Escape" else set_last_key("esc"),
            ),
            p(f"key {last_key}", className="key-out"),
            # A custom widget: Enter and Space do nothing more than its handler.
            div(tabindex="0", className="widget", on_keydown=lambda key: set_last_key(key)),
            # `value` before the bounds, as people write it: it must not be
            # clamped to the default 0..100 before they are set.
            input(type="range", className="level", value=level, min=100, max=500, step=50, on_input=set_level),
            input(type="range", className="fixed", value=300, min=200, max=400),
            button("reset", className="reset", on_click=lambda: (set_text(""), set_size("l"), set_agree(False))),
        ],
    )
