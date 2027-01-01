"""What editors and type checkers say about spidder's own functions.

    pyright -p tests/types
    mypy --config-file tests/types/mypy.ini tests/types/uses.py

Nothing here is run or compiled. The first half is right code, which both must
accept. Each line of the second half is wrong, and is marked with the comment
that quiets it: both checkers complain about a comment that quiets nothing, so
a mistake they stop seeing fails here too.
"""

from typing import Any, Callable, Optional

from spidder import Router, button, clipboard, component, delete, div, download, fetch, p, post, put, read_text, saved_state, state


@component
def Row(one: dict[str, Any], tone: str = "plain", on_gone: Callable[[], None] = lambda: None) -> Any:
    remove, removing, error = delete(f"/api/rows/{one['id']}", then=on_gone)
    return p(one["name"], button("Remove", on_click=remove, disabled=removing), error)


@component
def App() -> Any:
    # Three names, or the optional ones as well.
    rows, loading, error = fetch("/api/rows")
    more, more_loading, more_error, reload = fetch("/api/more", retries=2)
    add, adding, add_error = post("/api/rows", then=reload)
    save, saving, save_error, saved = put("/api/rows/1")
    send, sending, send_error, answer, progress = post("/api/photo")
    log, running, log_error = fetch("/api/log", stream="text")
    ask, asking, ask_error, said = post("/api/chat", stream="text")
    begin, importing, import_error, steps = put("/api/import", stream="jsonl")
    get, getting, get_error, got = download("/api/rows.csv")
    text, reading, read_error = read_text(None)
    count, set_count = state(0)
    draft, set_draft = saved_state("draft", "")
    copy, copied, copy_error = clipboard()
    return div(
        # `key=` is spidder's, and every component takes it.
        [Row(one, key=one["id"]) for one in rows or []],
        [Row(one, tone="loud", on_gone=reload, key=i) for i, one in enumerate(more or [])],
        Row({"id": 1, "name": "Ada"}),
        button("Add", on_click=lambda: add({"name": "Ada"})),
        button("Stop", on_click=send.cancel),
        button("Copied!" if copied else "Copy", copy_error, on_click=lambda: copy(draft)),
        Router({"/": App}),
    )


def what_they_give() -> tuple[bool, Optional[str], Callable[[], None]]:
    rows, loading, error, reload = fetch("/api/rows")
    return loading, error, reload


Row()  # type: ignore
Row({"id": 1}, tnoe="loud")  # type: ignore
Row({"id": 1}, tone=3)  # type: ignore
