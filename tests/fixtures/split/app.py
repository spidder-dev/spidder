from spidder import component, div, nav, a, p, Router
from pages.home import Home
from pages.about import About
from pages.person import Person


@component
def Oops(message: str):
    return p(f"Failed: {message}", className="oops")


@component
def App():
    return div(
        nav(
            a("Home", href="/", className="to-home"),
            a("About", href="/about", className="to-about"),
            a("Ada", href="/people/ada", className="to-ada"),
            a("Bob", href="/people/bob", className="to-bob"),
        ),
        Router({"/": Home, "/about": About, "/people/<id>": Person}, error=Oops),
    )
