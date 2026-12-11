"""spidder.ui — components that look good with no styling of your own.

    from spidder.ui import Button, Card, Dialog, Menu, Table

These are ordinary spidder components, written in the same Python you write.
The compiler ships them and compiles them with your app, so each call is
checked like any other (a wrong prop is a compile error at your line), and a
release build includes only the ones you use.

Components: Button, Badge, Card, Stack, Icon, TextField, Checkbox, Switch,
Select, Tabs, Alert, Spinner, Toast, AsyncView, Dialog, Menu and Table.

The look: zinc greys with an indigo accent, soft layered shadows, hairline
rings instead of heavy borders, icons, and a short entrance animation when
something appears. Every control has a visible focus ring for keyboard users,
the ARIA roles screen readers need, and keyboard support (Escape closes a
dialog or menu, arrow keys move through a menu).

They are styled with Tailwind classes, written out in full so a production
build finds every one.
"""

from __future__ import annotations

from typing import Callable, Optional

from spidder import (
    after,
    button,
    circle,
    component,
    dialog,
    div,
    h2,
    h3,
    input,
    kbd,
    label,
    option,
    p,
    path,
    select,
    span,
    state,
    svg,
    table,
    tbody,
    td,
    th,
    thead,
    tr,
)

# Icons, drawn on a 24×24 grid with a 2px round stroke. `Icon("check")`.
ICONS = {
    "check": "M5 12.5l4.5 4.5L19 7.5",
    "x": "M6 6l12 12M18 6L6 18",
    "plus": "M12 5v14M5 12h14",
    "minus": "M5 12h14",
    "chevron-down": "M6 9l6 6 6-6",
    "chevron-up": "M6 15l6-6 6 6",
    "chevron-right": "M9 6l6 6-6 6",
    "chevron-left": "M15 6l-6 6 6 6",
    "chevrons-up-down": "M8 9l4-4 4 4M8 15l4 4 4-4",
    "arrow-right": "M5 12h14M13 6l6 6-6 6",
    "info": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 7.5v.01",
    "success": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8.5 12.5l2.5 2.5 4.5-5",
    "warning": "M10.3 4.2L2.6 17.5a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 4.2a2 2 0 0 0-3.4 0zM12 9.5v4M12 17v.01",
    "error": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.5l5 5M14.5 9.5l-5 5",
    "search": "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4",
    "mail": "M4 6h16v12H4zM4 7l8 6 8-6",
    "user": "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 20a7.5 7.5 0 0 1 15 0",
    "settings": "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21M5.6 5.6l1.8 1.8M16.6 16.6l1.8 1.8M5.6 18.4l1.8-1.8M16.6 7.4l1.8-1.8",
    "edit": "M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4",
    "copy": "M9 9h11v11H9zM5 15H4V4h11v1",
    "trash": "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
    "download": "M12 4v11M7 10l5 5 5-5M5 20h14",
    "more": "M5 12h.01M12 12h.01M19 12h.01",
    "calendar": "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
}

ACCENT_RING = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500"


@component
def Icon(name: str, size: str = "md"):
    """An icon from the set in `ICONS`, drawn in the current text colour:
    check, x, plus, minus, chevron-down/up/left/right, chevrons-up-down,
    arrow-right, info, success, warning, error, search, mail, user, settings,
    edit, copy, trash, download, more, calendar. `size` is "sm", "md" or "lg"."""
    return svg(
        view_box="0 0 24 24",
        fill="none",
        stroke="currentColor",
        stroke_width="2",
        stroke_linecap="round",
        stroke_linejoin="round",
        aria_hidden="true",
        className="shrink-0 " + ("size-3.5" if size == "sm" else "size-5" if size == "lg" else "size-4"),
        children=[path(d=ICONS.get(name, ""))],
    )


