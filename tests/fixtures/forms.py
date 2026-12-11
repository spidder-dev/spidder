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
            input(type="number", className="qty", value=qty, on_input=lambda n: set_qty(n)),
            p(f"qty {qty}", className="qty-out"),
            # The else branch runs too: Escape is recorded as "esc".
            input(
                className="keys",
                on_keydown=lambda key: set_last_key(key) if key != "Escape" else set_last_key("esc"),
            ),
            p(f"key {last_key}", className="key-out"),
            button("reset", className="reset", on_click=lambda: (set_text(""), set_size("l"), set_agree(False))),
        ],
    )
