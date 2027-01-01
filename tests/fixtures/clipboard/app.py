# clipboard(): a command with a Copy button, a row with its own, and a child
# that is given the function. tests/clipboard.mjs opens it in a browser.
from typing import Any, Callable

from spidder import button, clipboard, component, div, input, p, state


@component
def Row(word: str):
    copy, copied, error = clipboard()
    return button("Copied!" if copied else word, on_click=lambda: copy(word), id=word)


@component
def CopyNumber(copy: Callable[[Any], None]):
    return button("Copy a number", on_click=lambda: copy(1234.5), id="number")


@component
def App():
    shown, set_shown = state(True)
    command, set_command = state("pip install spidder")
    copy, copied, error = clipboard()

    def copy_and_hide():
        copy("gone")
        set_shown(False)

    return div(
        input(value=command, on_input=set_command, id="command"),
        button("Copied!" if copied else "Copy", on_click=lambda: copy(command), id="copy"),
        p(error or "fine", id="error"),
        CopyNumber(copy=copy),
        [Row(word, key=word) for word in ["tea", "milk"]] if shown else None,
        button("Hide", on_click=copy_and_hide, id="hide"),
        input(id="paste"),
    )
