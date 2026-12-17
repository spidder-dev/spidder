from spidder import component, state, div, button, p, input

# Shared state, made when the file loads.
cart, set_cart = state([])


@component
def Row(name: str):
    on, set_on = state(False)
    return button(f"{name}: {'on' if on else 'off'}", className="row", on_click=lambda: set_on(not on))


@component
def App():
    count, set_count = state(0)
    text, set_text = state("")
    start, set_start = state(5)
    return div(
        button(f"Count: {count}", id="add", on_click=lambda: set_count(count + 1)),
        input(id="name", value=text, on_input=set_text),
        button(f"Start: {start}", id="start", on_click=lambda: set_start(start + 1)),
        button(f"Cart: {len(cart)}", id="cart", on_click=lambda: set_cart(cart + ["x"])),
        Row("a"),
        Row("b"),
        p("v1", id="version"),
    )
