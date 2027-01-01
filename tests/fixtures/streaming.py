# stream="text" and stream="jsonl" in a real browser: tests/browser/streaming.html, against
# tests/serve.py's /api/stream, which sends each piece when the test says so.
from spidder import component, state, fetch, post, put, div, input, p, button


@component
def Streaming():
    run, set_run = state("")
    log_id, set_log_id = state("")
    whole, set_whole = state([])

    ask, asking, error, answer = post(f"/api/stream?key=ask{run}", stream="text", then=lambda text: set_whole(whole + [text]))
    log, running, log_error, reload = fetch(f"/api/stream?key={log_id}" if log_id else None, stream="text")
    # Without the fourth name, `then=` still gets the text.
    save, saving, save_error = put(f"/api/stream?key=save{run}", stream="text", then=lambda text: set_whole(whole + [text]))
    refuse, refusing, refused, nothing = post("/api/status?code=422&say=Ask+something&as=detail", stream="text")
    empty, emptying, empty_error, none = post(f"/api/stream?key=empty{run}", stream="text")
    # Fails once before it answers: nothing has been shown, so it is tried again.
    again, trying, again_error, late = post(f"/api/flaky?key=stream{run}&fail=1", stream="text", retries=1)

    # JSON Lines: a list that grows.
    start, importing, import_error, steps = post(f"/api/stream?key=import{run}", stream="jsonl", then=lambda every: set_whole([len(every)]))

    return div(
        input(className="run", on_change=lambda value: set_run(value)),
        input(className="log-id", on_change=lambda value: set_log_id(value)),
        button("ask", className="ask", on_click=lambda: ask({"question": "Why?"})),
        button("stop", className="stop", on_click=ask.cancel),
        # A string from the start: its methods work before the first piece.
        p(repr(answer), className="answer"),
        p(f"{asking} {error} {len(answer.split())}", className="ask-state"),
        p(repr(whole), className="whole"),
        p(repr(log), className="log"),
        p(f"{running} {log_error}", className="log-state"),
        button("reload", className="reload", on_click=reload),
        button("save", className="save", on_click=lambda: save("x")),
        p(f"{saving} {save_error}", className="save-state"),
        button("refuse", className="refuse", on_click=lambda: refuse()),
        p(f"{refusing} {refused} {repr(nothing)}", className="refuse-state"),
        button("empty", className="empty", on_click=lambda: empty()),
        p(f"{emptying} {empty_error} {repr(none)}", className="empty-state"),
        button("again", className="again", on_click=lambda: again()),
        p(f"{trying} {again_error} {repr(late)}", className="again-state"),
        button("import", className="import", on_click=lambda: start()),
        button("stop import", className="stop-import", on_click=start.cancel),
        p(repr(steps), className="steps"),
        p(f"{importing} {import_error} {steps[-1]['done'] if steps else 0}", className="import-state"),
    )
