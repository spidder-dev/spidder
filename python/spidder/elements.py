"""HTML element declarations.

Each function mirrors one HTML element. Positional arguments are children;
`className` carries Tailwind classes; `on_*` keywords bind events. These are
compile-time declarations — the compiler emits `document.createElement` calls,
so calling them at run time raises.
"""

from __future__ import annotations

from typing import Any

__all__ = [
    "Element",
    "div",
    "span",
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "button",
    "input",
    "textarea",
    "label",
    "a",
    "ul",
    "ol",
    "li",
    "section",
    "header",
    "footer",
    "nav",
    "main",
    "form",
    "img",
    "table",
    "thead",
    "tbody",
    "tr",
    "td",
    "th",
    "select",
    "option",
    "fieldset",
    "legend",
    "strong",
    "em",
    "small",
    "code",
    "pre",
    "hr",
    "article",
    "aside",
    "dialog",
    "kbd",
    "svg",
    "path",
    "circle",
    "details",
    "summary",
    "figure",
    "figcaption",
    "blockquote",
    "address",
    "dl",
    "dt",
    "dd",
    "br",
    "wbr",
    "sup",
    "sub",
    "mark",
    "time",
    "abbr",
    "cite",
    "ins",
    "progress",
    "meter",
    "output",
    "optgroup",
    "tfoot",
    "caption",
    "colgroup",
    "col",
    "picture",
    "source",
    "video",
    "audio",
    "track",
    "canvas",
    "iframe",
    "g",
    "rect",
    "line",
    "polyline",
    "polygon",
    "ellipse",
    "text",
    "tspan",
    "title",
    "defs",
    "linear_gradient",
    "radial_gradient",
    "stop",
    "clip_path",
]


Element = Any
"""What an element or a component call gives: the hint for a prop that builds
elements from arguments, such as a table's cells::

    @component
    def Table(rows: list, cell: Callable[[dict, str], Element] = None):
        ...

The caller passes a lambda that returns elements, or `None` for the
component's own: `cell=lambda row, key: Button("Edit") if key == "edit" else None`.
"""


def _declaration(tag: str) -> Any:
    """Build an element declaration that refuses to run."""

    def element(*children: Any, **props: Any) -> Any:
        raise RuntimeError(
            f"spidder.{tag}() is a compile-time declaration and cannot be called at "
            "run time. Compile this file with `spidderc` instead of running it."
        )

    element.__name__ = tag
    element.__qualname__ = tag
    element.__doc__ = f"The <{tag}> element. Children are positional; `className` styles it."
    return element


div = _declaration("div")
span = _declaration("span")
p = _declaration("p")
h1 = _declaration("h1")
h2 = _declaration("h2")
h3 = _declaration("h3")
h4 = _declaration("h4")
h5 = _declaration("h5")
h6 = _declaration("h6")
button = _declaration("button")
input = _declaration("input")
textarea = _declaration("textarea")
label = _declaration("label")
a = _declaration("a")
ul = _declaration("ul")
ol = _declaration("ol")
li = _declaration("li")
section = _declaration("section")
header = _declaration("header")
footer = _declaration("footer")
nav = _declaration("nav")
main = _declaration("main")
form = _declaration("form")
img = _declaration("img")
table = _declaration("table")
thead = _declaration("thead")
tbody = _declaration("tbody")
tr = _declaration("tr")
td = _declaration("td")
th = _declaration("th")
select = _declaration("select")
option = _declaration("option")
fieldset = _declaration("fieldset")
legend = _declaration("legend")
strong = _declaration("strong")
em = _declaration("em")
small = _declaration("small")
code = _declaration("code")
pre = _declaration("pre")
hr = _declaration("hr")
article = _declaration("article")
aside = _declaration("aside")
dialog = _declaration("dialog")
kbd = _declaration("kbd")
# SVG, for icons.
svg = _declaration("svg")
path = _declaration("path")
circle = _declaration("circle")
# Since 0.19. Each gives way to a name of the app's own: a helper called `progress` stays the helper.
details = _declaration("details")
summary = _declaration("summary")
figure = _declaration("figure")
figcaption = _declaration("figcaption")
blockquote = _declaration("blockquote")
address = _declaration("address")
dl = _declaration("dl")
dt = _declaration("dt")
dd = _declaration("dd")
br = _declaration("br")
wbr = _declaration("wbr")
sup = _declaration("sup")
sub = _declaration("sub")
mark = _declaration("mark")
time = _declaration("time")
abbr = _declaration("abbr")
cite = _declaration("cite")
ins = _declaration("ins")
progress = _declaration("progress")
meter = _declaration("meter")
output = _declaration("output")
optgroup = _declaration("optgroup")
tfoot = _declaration("tfoot")
caption = _declaration("caption")
colgroup = _declaration("colgroup")
col = _declaration("col")
picture = _declaration("picture")
source = _declaration("source")
video = _declaration("video")
audio = _declaration("audio")
track = _declaration("track")
canvas = _declaration("canvas")
iframe = _declaration("iframe")
# SVG shapes, text and gradients, for charts. `linear_gradient` is <linearGradient>.
g = _declaration("g")
rect = _declaration("rect")
line = _declaration("line")
polyline = _declaration("polyline")
polygon = _declaration("polygon")
ellipse = _declaration("ellipse")
text = _declaration("text")
tspan = _declaration("tspan")
title = _declaration("title")
defs = _declaration("defs")
linear_gradient = _declaration("linearGradient")
radial_gradient = _declaration("radialGradient")
stop = _declaration("stop")
clip_path = _declaration("clipPath")
