# saved_state(): values the browser keeps between visits.
# tests/saved-state.mjs opens it in a browser.
from spidder import button, component, div, input, p, post, saved_state, state
from store import cart, set_cart


@component
def Name():
    # The same name as in App: one value.
    name, set_name = saved_state("name", "")
    return p(f"Hello {name}" if name else "Hello", id="greeting")


@component
def App():
    name, set_name = saved_state("name", "")
    prefs, set_prefs = saved_state("prefs", {"size": 1, "tags": []})
    user, set_user = saved_state("user", None)
    count, set_count = state(0)
    add, adding, error = post("/refused", optimistic=lambda item: set_cart(cart + [item]))
    return div(
        input(id="name", value=name, on_input=set_name),
        Name(),
        p(", ".join(cart) or "empty", id="cart"),
        p(f"{prefs['size']} {len(prefs['tags'])}", id="prefs"),
        p("nobody" if user is None else user["name"], id="user"),
        p(str(count), id="count"),
        p(error or "", id="error"),
        button("Add", id="add", on_click=lambda: set_cart(cart + ["tea"])),
        button("Refused", id="refused", on_click=lambda: add("milk")),
        button("Size", id="size", on_click=lambda: set_prefs({**prefs, "size": prefs["size"] + 1, "tags": ["a"]})),
        button("Sign in", id="sign-in", on_click=lambda: set_user({"name": "Ada"})),
        button("Sign out", id="sign-out", on_click=lambda: set_user(None)),
        button("Count", id="add-count", on_click=lambda: set_count(count + 1)),
        button("Set", id="set", on_click=lambda: set_cart([{"a", "b"}])),
    )