@component
def Spinner(label: str = "Loading", size: str = "md"):
    """A spinning indicator with a label, for while something loads. Screen
    readers announce the label; `label=""` shows the spinner alone."""
    return div(
        role="status",
        aria_label=label if label else "Loading",
        className="inline-flex items-center gap-2.5 text-sm text-zinc-500",
        children=[
            svg(
                view_box="0 0 24 24",
                fill="none",
                aria_hidden="true",
                className="animate-spin text-indigo-600 "
                + ("size-3.5" if size == "sm" else "size-6" if size == "lg" else "size-4"),
                children=[
                    circle(cx="12", cy="12", r="9", stroke="currentColor", stroke_width="3", className="opacity-20"),
                    path(d="M21 12a9 9 0 0 0-9-9", stroke="currentColor", stroke_width="3", stroke_linecap="round"),
                ],
            ),
            span(label) if label else None,
        ],
    )


@component
def Button(
    label: str,
    on_click: Optional[Callable[[], None]] = None,
    variant: str = "primary",
    size: str = "md",
    disabled: bool = False,
    type: str = "button",
    icon: str = "",
    loading: bool = False,
    end_icon: str = "",
):
    """A button. `variant` is "primary", "secondary", "soft", "ghost" or
    "danger"; `size` is "sm", "md" or "lg". `icon` names an `Icon` shown
    before the label, `end_icon` one after it (`"chevron-down"`, say). `loading=True` shows a spinner and disables it, e.g.
    `loading=saving` with `save, saving, error = post(...)`. `type="submit"`
    submits its form."""
    return button(
        type=type,
        disabled=disabled or loading,
        aria_busy="true" if loading else None,
        on_click=on_click,
        className="relative inline-flex w-fit shrink-0 items-center justify-center gap-2 rounded-lg font-medium "
        "whitespace-nowrap transition duration-150 ease-out select-none active:scale-[0.97] "
        "disabled:pointer-events-none disabled:opacity-50 " + ACCENT_RING + " "
        + ("h-8 px-3 text-xs " if size == "sm" else "h-11 px-5 text-base " if size == "lg" else "h-9 px-4 text-sm ")
        + (
            "bg-white text-zinc-900 shadow-xs ring-1 ring-zinc-950/10 hover:bg-zinc-50 hover:ring-zinc-950/15"
            if variant == "secondary"
            else "bg-indigo-50 text-indigo-700 hover:bg-indigo-100"
            if variant == "soft"
            else "text-zinc-700 hover:bg-zinc-950/5 hover:text-zinc-950"
            if variant == "ghost"
            else "bg-linear-to-b from-red-500 to-red-600 text-white shadow-sm shadow-red-950/20 "
            "inset-ring inset-ring-white/15 hover:from-red-500 hover:to-red-500"
            if variant == "danger"
            else "bg-linear-to-b from-indigo-500 to-indigo-600 text-white shadow-sm shadow-indigo-950/25 "
            "inset-ring inset-ring-white/15 hover:from-indigo-500 hover:to-indigo-500"
        ),
        children=[
            Spinner("", size="sm") if loading else Icon(icon, size="sm" if size == "sm" else "md") if icon else None,
            span(label),
            span(className="-mr-1 opacity-60", children=[Icon(end_icon, size="sm")]) if end_icon else None,
        ],
    )


@component
def Badge(label: str, tone: str = "slate", dot: bool = False):
    """A small label. `tone` is "slate", "green", "amber", "red", "blue" or
    "indigo"; `dot=True` adds a status dot."""
    return span(
        className="inline-flex w-fit items-center gap-1.5 rounded-md px-2 py-0.5 text-xs font-medium "
        "ring-1 ring-inset "
        + (
            "bg-emerald-50 text-emerald-700 ring-emerald-600/20"
            if tone == "green"
            else "bg-amber-50 text-amber-800 ring-amber-600/25"
            if tone == "amber"
            else "bg-red-50 text-red-700 ring-red-600/20"
            if tone == "red"
            else "bg-sky-50 text-sky-700 ring-sky-600/20"
            if tone == "blue"
            else "bg-indigo-50 text-indigo-700 ring-indigo-600/20"
            if tone == "indigo"
            else "bg-zinc-50 text-zinc-700 ring-zinc-500/20"
        ),
        children=[
            span(
                className="size-1.5 rounded-full "
                + (
                    "bg-emerald-500"
                    if tone == "green"
                    else "bg-amber-500"
                    if tone == "amber"
                    else "bg-red-500"
                    if tone == "red"
                    else "bg-sky-500"
                    if tone == "blue"
                    else "bg-indigo-500"
                    if tone == "indigo"
                    else "bg-zinc-400"
                ),
            )
            if dot
            else None,
            span(label),
        ],
    )


