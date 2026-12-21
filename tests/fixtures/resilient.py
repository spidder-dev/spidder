# read_text, retries= and optimistic= in a real browser: tests/browser/resilient.html,
# against tests/serve.py's /api/flaky, which fails a request a set number of times.
from spidder import component, state, fetch, post, read_text, div, input, p, button


@component
def Resilient():
    files, set_files = state([])
    picked = files[0] if files else None
    text, reading, read_error = read_text(picked)
    plain, plain_reading, plain_error = read_text(picked, encoding="utf-8-sig")
    latin, latin_reading, latin_error = read_text(picked, encoding="latin-1")
    odd, odd_reading, odd_error = read_text(picked, encoding="klingon")
    lines = len(text.splitlines()) if text else 0

    # The page gives each run its own keys, so the server counts afresh.
    run, set_run = state("")
    # Fails twice, then answers: two retries are enough, one is not.
    good, good_loading, good_error = fetch(f"/api/flaky?key=good{run}&fail=2" if run else None, retries=2)
    bad, bad_loading, bad_error = fetch(f"/api/flaky?key=bad{run}&fail=2" if run else None, retries=1)
    # A 404 is an answer, never tried again.
    gone, gone_loading, gone_error = fetch(f"/api/flaky?key=gone{run}&fail=1&code=404" if run else None, retries=3)
    # Retry-After says how long to wait.
    later, later_loading, later_error = fetch(f"/api/flaky?key=later{run}&fail=1&code=429&after=1" if run else None,
                                             retries=1)

    likes, set_likes = state(0)
    items, set_items = state(["a"])
    like, liking, like_error = post(f"/api/flaky?key=like{run}&fail=0", optimistic=lambda: set_likes(likes + 1))
    lose, losing, lose_error = post("/api/status?code=500", optimistic=lambda: set_likes(likes + 1))
    add, adding, add_error = post("/api/status?code=500&delay=300",
                                  optimistic=lambda item: set_items(items + [item]))
    slow, slowing, slow_error = post("/api/echo?delay=1500", optimistic=lambda: set_likes(likes + 10))
    sent, set_sent = state(0)
    resend, resending, resend_error, resent = post(f"/api/flaky?key=resend{run}&fail=1", retries=1,
                                                   then=lambda answer: set_sent(answer["tries"]))

    return div(
        className="resilient",
        children=[
            input(type="file", className="pick", on_change=lambda chosen: set_files(chosen)),
            p(repr(text), className="text"),
            p(f"{reading} {read_error} {lines}", className="read-state"),
            p(repr(plain), className="plain"),
            p(f"{len(text) if text else 0} {len(plain) if plain else 0}", className="lengths"),
            p(f"{latin_error} {repr(latin)}", className="latin"),
            p(f"{odd_error}", className="odd"),
            button("clear", className="clear", on_click=lambda: set_files([])),
            input(className="run", on_change=lambda value: set_run(value)),
            p(f"{good} {good_loading} {good_error}", className="good"),
            p(f"{bad} {bad_loading} {bad_error}", className="bad"),
            p(f"{gone} {gone_loading} {gone_error}", className="gone"),
            p(f"{later} {later_loading} {later_error}", className="later"),
            p(str(likes), className="likes"),
            p(", ".join(items), className="items"),
            button("like", className="like", on_click=lambda: like()),
            p(f"{liking} {like_error}", className="like-state"),
            button("lose", className="lose", on_click=lambda: lose()),
            p(f"{losing} {lose_error}", className="lose-state"),
            button("add", className="add", on_click=lambda: add("b")),
            button("replace", className="replace", on_click=lambda: set_items(["z"])),
            p(f"{adding} {add_error}", className="add-state"),
            button("slow", className="slow", on_click=lambda: slow()),
            button("cancel", className="cancel", on_click=slow.cancel),
            p(f"{slowing} {slow_error}", className="slow-state"),
            button("resend", className="resend", on_click=lambda: resend()),
            p(f"{sent} {resending} {resend_error}", className="resend-state"),
        ],
    )
