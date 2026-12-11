"""spidder — build web UIs in pure Python.

These names exist so component files import, type-check and autocomplete in an
editor. They are *declarations*, not an implementation: the compiler reads your
source and generates the real DOM code ahead of time, so these functions are
never called at run time.

    from spidder import component, state, div, h1, button

    @component
    def Counter():
        count, set_count = state(0)
        return div(
            h1(f"Clicks: {count}"),
            button("Go", on_click=lambda: set_count(count + 1)),
        )
"""

from __future__ import annotations

from .elements import (
    a,
    button,
    div,
    footer,
    form,
    h1,
    h2,
    h3,
    h4,
    h5,
    h6,
    header,
    img,
    input,
    label,
    li,
    main,
    nav,
    ol,
    p,
    section,
    span,
    table,
    tbody,
    td,
    textarea,
    th,
    thead,
    tr,
    ul,
    select,
    option,
    fieldset,
    legend,
    strong,
    em,
    small,
    code,
    pre,
    hr,
    article,
    aside,
    dialog,
    kbd,
    svg,
    path,
    circle,
)
from .reactive import after, component, delete, every, fetch, on_cleanup, on_mount, patch, post, put, state

__version__ = "0.3.0"

__all__ = [
    "component",
    "state",
    "on_mount",
    "on_cleanup",
    "every",
    "after",
    "fetch",
    "post",
    "put",
    "patch",
    "delete",
    "a",
    "button",
    "div",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "img",
    "input",
    "label",
    "li",
    "main",
    "nav",
    "ol",
    "p",
    "section",
    "span",
    "table",
    "tbody",
    "td",
    "textarea",
    "th",
    "thead",
    "tr",
    "ul",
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
]