@component
def Card(title: str = "", children=None, description: str = ""):
    """A panel. The title and description are optional; `children` go below."""
    return div(
        className="flex flex-col gap-5 rounded-2xl bg-white p-6 shadow-sm shadow-zinc-950/5 ring-1 ring-zinc-950/5",
        children=[
            div(
                className="flex flex-col gap-1",
                children=[
                    h3(title, className="text-base font-semibold tracking-tight text-zinc-950"),
                    p(description, className="text-sm text-zinc-500") if description else None,
                ],
            )
            if title
            else None,
            children,
        ],
    )


@component
def Stack(children=None, gap: str = "md", horizontal: bool = False, justify: str = "start"):
    """Lays its children out in a column, or a row with `horizontal=True`.
    `gap` is "sm", "md" or "lg"; `justify` is "start", "center", "end" or
    "between", e.g. `Stack(horizontal=True, justify="end")` for a row of
    buttons at the bottom of a dialog."""
    return div(
        children,
        className="flex "
        + ("flex-row flex-wrap items-center " if horizontal else "flex-col ")
        + ("gap-2 " if gap == "sm" else "gap-6 " if gap == "lg" else "gap-4 ")
        + (
            "justify-end"
            if justify == "end"
            else "justify-center"
            if justify == "center"
            else "justify-between"
            if justify == "between"
            else "justify-start"
        ),
    )


@component
def TextField(
    value: str,
    on_input: Callable[[str], None],
    label: str = "",
    placeholder: str = "",
    type: str = "text",
    hint: str = "",
    error: str = "",
    icon: str = "",
):
    """A text box with an optional label, hint and leading `icon`. `on_input`
    receives the text on every keystroke. `error` shows the box in red with
    the message under it, in place of the hint."""
    return label(
        className="flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-zinc-900") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    span(
                        className="pointer-events-none absolute left-3 text-zinc-400",
                        children=[Icon(icon)],
                    )
                    if icon
                    else None,
                    input(
                        type=type,
                        value=value,
                        placeholder=placeholder,
                        aria_label=label,
                        aria_invalid="true" if error else None,
                        on_input=on_input,
                        className="h-9 w-full rounded-lg bg-white px-3 text-sm text-zinc-950 shadow-xs "
                        "ring-1 ring-inset transition duration-150 placeholder:text-zinc-400 "
                        "focus:outline-none focus:ring-2 "
                        + ("pl-9 " if icon else "")
                        + (
                            "ring-red-400 focus:ring-red-500"
                            if error
                            else "ring-zinc-950/10 hover:ring-zinc-950/20 focus:ring-indigo-500"
                        ),
                    ),
                ],
            ),
            span(
                className="flex items-center gap-1.5 text-xs text-red-600",
                children=[Icon("error", size="sm"), span(error)],
            )
            if error
            else span(hint, className="text-xs text-zinc-500")
            if hint
            else None,
        ],
    )


@component
def Checkbox(checked: bool, on_change: Callable[[bool], None], label: str, description: str = ""):
    """A checkbox with its label, and an optional description under it.
    Clicking anywhere on it toggles it; it is a real checkbox underneath, so
    keyboards and forms treat it as one."""
    return label(
        className="group flex w-fit cursor-pointer items-start gap-3 select-none",
        children=[
            input(
                type="checkbox",
                checked=checked,
                aria_label=label,
                on_change=on_change,
                className="peer sr-only",
            ),
            span(
                className="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-[5px] "
                "shadow-xs ring-1 transition duration-150 peer-focus-visible:outline-2 "
                "peer-focus-visible:outline-offset-2 peer-focus-visible:outline-indigo-500 "
                + (
                    "bg-indigo-600 text-white ring-indigo-600"
                    if checked
                    else "bg-white text-transparent ring-zinc-950/20 group-hover:ring-zinc-950/35"
                ),
                children=[
                    span(
                        className="transition duration-150 " + ("scale-100 opacity-100" if checked else "scale-50 opacity-0"),
                        children=[Icon("check", size="sm")],
                    )
                ],
            ),
            span(
                className="flex flex-col gap-0.5",
                children=[
                    span(label, className="text-sm font-medium text-zinc-900"),
                    span(description, className="text-sm text-zinc-500") if description else None,
                ],
            ),
        ],
    )


