# The same search as the home page of an app with pages, whose pre-rendered
# HTML has a guard for other paths: tests/prerender-typing.mjs.
from spidder import component, div, h1, a, nav, Router
from search import Search


@component
def About():
    return h1("About")


@component
def App():
    return div(nav(a("Home", href="/"), a("About", href="/about")), Router({"/": Search, "/about": About}))
