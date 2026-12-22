# File uploads in a real browser, against tests/serve.py: tests/browser/uploads.html.
# The page picks files with DataTransfer, as a person would with the picker.
from spidder import component, state, post, put, preview, div, input, img, p, button, ul, li, span


@component
def Uploads():
    files, set_files = state([])
    picked = files[0] if files else None
    big = files[-1] if files else None

    send, sending, error, answer = post("/api/upload")
    # A fifth name: how much of the body has gone, 0 to 100.
    slow, slow_sending, slow_error, slow_answer, progress = post("/api/upload?delay=300")
    raw, raw_sending, raw_error, raw_answer = put("/api/upload")
    fail, failing, fail_error, fail_answer, fail_progress = post("/api/status?code=500")
    # No body, so the browser reports no progress: it still ends at 100.
    ping, pinging, ping_error, ping_answer, ping_progress = post("/api/upload")
    # Cancelled before the answer: by XMLHttpRequest (progress) and by fetch.
    done, set_done = state(0)
    long, longing, long_error, long_answer, long_progress = post(
        "/api/upload?delay=1500", then=lambda answer: set_done(done + 1))
    quick, quicking, quick_error = post("/api/upload?delay=1500")
    over, set_over = state(False)
    drops, set_drops = state(0)

    return div(
        className="uploads",
        children=[
            input(type="file", className="pick", multiple=True, accept="image/*,text/plain",
                  on_change=lambda chosen: set_files(chosen)),
            p(f"{len(files)} files", className="count"),
            ul([li(f"{f['name']} {f['size']} {f['type']}", key=f["name"]) for f in files], className="list"),
            p(str(picked) if picked else "-", className="repr"),
            p(", ".join(sorted(picked.keys())) if picked else "-", className="keys"),
            p("big" if big and big["size"] > 1_000_000 else "small", className="size"),
            img(src=preview(picked), alt="", className="thumb") if picked else None,
            img(src=preview(picked), alt="", className="always"),
            button("send", className="send", on_click=lambda: send(
                {"title": "Hi", "public": True, "count": 3, "nothing": None, "photo": picked, "all": files})),
            button("copy", className="copy", on_click=lambda: send({"photo": {**picked, "note": "x"}})),
            button("json", className="json", on_click=lambda: send({"title": "Hi"})),
            p(str(answer) if answer else "-", className="answer"),
            p("sending" if sending else "idle", className="sending"),
            button("raw", className="raw", on_click=lambda: raw(picked)),
            p(str(raw_answer) if raw_answer else "-", className="raw-answer"),
            button("slow", className="slow", on_click=lambda: slow({"big": big})),
            p(str(progress), className="progress"),
            p("sending" if slow_sending else "idle", className="slow-sending"),
            p(str(slow_answer["parts"][0]["size"]) if slow_answer else "-", className="slow-answer"),
            button("fail", className="fail", on_click=lambda: fail({"photo": picked})),
            p(fail_error if fail_error else "-", className="fail-error"),
            p(str(fail_progress), className="fail-progress"),
            button("ping", className="ping", on_click=lambda: ping()),
            p(str(ping_answer) if ping_answer else "-", className="ping-answer"),
            p(str(ping_progress), className="ping-progress"),
            button("long", className="long", on_click=lambda: long({"big": big})),
            button("cancel", className="cancel", on_click=long.cancel),
            p(f"{longing} {long_error} {long_progress} {long_answer['parts'][0]['size'] if long_answer else None} {done}",
              className="long-state"),
            button("quick", className="quick", on_click=lambda: quick({"title": "Hi"})),
            button("stop", className="stop", on_click=lambda: (quick.cancel(), set_drops(drops + 100))),
            p(f"{quicking} {quick_error}", className="quick-state"),
            div(
                span("drop", className="inner"),
                className="zone",
                on_drop=lambda dropped: (set_files(dropped), set_over(False)),
                on_dragenter=lambda: set_over(True),
                on_dragleave=lambda: set_over(False),
            ),
            p("over" if over else "out", className="over"),
            div("count", className="counter", on_drop=lambda: set_drops(drops + 1)),
            p(str(drops), className="drops"),
        ],
    )