@component
def Switch(checked: bool, on_change: Callable[[bool], None], label: str = "", description: str = ""):
    """An on/off switch, with its label beside it. `on_change` receives the
    new state; clicking the label toggles it too."""
    return div(
        className="flex w-fit items-start gap-3",
        children=[
            button(
                type="button",
                role="switch",
                aria_checked="true" if checked else "false",
                aria_label=label,
                on_click=lambda: on_change(not checked),
                className="relative mt-0.5 inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full "
                "p-0.5 inset-ring transition-colors duration-200 ease-out " + ACCENT_RING + " "
                + ("bg-indigo-600 inset-ring-indigo-700/30" if checked else "bg-zinc-200 inset-ring-zinc-950/5 hover:bg-zinc-300"),
                children=[
                    span(
                        className="size-4 rounded-full bg-white shadow-sm ring-1 ring-zinc-950/5 "
                        "transition-transform duration-200 ease-out "
                        + ("translate-x-4" if checked else "translate-x-0"),
                    ),
                ],
            ),
            span(
                className="flex cursor-pointer flex-col gap-0.5 select-none",
                on_click=lambda: on_change(not checked),
                children=[
                    span(label, className="text-sm font-medium text-zinc-900"),
                    span(description, className="text-sm text-zinc-500") if description else None,
                ],
            )
            if label
            else None,
        ],
    )


@component
def Select(value: str, options: list, on_change: Callable[[str], None], label: str = ""):
    """A drop-down of `options`, a list of strings. `on_change` receives the
    option picked."""
    return label(
        className="flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-zinc-900") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    select(
                        value=value,
                        aria_label=label,
                        on_change=on_change,
                        className="h-9 w-full cursor-pointer appearance-none rounded-lg bg-white pr-9 pl-3 text-sm "
                        "text-zinc-950 shadow-xs ring-1 ring-inset ring-zinc-950/10 transition duration-150 "
                        "hover:ring-zinc-950/20 focus:outline-none focus:ring-2 focus:ring-indigo-500",
                        children=[option(choice, value=choice, key=choice) for choice in options],
                    ),
                    span(
                        className="pointer-events-none absolute right-2.5 text-zinc-400",
                        children=[Icon("chevrons-up-down")],
                    ),
                ],
            ),
        ],
    )


@component
def Tabs(tabs: list, selected: str, on_select: Callable[[str], None], variant: str = "pills"):
    """A row of tabs, a list of strings. `on_select` receives the tab clicked;
    show its content yourself, e.g. `Panel() if tab == "Panel" else None`.
    `variant` is "pills" (a segmented control) or "underline"."""
    return div(
        role="tablist",
        className=(
            "flex gap-6 border-b border-zinc-950/10"
            if variant == "underline"
            else "inline-flex w-fit gap-1 rounded-xl bg-zinc-950/5 p-1"
        ),
        children=[
            button(
                tab,
                key=tab,
                type="button",
                role="tab",
                aria_selected="true" if tab == selected else "false",
                on_click=lambda: on_select(tab),
                className="text-sm font-medium transition duration-150 " + ACCENT_RING + " "
                + (
                    (
                        "-mb-px border-b-2 px-1 pb-3 "
                        + ("border-indigo-600 text-zinc-950" if tab == selected else "border-transparent text-zinc-500 hover:border-zinc-300 hover:text-zinc-800")
                    )
                    if variant == "underline"
                    else (
                        "rounded-lg px-3 py-1.5 "
                        + ("bg-white text-zinc-950 shadow-sm ring-1 ring-zinc-950/5" if tab == selected else "text-zinc-600 hover:text-zinc-950")
                    )
                ),
            )
            for tab in tabs
        ],
    )


