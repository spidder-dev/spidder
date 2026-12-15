# An address typed by a user goes into a link and into navigate(). A
# `javascript:` one would run code when followed: the link leaves it off,
# and navigate() refuses it. tests/browser/addresses.html drives this. A
# textarea, because an input drops the line breaks an attack can hide in.
from spidder import component, state, navigate, div, textarea, a, button


@component
def App():
    address, set_address = state("/people")
    return div(
        textarea(className="box", value=address, on_input=lambda text: set_address(text)),
        a("the link", className="link", href=address),
        button("go", className="go", on_click=lambda: navigate(address)),
    )
