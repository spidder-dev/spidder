# Addresses that can't be made, in a real browser: tests/browser/refused.html.
from spidder import button, component, delete, div, fetch, p, post, state


def item_url(id: str) -> str:
    if id in ("", ".", ".."):
        raise ValueError(f"{id!r} can't be part of an address")
    return "/api/echo?value=" + id


@component
def Refused():
    id, set_id = state("")
    shown, set_shown = state("before")
    data, loading, error, reload = fetch(item_url(id))
    number, number_loading, number_error = fetch(f"/api/echo?value={int(id or '1')}")
    send, sending, send_error, sent = post(item_url(id), then=lambda: set_shown("then ran"), optimistic=lambda body: set_shown("sent"))
    # Not a ValueError: a mistake in the app, which is raised as before.
    broken, breaking, broken_error = delete("/api/echo?value=" + {"a": "b"}[id])

    return div(
        [button(value or "none", className="pick", on_click=lambda: set_id(value), key=value) for value in ["", "..", "one", "two"]],
        button("again", className="again", on_click=reload),
        button("send", className="send", on_click=lambda: send({"a": 1})),
        button("broken", className="broken", on_click=lambda: broken()),
        p(f"{data and data['value']}|{loading}|{error}", className="got"),
        p(f"{number_error}", className="number"),
        p(f"{sending}|{send_error}|{shown}|{sent and sent['value']}", className="sent"),
        p(f"{breaking}|{broken_error}", className="broke"),
    )