@component
def Alert(title: str, children=None, tone: str = "info"):
    """A message box with an icon. `tone` is "info", "success", "warning" or
    "error"."""
    return div(
        role="alert",
        className="flex gap-3 rounded-xl p-4 text-sm ring-1 ring-inset "
        + (
            "bg-emerald-50 text-emerald-900 ring-emerald-600/15"
            if tone == "success"
            else "bg-amber-50 text-amber-900 ring-amber-600/20"
            if tone == "warning"
            else "bg-red-50 text-red-900 ring-red-600/15"
            if tone == "error"
            else "bg-sky-50 text-sky-900 ring-sky-600/15"
        ),
        children=[
            span(
                className="mt-px "
                + (
                    "text-emerald-600"
                    if tone == "success"
                    else "text-amber-600"
                    if tone == "warning"
                    else "text-red-600"
                    if tone == "error"
                    else "text-sky-600"
                ),
                children=[Icon(tone if tone == "success" or tone == "warning" or tone == "error" else "info", size="lg")],
            ),
            div(
                className="flex flex-col gap-1 pt-0.5",
                children=[span(title, className="font-semibold"), div(children, className="opacity-85")],
            ),
        ],
    )


@component
def Toast(message: str, on_close: Callable[[], None], seconds: float = 3, tone: str = "info", title: str = ""):
    """A message in the corner of the screen that closes itself after
    `seconds` (a thin bar shows the time left), or when its close button is
    clicked. `tone` is "info", "success" or "error". Show it conditionally
    and hide it in `on_close`::

        Toast("Saved", on_close=lambda: set_saved(False)) if saved else None
    """
    after(seconds, lambda: on_close())
    return div(
        role="status",
        className="fixed right-6 bottom-6 z-50 flex w-80 items-start gap-3 overflow-hidden rounded-xl bg-white p-4 "
        "text-sm shadow-lg shadow-zinc-950/10 ring-1 ring-zinc-950/10 transition duration-300 ease-out "
        "starting:translate-y-3 starting:opacity-0",
        children=[
            span(
                className="text-emerald-600"
                if tone == "success"
                else "text-red-600"
                if tone == "error"
                else "text-indigo-600",
                children=[Icon("success" if tone == "success" else "error" if tone == "error" else "info", size="lg")],
            ),
            div(
                className="flex flex-1 flex-col gap-0.5 pt-0.5",
                children=[
                    span(title, className="font-semibold text-zinc-950") if title else None,
                    span(message, className="text-zinc-600" if title else "font-medium text-zinc-900"),
                ],
            ),
            button(
                type="button",
                aria_label="Close",
                on_click=on_close,
                className="-m-1 rounded-md p-1 text-zinc-400 transition hover:bg-zinc-950/5 hover:text-zinc-700 " + ACCENT_RING,
                children=[Icon("x")],
            ),
            div(
                style=f"transition-duration: {seconds}s",
                className="absolute inset-x-0 bottom-0 h-0.5 origin-left scale-x-0 transition-transform ease-linear "
                "starting:scale-x-100 "
                + ("bg-emerald-500/40" if tone == "success" else "bg-red-500/40" if tone == "error" else "bg-indigo-500/40"),
            ),
        ],
    )


@component
def AsyncView(
    loading: bool,
    error: Optional[str] = None,
    children=None,
    label: str = "Loading",
    on_retry: Optional[Callable[[], None]] = None,
):
    """What to show while data loads: a Spinner while `loading`, an Alert if
    there is an `error` (with a Retry button if you pass `on_retry`), and
    `children` once it has arrived. Made for the values `fetch` gives::

        users, loading, error, reload = fetch("/api/users")
        AsyncView(loading, error, on_retry=reload, children=ul([li(u["name"], key=u["id"]) for u in users]))
    """
    return div(
        children=[
            div(className="flex justify-center py-8", children=[Spinner(label)])
            if loading
            else Alert(
                "Something went wrong",
                tone="error",
                children=div(
                    className="flex flex-col items-start gap-3",
                    children=[
                        p(error),
                        Button("Retry", on_click=on_retry, variant="secondary", size="sm") if on_retry else None,
                    ],
                ),
            )
            if error
            else div(children),
        ],
    )


