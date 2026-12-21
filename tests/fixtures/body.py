"""A component body that branches, loops, catches errors, sets a name
again and defines its own functions (tests/browser/body.html)."""

from typing import Callable

from spidder import button, component, div, input, li, p, span, state, ul


@component
def Rename(name: str, on_save: Callable[[str], None]):
    return button("Rename", className="rename", on_click=lambda: on_save(name.upper()))


@component
def Todos():
    todos, set_todos = state(
        [
            {"text": "milk", "done": False},
            {"text": "eggs", "done": True},
            {"text": "tea", "done": False},
        ]
    )
    text, set_text = state("")
    hide_done, set_hide_done = state(False)
    owner, set_owner = state("ada")

    # A name set again under `if`: the view reads the latest.
    shown = todos
    if hide_done:
        shown = [t for t in todos if not t["done"]]

    # A loop that counts, and one that fills a dict of its own.
    left = 0
    for t in todos:
        if not t["done"]:
            left += 1
    groups = {}
    for t in todos:
        groups.setdefault("done" if t["done"] else "open", []).append(t["text"])

    # `try` around what was typed.
    try:
        wanted = int(text)
    except ValueError:
        wanted = 0

    total = len(todos)
    total += wanted

    first, *rest = [t["text"] for t in todos]

    match left:
        case 0:
            mood = "all done"
        case 1:
            mood = "one to go"
        case _:
            mood = f"{left} to go"

    label = lambda n: f"{n} left"

    def add():
        if not text.strip():
            return
        set_todos(todos + [{"text": text.strip(), "done": False}])
        set_text("")

    def toggle(i):
        items = list(todos)
        items[i] = {**items[i], "done": not items[i]["done"]}
        set_todos(items)

    def typed(value):
        set_text(value.lower())

    save = lambda name: set_owner(name)

    return div(
        input(className="text", value=text, on_input=typed),
        button("Add", className="add", on_click=add),
        button("Hide done", className="hide", on_click=lambda: set_hide_done(not hide_done)),
        button("Toggle first", className="toggle", on_click=lambda: toggle(0)),
        Rename(owner, on_save=save),
        p(label(left), className="left"),
        p(mood, className="mood"),
        p(f"total {total}", className="total"),
        p(f"first {first}, then {len(rest)}", className="first"),
        p(", ".join(groups.get("open", [])), className="open"),
        span(owner, className="owner"),
        ul([li(t["text"], className="row") for t in shown]),
    )
