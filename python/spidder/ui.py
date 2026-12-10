"""spidder.ui — components that look good with no styling of your own.

    from spidder.ui import Button, Card, TextField

These are ordinary spidder components, written in the same Python you write.
The compiler ships them and compiles them with your app, so each call is
checked like any other (a wrong prop is a compile error at your line), and a
release build includes only the ones you use.

Components: Button, Badge, Card, Stack, Tabs, TextField, Checkbox, Switch,
Select, Alert, Toast, Spinner and AsyncView.

They are styled with Tailwind classes. One palette (slate, with green, amber,
red and blue for meaning), one radius, visible focus rings for keyboard users,
and the ARIA roles screen readers need.
"""

from __future__ import annotations

from typing import Callable, Optional

from spidder import after, button, component, div, h3, input, option, p, select, span, strong


@component
def Button(
    label: str,
    on_click: Optional[Callable[[], None]] = None,
    variant: str = "primary",
    size: str = "md",
    disabled: bool = False,
    type: str = "button",
):
    """A button. `variant` is "primary", "secondary", "danger" or "ghost";
    `size` is "sm", "md" or "lg". `type="submit"` submits its form."""
    return button(
        label,
        type=type,
        disabled=disabled,
        on_click=on_click,
        className="inline-flex w-fit items-center justify-center gap-2 rounded-lg font-medium transition "
        "focus:outline-none focus-visible:ring-2 focus-visible:ring-slate-400 focus-visible:ring-offset-2 "
        "disabled:cursor-not-allowed disabled:opacity-50 "
        + ("px-2.5 py-1 text-sm " if size == "sm" else "px-5 py-2.5 text-base " if size == "lg" else "px-4 py-2 text-sm ")
        + (
            "border border-slate-300 bg-white text-slate-900 hover:bg-slate-50"
            if variant == "secondary"
            else "bg-red-600 text-white hover:bg-red-700"
            if variant == "danger"
            else "text-slate-700 hover:bg-slate-100"
            if variant == "ghost"
            else "bg-slate-900 text-white hover:bg-slate-700"
        ),
    )


@component
def Badge(label: str, tone: str = "slate"):
    """A small label. `tone` is "slate", "green", "amber", "red" or "blue"."""
    return span(
        label,
        className="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium "
        + (
            "bg-green-100 text-green-800"
            if tone == "green"
            else "bg-amber-100 text-amber-800"
            if tone == "amber"
            else "bg-red-100 text-red-800"
            if tone == "red"
            else "bg-blue-100 text-blue-800"
            if tone == "blue"
            else "bg-slate-100 text-slate-700"
        ),
    )


@component
def Card(title: str = "", children=None, description: str = ""):
    """A panel. The title and description are optional; `children` go below."""
    return div(
        className="flex flex-col gap-4 rounded-xl border border-slate-200 bg-white p-6 shadow-sm",
        children=[
            div(
                className="flex flex-col gap-1",
                children=[
                    h3(title, className="text-base font-semibold text-slate-900"),
                    p(description, className="text-sm text-slate-500") if description else None,
                ],
            )
            if title
            else None,
            children,
        ],
    )


@component
def Stack(children=None, gap: str = "md", horizontal: bool = False):
    """Lays its children out in a column, or a row with `horizontal=True`.
    `gap` is "sm", "md" or "lg"."""
    return div(
        children,
        className="flex "
        + ("flex-row flex-wrap items-center " if horizontal else "flex-col ")
        + ("gap-2" if gap == "sm" else "gap-6" if gap == "lg" else "gap-4"),
    )


@component
def TextField(
    value: str,
    on_input: Callable[[str], None],
    label: str = "",
    placeholder: str = "",
    type: str = "text",
    hint: str = "",
):
    """A text box with an optional label and hint. `on_input` receives the
    text on every keystroke."""
    return div(
        className="flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-slate-700") if label else None,
            input(
                type=type,
                value=value,
                placeholder=placeholder,
                aria_label=label,
                on_input=on_input,
                className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 "
                "placeholder:text-slate-400 focus:border-slate-500 focus:outline-none "
                "focus:ring-2 focus:ring-slate-200",
            ),
            span(hint, className="text-xs text-slate-500") if hint else None,
        ],
    )


@component
def Checkbox(checked: bool, on_change: Callable[[bool], None], label: str):
    """A checkbox with its label. Clicking the label toggles it too."""
    return div(
        className="flex items-center gap-2",
        children=[
            input(
                type="checkbox",
                checked=checked,
                aria_label=label,
                on_change=on_change,
                className="h-4 w-4 rounded border-slate-300 accent-slate-900",
            ),
            span(
                label,
                className="cursor-pointer select-none text-sm text-slate-700",
                on_click=lambda: on_change(not checked),
            ),
        ],
    )