@component
def Dialog(
    title: str,
    on_close: Callable[[], None],
    children=None,
    description: str = "",
    size: str = "md",
):
    """A window over the page. Show it conditionally, and hide it in
    `on_close`, which runs on its close button, on Escape and on a click
    outside it::

        Dialog("Delete project?", on_close=lambda: set_asking(False), children=[...]) if asking else None

    While it is open, focus stays inside it and the page behind cannot be
    clicked or tabbed to; when it closes, focus returns to where it was.
    `size` is "sm", "md" or "lg"."""
    return dialog(
        modal=True,
        aria_label=title,
        on_close=on_close,
        className="fixed inset-0 m-0 h-dvh max-h-none w-full max-w-none overflow-y-auto bg-transparent p-0 "
        "backdrop:bg-transparent",
        children=[
            div(
                on_click=on_close,
                className="fixed inset-0 bg-zinc-950/40 backdrop-blur-[2px] transition-opacity duration-200 "
                "starting:opacity-0",
            ),
            div(
                className="pointer-events-none relative flex min-h-full items-center justify-center p-4",
                children=[
                    div(
                        className="pointer-events-auto relative flex w-full flex-col gap-5 rounded-2xl bg-white p-6 "
                        "shadow-2xl shadow-zinc-950/20 ring-1 ring-zinc-950/10 transition duration-200 ease-out "
                        "starting:translate-y-2 starting:scale-95 starting:opacity-0 "
                        + ("max-w-sm" if size == "sm" else "max-w-2xl" if size == "lg" else "max-w-md"),
                        children=[
                            div(
                                className="flex flex-col gap-1.5 pr-8",
                                children=[
                                    h2(title, className="text-lg font-semibold tracking-tight text-zinc-950"),
                                    p(description, className="text-sm text-zinc-500") if description else None,
                                ],
                            ),
                            button(
                                type="button",
                                aria_label="Close",
                                on_click=on_close,
                                className="absolute top-4 right-4 rounded-lg p-1.5 text-zinc-400 transition "
                                "hover:bg-zinc-950/5 hover:text-zinc-700 " + ACCENT_RING,
                                children=[Icon("x")],
                            ),
                            div(children, className="text-sm text-zinc-700"),
                        ],
                    ),
                ],
            ),
        ],
    )


@component
def Menu(
    label: str,
    items: list,
    on_select: Callable[[str], None],
    align: str = "start",
    variant: str = "secondary",
    icon: str = "chevron-down",
):
    """A button that opens a list of actions. `items` is a list of dicts:
    `{"label": "Edit"}`, plus optional `"icon"` (an `Icon` name),
    `"shortcut"` (shown on the right) and `"danger": True` (red). `on_select`
    receives the label picked.

    It opens on click (or Enter or Space on its button), the arrow keys,
    Home and End move through it, Enter or Space picks, and Escape, Tab or a
    click outside closes it. `align="end"`
    lines it up with the button's right edge."""
    open, set_open = state(False)
    active, set_active = state(0)
    return div(
        className="relative inline-block w-fit text-left",
        children=[
            Button(
                label,
                on_click=lambda: (set_active(0), set_open(not open)),
                variant=variant,
                end_icon=icon,
            ),
            div(on_click=lambda: set_open(False), className="fixed inset-0 z-40") if open else None,
            div(
                role="menu",
                tabindex="-1",
                autofocus=True,
                aria_label=label,
                on_keydown=lambda key: set_active((active + 1) % len(items))
                if key == "ArrowDown"
                else set_active((active - 1) % len(items))
                if key == "ArrowUp"
                else set_active(0)
                if key == "Home"
                else set_active(len(items) - 1)
                if key == "End"
                else (set_open(False), on_select(items[active]["label"]))
                if key == "Enter" or key == " "
                else set_open(False)
                if key == "Escape" or key == "Tab"
                else None,
                className="absolute top-full z-50 mt-2 flex min-w-52 flex-col rounded-xl bg-white p-1 shadow-lg "
                "shadow-zinc-950/10 ring-1 ring-zinc-950/10 transition duration-150 ease-out focus:outline-none "
                "starting:scale-95 starting:opacity-0 "
                + ("right-0 origin-top-right" if align == "end" else "left-0 origin-top-left"),
                children=[
                    button(
                        key=item["label"],
                        type="button",
                        role="menuitem",
                        tabindex="-1",
                        on_click=lambda: (set_open(False), on_select(item["label"])),
                        on_mouseenter=lambda: set_active(i),
                        className="flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-left "
                        "text-sm transition-colors duration-75 focus:outline-none "
                        + (
                            ("bg-red-50 text-red-700" if i == active else "text-red-600")
                            if item.get("danger", False)
                            else ("bg-zinc-950/5 text-zinc-950" if i == active else "text-zinc-700")
                        ),
                        children=[
                            span(className="opacity-70", children=[Icon(item.get("icon", ""))])
                            if item.get("icon", "")
                            else None,
                            span(item["label"], className="flex-1"),
                            kbd(item.get("shortcut", ""), className="font-sans text-xs text-zinc-400")
                            if item.get("shortcut", "")
                            else None,
                        ],
                    )
                    for i, item in enumerate(items)
                ],
            )
            if open
            else None,
        ],
    )


