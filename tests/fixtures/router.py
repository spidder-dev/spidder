# A Router in a real browser: tests/browser/router.html. The page changes
# the URL with history.pushState and clicks, and checks which page shows.
from spidder import component, state, location, page_title, Router, navigate, div, h1, p, a, nav, button, input


@component
def Home():
    return h1("Home", className="home")


@component
def Users():
    page_title("Users · Orbit")
    return div(
        h1("Users", className="users"),
        a("Ada", href="/users/ada", className="to-ada"),
        button("Open Grace", className="to-grace", on_click=lambda: navigate("/users/grace")),
        button("More", className="to-more", on_click=lambda: navigate("?page=2", scroll=False)),
        # Tall, so the page can be scrolled and the position restored.
        div(className="spacer", style="height: 4000px"),
    )


@component
def User(id: str):
    # Kept while the path stays on /users/<id>: the count survives a change of id.
    clicks, set_clicks = state(0)
    # A page names the tab over the layout's title, and follows its param.
    page_title(f"User {id} · Orbit")
    return div(
        h1(f"User {id}", className="user"),
        button(f"clicks {clicks}", className="bump", on_click=lambda: set_clicks(clicks + 1)),
    )


@component
def NewUser():
    return h1("New user", className="new-user")


@component
def Post(user: str, post: str):
    return p(f"{post} by {user}", className="post")


@component
def Search():
    # The query string, live; typing replaces the visit rather than adding one.
    path, query = location()
    return div(
        input(value=query.get("q", ""), className="search", on_input=lambda text: navigate("?q=" + text, replace=True)),
        p(f"results for {query.get('q', 'nothing')} on {path}", className="results"),
    )


@component
def NavLink(label: str, to: str):
    # The current path marks the link to the page shown.
    path, _ = location()
    return a(label, href=to, className="nav-link active" if path == to else "nav-link")


@component
def NotFound(title: str = "Not found"):
    return h1(title, className="not-found")


@component
def App():
    page_title("Orbit")
    return div(
        nav(
            a("Home", href="/", className="nav-home"),
            a("Users", href="/users/", className="nav-users"),
            a("Elsewhere", href="https://example.com/", className="nav-out"),
            a("New tab", href="/users", target="_blank", className="nav-blank"),
            NavLink("Search", "/search"),
        ),
        Router(
            {
                "/": Home,
                "/users": Users,
                "/users/<id>": User,
                "/users/new": NewUser,
                "/users/<user>/posts/<post>": Post,
                "/search": Search,
            },
            not_found=NotFound,
        ),
    )