@component
def Switch(checked: bool, on_change: Callable[[bool], None], label: str = ""):
    """An on/off switch. `on_change` receives the new state."""
    return button(
        type="button",
        role="switch",
        aria_checked="true" if checked else "false",
        aria_label=label,
        on_click=lambda: on_change(not checked),
        className="relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition "
        "focus:outline-none focus-visible:ring-2 focus-visible:ring-slate-400 focus-visible:ring-offset-2 "
        + ("bg-slate-900" if checked else "bg-slate-300"),
        children=[
            span(
                className="inline-block h-5 w-5 rounded-full bg-white shadow transition "
                + ("translate-x-5" if checked else "translate-x-0.5"),
            ),
        ],
    )


@component
def Select(value: str, options: list, on_change: Callable[[str], None], label: str = ""):
    """A drop-down of `options`, a list of strings. `on_change` receives the
    option picked."""
    return div(
        className="flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-slate-700") if label else None,
            select(
                value=value,
                aria_label=label,
                on_change=on_change,
                className="rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 "
                "focus:border-slate-500 focus:outline-none focus:ring-2 focus:ring-slate-200",
                children=[option(choice, value=choice, key=choice) for choice in options],
            ),
        ],
    )


@component
def Tabs(tabs: list, selected: str, on_select: Callable[[str], None]):
    """A row of tabs, a list of strings. `on_select` receives the tab clicked;
    show its content yourself, e.g. `Panel() if tab == "Panel" else None`."""
    return div(
        role="tablist",
        className="inline-flex gap-1 self-start rounded-lg bg-slate-100 p-1",
        children=[
            button(
                tab,
                key=tab,
                type="button",
                role="tab",
                aria_selected="true" if tab == selected else "false",
                on_click=lambda: on_select(tab),
                className="rounded-md px-3 py-1.5 text-sm font-medium transition "
                + ("bg-white text-slate-900 shadow-sm" if tab == selected else "text-slate-600 hover:text-slate-900"),
            )
            for tab in tabs
        ],
    )


@component
def Alert(title: str, children=None, tone: str = "info"):
    """A message box. `tone` is "info", "success", "warning" or "error"."""
    return div(
        role="alert",
        className="flex flex-col gap-1 rounded-lg border px-4 py-3 text-sm "
        + (
            "border-green-200 bg-green-50 text-green-900"
            if tone == "success"
            else "border-amber-200 bg-amber-50 text-amber-900"
            if tone == "warning"
            else "border-red-200 bg-red-50 text-red-900"
            if tone == "error"
            else "border-blue-200 bg-blue-50 text-blue-900"
        ),
        children=[strong(title, className="font-semibold"), div(children)],
    )


@component
def Spinner(label: str = "Loading"):
    """A spinning indicator with a label, for while something loads. Screen
    readers announce the label."""
    return div(
        role="status",
        aria_label=label,
        className="inline-flex items-center gap-2 text-sm text-slate-500",
        children=[
            span(className="h-4 w-4 animate-spin rounded-full border-2 border-slate-300 border-t-slate-900"),
            span(label),
        ],
    )


@component
def Toast(message: str, on_close: Callable[[], None], seconds: float = 3, tone: str = "info"):
    """A message in the corner of the screen that closes itself after
    `seconds`, or when its close button is clicked. `tone` is "info",
    "success" or "error". Show it conditionally and hide it in `on_close`::

        Toast("Saved", on_close=lambda: set_saved(False)) if saved else None
    """
    after(seconds, lambda: on_close())
    return div(
        role="status",
        className="fixed bottom-6 right-6 z-50 flex items-center gap-3 rounded-lg px-4 py-3 text-sm text-white shadow-lg "
        + (
            "bg-green-600"
            if tone == "success"
            else "bg-red-600"
            if tone == "error"
            else "bg-slate-900"
        ),
        children=[
            span(message),
            button(
                "×",
                type="button",
                aria_label="Close",
                on_click=on_close,
                className="rounded px-1 text-base leading-none text-white/80 hover:text-white",
            ),
        ],
    )


@component
def AsyncView(loading: bool, error: Optional[str] = None, children=None, label: str = "Loading"):
    """What to show while data loads: a Spinner while `loading`, an Alert if
    there is an `error`, and `children` once it has arrived. Made for the
    three values `fetch` gives::

        users, loading, error = fetch("/api/users")
        AsyncView(loading, error, children=ul([li(u["name"], key=u["id"]) for u in users]))
    """
    return div(
        children=[
            Spinner(label)
            if loading
            else Alert("Something went wrong", tone="error", children=p(error))
            if error
            else div(children),
        ],
    )
