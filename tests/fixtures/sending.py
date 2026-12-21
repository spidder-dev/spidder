# post, put, patch and delete in a real browser, against tests/serve.py:
# tests/browser/sending.html. `token` comes from the page, as a live prop.
from typing import Callable

from spidder import component, state, fetch, post, put, patch, delete, div, form, input, button, ul, li, span, p


@component
def TodoRow(todo: dict, on_changed: Callable[[], None]):
    # Each row sends to its own URL, read when the button is clicked.
    remove, removing, remove_error = delete(f"/api/todos/{todo['id']}", then=on_changed)
    toggle, toggling, toggle_error = patch(f"/api/todos/{todo['id']}", then=on_changed)
    return li(
        className="todo",
        children=[
            span(todo["text"], className="text"),
            span("done" if todo["done"] else "open", className="state"),
            button("toggle", className="toggle", on_click=lambda: toggle({"done": not todo["done"]})),
            button("x", className="remove", disabled=removing, on_click=remove),
        ],
    )


@component
def Sending(token: str):
    todos, loading, error, reload = fetch("/api/todos")
    text, set_text = state("")
    last, set_last = state("")
    answer, set_answer = state(None)

    create, creating, create_error, created = post(
        "/api/todos?delay=150", then=lambda item: (set_text(""), reload())
    )
    inspect_put, putting, put_error, put_answer = put(
        "/api/inspect", headers={"Authorization": f"Bearer {token}", "X-Test": "yes"}, credentials="include"
    )
    note, noting, note_error, noted = post("/api/inspect")
    record, recording, record_error = post("/api/inspect", then=lambda answer: set_last(answer["body"]))
    fail, failing, fail_error = post("/api/status?code=500", then=lambda: set_last("then ran"))
    slow, slow_pending, slow_error = post("/api/echo?delay=300&value=slow")
    # A setter as `then=`: it gets the server's answer.
    echo, echoing, echo_error = post("/api/echo?value=hi", then=set_answer)
    # What the server said comes after the status.
    detail, detail_loading, detail_error, detail_reload = fetch("/api/status?code=413&as=detail&say=Pictures%20can%20be%20up%20to%205%20MB.")
    listed, listed_loading, listed_error, listed_reload = fetch("/api/status?code=422&as=list&say=value%20is%20not%20a%20valid%20email%20address")
    plain, plain_loading, plain_error, plain_reload = fetch("/api/status?code=409&say=That%20name%20is%20taken.")
    page, page_loading, page_error, page_reload = fetch("/api/status?code=502&as=html&say=Bad%20Gateway%20from%20nginx")
    repeated, repeated_loading, repeated_error, repeated_reload = fetch("/api/status?code=404&as=detail&say=Not%20Found")
    # A header that reads `token`: a new token fetches again.
    who, who_loading, who_error = fetch("/api/inspect", headers={"Authorization": f"Bearer {token}"})
    # A `def` as `then=` and `optimistic=`.
    heard, set_heard = state("-")
    ping_note, set_ping_note = state("-")

    def heard_back(reply):
        set_heard(reply["value"])

    def pinged():
        set_ping_note("pinged")

    def showing(body):
        set_ping_note(f"showing {body['n']}")

    hear, hearing, hear_error = post("/api/echo?value=from-def", then=heard_back)
    ping, pinging, ping_error = post("/api/echo?delay=300&value=x", then=pinged, optimistic=showing)

    return div(
        className="sending",
        children=[
            form(
                className="add",
                on_submit=lambda: create({"text": text}),
                children=[
                    input(className="text", value=text, on_input=lambda t: set_text(t)),
                    button("Add", type="submit", className="add-button", disabled=creating),
                ],
            ),
            p("saving" if creating else "idle", className="creating"),
            p(f"created {created['id']}" if created else "created -", className="created"),
            ul([TodoRow(t, key=t["id"], on_changed=reload) for t in todos], className="todos") if todos else p("none", className="none"),
            button("put", className="put", on_click=lambda: inspect_put({"x": 1})),
            p(
                f"{put_answer['method']}|{put_answer['authorization']}|{put_answer['x_test']}|{put_answer['content_type']}|{put_answer['body']}"
                if put_answer
                else "-",
                className="put-answer",
            ),
            button("text", className="note", on_click=lambda: note("plain words")),
            p(f"{noted['content_type']}|{noted['body']}" if noted else "-", className="noted"),
            button("record", className="record", on_click=lambda: record({"a": 1})),
            p(last, className="last"),
            button("echo", className="echo", on_click=lambda: echo()),
            p(answer["value"] if answer else "-", className="answer"),
            button("fail", className="fail", on_click=lambda: fail()),
            p(fail_error if fail_error else "no error", className="fail-error"),
            p(detail_error, className="said-detail"),
            p(listed_error, className="said-list"),
            p(plain_error, className="said-plain"),
            p(page_error, className="said-html"),
            p(repeated_error, className="said-again"),
            button("slow", className="slow", on_click=lambda: slow()),
            p(f"who {who['authorization']}" if who else "who -", className="who"),
            button("hear", className="hear", on_click=lambda: hear()),
            p(heard, className="heard"),
            button("ping", className="ping", on_click=lambda: ping({"n": 2})),
            p(ping_note, className="ping-note"),
        ],
    )
