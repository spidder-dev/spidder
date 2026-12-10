# fetch() in a real browser, against tests/serve.py: tests/browser/fetching.html.
from spidder import component, state, fetch, div, p, button, ul, li


@component
def Fetching():
    key, set_key = state("one")
    armed, set_armed = state(False)

    # The URL reads `key`, so changing `key` fetches again: no dependency list.
    echo, echo_loading, echo_error = fetch(f"/api/echo?value={key}&delay={300 if key == 'slow' else 0}")
    users, users_loading, users_error = fetch("/tests/fixtures/data/users.json")
    missing, missing_loading, missing_error = fetch("/api/status?code=404")
    count, count_loading, count_error, reload = fetch("/api/count")
    text, text_loading, text_error = fetch("/api/text")
    # None fetches nothing, until `armed` is set.
    later, later_loading, later_error = fetch("/api/echo?value=later" if armed else None)

    return div(
        className="fetching",
        children=[
            p("loading", className="echo-loading") if echo_loading else p(echo["value"] if echo else "-", className="echo"),
            ul([li(u["name"], key=u["id"]) for u in users], className="users") if users else p("no users yet", className="users-empty"),
            p(f"error: {missing_error}" if missing_error else "no error", className="missing"),
            p(f"count {count['count']}" if count else "count -", className="count"),
            button("reload", className="reload", on_click=reload),
            p(text if text else "-", className="text"),
            p(f"later {later['value'] if later else '-'} loading={later_loading}", className="later"),
            button("two", className="two", on_click=lambda: set_key("two")),
            button("slow then fast", className="race", on_click=lambda: (set_key("slow"), set_key("fast"))),
            button("slow", className="slow", on_click=lambda: set_key("slow")),
            button("fast", className="fast", on_click=lambda: set_key("fast")),
            button("arm", className="arm", on_click=lambda: set_armed(True)),
        ],
    )
