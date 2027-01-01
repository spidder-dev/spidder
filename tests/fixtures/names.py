# Names a component's body gives more than once, `_` most often:
# tests/browser/names.html.
from spidder import button, component, div, fetch, location, p, post, state


@component
def Names():
    _, query = location()
    users, _, _ = fetch("/tests/fixtures/data/users.json")
    missing, _, error = fetch("/api/status?code=404")
    _, _, _, again = fetch("/api/count")
    count, set_count = state(0)
    fixed, _ = state("fixed")
    send, _, _, answer = post("/api/inspect")
    first, _, third = (1, 2, 3)
    for _ in range(2):
        first += 1

    def go():
        steps = 0
        for _ in range(3):
            steps += 1
        set_count(count + steps)
        send({"steps": steps})
        again()

    return div(
        p(f"{len(users or [])} users", className="users"),
        p(f"{missing} {error}", className="missing"),
        p(f"{count} {fixed}", className="state"),
        p(f"{first} {third} {len(query)}", className="plain"),
        p(answer["body"] if answer else "-", className="answer"),
        button("Go", className="go", on_click=go),
    )
