# Shared state in a real browser: tests/browser/shared.html. One cart, made
# in parts/store.py, read and set by components on different pages.
from parts.store import cart, set_cart, set_user, user
from spidder import Router, a, button, component, div, h1, nav, p, span, state


@component
def Badge():
    return span(f"{len(cart)} in cart", className="badge")


@component
def Count():
    return span(str(len(cart)), className="count")


@component
def Product(name: str):
    return button(f"Add {name}", className=f"add-{name}", on_click=lambda: set_cart(cart + [name]))


@component
def Shop():
    return div(h1("Shop", className="shop"), Product("tea"), Product("cake"))


@component
def Checkout():
    return div(
        h1("Checkout", className="checkout"),
        p(", ".join(cart) if cart else "empty", className="items"),
        button("Clear", className="clear", on_click=lambda: set_cart([])),
    )


@component
def Account():
    # Its own `user` hides the shared one, as a local name does in Python.
    user, set_user = state("guest")
    return p(f"local {user}", className="local")


@component
def App():
    shown, set_shown = state(True)
    return div(
        nav(a("Shop", href="/", className="to-shop"), a("Checkout", href="/checkout", className="to-checkout"), Badge()),
        p(f"Hi {user}" if user else "Not logged in", className="who"),
        button("Log in", className="login", on_click=lambda: set_user("ada")),
        button("Toggle", className="toggle", on_click=lambda: set_shown(not shown)),
        Count() if shown else None,
        Account(),
        Router({"/": Shop, "/checkout": Checkout}),
    )
