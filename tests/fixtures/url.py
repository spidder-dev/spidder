# Text in a URL: tests/browser/url.html. Whatever is typed comes back from
# the address unchanged, and a name with a slash in it stays one param.
from urllib.parse import quote, urlencode
from spidder import component, navigate, location, Router, div, p, a, h1, input


def person(name):
    # safe="": a "/" in the name is encoded too, so it stays one part of the path.
    return "/people/" + quote(name, safe="")


@component
def Search():
    _, query = location()
    return div(
        input(
            value=query.get("q", ""),
            className="box",
            on_input=lambda text: navigate("?" + urlencode({"q": text}), replace=True),
        ),
        p(query.get("q", ""), className="said"),
    )


# One page, with no Router, that keeps a word in its address.
@component
def OnePage():
    _, query = location()
    return div(
        p(query.get("q", ""), className="word"),
        a("Red", href="?q=red", className="red"),
        a("Log out", href="/logout", className="out"),
    )


@component
def Person(name: str):
    return h1(name, className="name")


@component
def Missing():
    return p("missing", className="missing")


@component
def App():
    return div(
        a("Ada L", href=person("Ada L"), className="ada"),
        a("a/b", href=person("a/b"), className="slash"),
        a("a/b, quote()'s default", href="/people/" + quote("a/b"), className="slash-default"),
        a("50%", href=person("50%"), className="percent"),
        a("Zoë", href=person("Zoë"), className="zoe"),
        p(urlencode({"tag": ["red", "dark blue"]}, doseq=True), className="tags"),
        Router({"/search": Search, "/people/<name>": Person}, not_found=Missing),
    )
