# JavaScript called from Python: tests/browser/scripted.html. The functions
# are in js/widgets.js, which imports js/draw.js.
from spidder import button, component, div, js, on_mount, p, state


@js("./js/widgets.js", name="drawBars")
def draw_bars(element, values: list): ...


@js("./js/widgets.js", name="default")
def shout(text: str) -> str: ...


@js("./js/widgets.js", name="recordClick")
def record_click(count: int): ...


@js("./js/widgets.js")
def started(): ...


@js("./js/widgets.js")
def later(report): ...


@js("./js/widgets.js")
def note(text: str): ...


@js("./js/widgets.js", name="Tally")
def make_tally(count: int) -> dict: ...


@js("./js/widgets.js")
def describe(tally: dict) -> str: ...


def noted(text):
    note(text)
    return text


@component
def Scripted():
    values, set_values = state([1, 2])
    shown, set_shown = state(True)
    name, set_name = state("ada")
    message, set_message = state("waiting")
    on_mount(lambda: started())
    return div(
        div(className="bars", use=lambda el: draw_bars(el, values)) if shown else None,
        p(shout(name), className="shout"),
        p(noted(message), className="message"),
        p(describe(make_tally(len(values))), className="tally"),
        button("More", className="more", on_click=lambda: set_values(values + [3])),
        button("Hide", className="hide", on_click=lambda: set_shown(False)),
        button("Rename", className="rename", on_click=lambda: set_name("grace")),
        button("Click", className="click", on_click=lambda: record_click(len(values))),
        button("Ask", className="ask", on_click=lambda: later(set_message)),
    )
