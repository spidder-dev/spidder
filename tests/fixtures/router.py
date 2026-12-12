# A Router in a real browser: tests/browser/router.html. The page changes
# the URL with history.pushState and clicks, and checks which page shows.
from spidder import component, state, Router, navigate, div, h1, p, a, nav, button


@component
def Home():
    return h1("Home", className="home")


@component
def Users():
    return div(
        h1("Users", className="users"),
        a("Ada", href="/users/ada", className="to-ada"),
        button("Open Grace", className="to-grace", on_click=lambda: navigate("/users/grace")),
    )


@component
def User(id: str):
    # Kept while the path stays on /users/<id>: the count survives a change of id.
    clicks, set_clicks = state(0)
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
def NotFound(title: str = "Not found"):
    return h1(title, className="not-found")


@component
def App():
    return div(
        nav(
            a("Home", href="/", className="nav-home"),
            a("Users", href="/users/", className="nav-users"),
            a("Elsewhere", href="https://example.com/", className="nav-out"),
            a("New tab", href="/users", target="_blank", className="nav-blank"),
        ),
        Router(
            {
                "/": Home,
                "/users": Users,
                "/users/<id>": User,
                "/users/new": NewUser,
                "/users/<user>/posts/<post>": Post,
            },
            not_found=NotFound,
        ),
    )
