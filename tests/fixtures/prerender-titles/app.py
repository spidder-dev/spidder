# Two pages that name themselves and one that doesn't, each pre-rendered
# with its own title in its HTML: tests/prerender-titles.mjs.
from spidder import component, div, h1, a, nav, page_title, Router


@component
def Team():
    page_title("Team directory")
    return h1("Team")


@component
def About():
    page_title("About")
    return h1("About")


@component
def Plain():
    return h1("Plain")


@component
def App():
    return div(
        nav(a("Team", href="/"), a("About", href="/about"), a("Plain", href="/plain")),
        Router({"/": Team, "/about": About, "/plain": Plain}),
    )