@component
def Table(
    columns: list,
    rows: list,
    empty: str = "Nothing here yet",
    striped: bool = False,
):
    """A table. `columns` is a list of dicts: `{"key": "name", "label":
    "Name"}`, plus optional `"align": "right"` (for numbers) and
    `"sortable": False`. `rows` is a list of dicts, one per row.

    Clicking a column's header sorts by it; clicking again reverses the
    order, and a third time restores the original. With no rows it shows
    `empty`."""
    sort_by, set_sort_by = state("")
    descending, set_descending = state(False)
    shown = sorted(rows, key=lambda row: row[sort_by], reverse=descending) if sort_by else rows
    return div(
        className="overflow-x-auto rounded-2xl bg-white shadow-sm shadow-zinc-950/5 ring-1 ring-zinc-950/10",
        children=[
            table(
                className="w-full border-collapse text-left text-sm",
                children=[
                    thead(
                        className="border-b border-zinc-950/10 bg-zinc-50/70",
                        children=[
                            tr(
                                children=[
                                    th(
                                        key=column["key"],
                                        scope="col",
                                        aria_sort=("descending" if descending else "ascending")
                                        if column["key"] == sort_by
                                        else None,
                                        className="px-4 py-2.5 text-xs font-medium text-zinc-500 "
                                        + ("text-right" if column.get("align", "left") == "right" else "text-left"),
                                        children=[
                                            button(
                                                type="button",
                                                on_click=lambda: (set_sort_by(column["key"]), set_descending(False))
                                                if sort_by != column["key"]
                                                else set_descending(True)
                                                if not descending
                                                else (set_sort_by(""), set_descending(False)),
                                                className="group -mx-1.5 inline-flex cursor-pointer items-center gap-1 rounded-md "
                                                "px-1.5 py-0.5 transition hover:text-zinc-950 " + ACCENT_RING + " "
                                                + ("text-zinc-950" if column["key"] == sort_by else ""),
                                                children=[
                                                    span(column["label"]),
                                                    span(
                                                        className="transition "
                                                        + (
                                                            "opacity-100"
                                                            if column["key"] == sort_by
                                                            else "opacity-0 group-hover:opacity-50"
                                                        ),
                                                        children=[
                                                            Icon(
                                                                "chevron-up"
                                                                if column["key"] == sort_by and not descending
                                                                else "chevron-down",
                                                                size="sm",
                                                            )
                                                        ],
                                                    ),
                                                ],
                                            )
                                            if column.get("sortable", True)
                                            else span(column["label"]),
                                        ],
                                    )
                                    for column in columns
                                ]
                            )
                        ],
                    ),
                    tbody(
                        className="divide-y divide-zinc-950/5",
                        children=[
                            tr(
                                className="transition-colors hover:bg-zinc-50/80 "
                                + ("even:bg-zinc-50/50" if striped else ""),
                                children=[
                                    td(
                                        str(row[column["key"]]),
                                        key=column["key"],
                                        className="px-4 py-3 whitespace-nowrap "
                                        + (
                                            "text-right text-zinc-700 tabular-nums"
                                            if column.get("align", "left") == "right"
                                            else "text-zinc-700"
                                        ),
                                    )
                                    for column in columns
                                ],
                            )
                            for row in shown
                        ],
                    ),
                ],
            ),
            div(
                className="flex flex-col items-center gap-1 px-4 py-10 text-center text-sm text-zinc-500",
                children=[span(className="text-zinc-300", children=[Icon("search", size="lg")]), span(empty)],
            )
            if not shown
            else None,
        ],
    )
