# Errors raised while an app runs: tests/browser/errors.html. A page that
# raises is replaced by the Router's error page; a computed value that
# raises is never shown as a wrong value.
from spidder import component, state, Router, div, h1, p, button, input


@component
def Num(id: str):
    # int() raises for an id that isn't a number, so the page fails.
    n = int(id)
    clicks, set_clicks = state(0)
    return div(
        h1(f"Number {n + 1}", className="number"),
        button(f"clicks {clicks}", className="bump", on_click=lambda: set_clicks(clicks + 1)),
        # An error in an event handler is not the page's: the page stays.
        button("raise", className="raise", on_click=lambda: set_clicks(int("x"))),
    )


@component
def Crash():
    # Raises while it is built, outside any live value.
    return h1(str(int("crash")), className="crash")


@component
def Oops(message: str):
    return p(message, className="oops")


@component
def Double(start: str):
    # Outside any page: a value that fails is not written.
    text, set_text = state(start)
    n = int(text)
    return div(
        input(value=text, className="double-input", on_input=lambda t: set_text(t)),
        p(f"double {n * 2}", className="double"),
        # Shown as it is: a wrong value here would show as text.
        p(f"is {n}", className="raw"),
    )


@component
def App():
    return div(
        Double("4"),
        Router({"/n/<id>": Num, "/crash": Crash}, error=Oops),
    )


@component
def Fresh():
    # The value fails the first time it is worked out.
    return Double("x")


@component
def Bare():
    # No error page: a page that fails leaves nothing in its place.
    return div(Router({"/n/<id>": Num}), className="bare")
