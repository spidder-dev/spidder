# Generated from https://github.com/spidder-dev/components (b1e4056)
# by its tools/bundle.py. Change the components there, not here: this
# file is made from them.
"""spidder.ui — components that look good with no styling of your own.

    from spidder.ui import Button, Card, Dialog, Menu, Table

These are ordinary spidder components, written in the same Python you write.
The compiler ships them and compiles them with your app, so each call is
checked like any other (a wrong prop is a compile error at your line), and a
release build includes only the ones you use.

They are developed at https://github.com/spidder-dev/components, one file
each, and contributions are welcome there.

Components: Button, Badge, Avatar, Card, Stack, Icon, TextField, Checkbox,
Switch, Select, Tabs, Alert, Spinner, Skeleton, Progress, Toast, AsyncView,
Dialog, Menu, Table and TableCell, FilePicker, MultiFilePicker and
FileThumbnail.

The look: zinc greys with one accent colour (near-black unless you set
`accent` under `[tool.spidder]`), surfaces lifted by a
hairline edge and two soft shadows, tinted icon tiles, and dark glass toasts.
Motion is short and has a purpose: a sweep of light across a primary button,
a switch that springs, a dialog that settles into place. It all stops for
people who ask their system to reduce motion.

Every control has a visible focus ring for keyboard users, the ARIA roles
screen readers need, and keyboard support (Escape closes a dialog or menu,
arrow keys move through a menu).

Every component takes `className=`, Tailwind classes of your own. One that
sets what the component already sets replaces it, whatever order Tailwind
writes its CSS in; the rest are added::

    Button("Save", className="bg-emerald-600 rounded-full px-6")   # a green pill
    Card("Plan", className="p-8 ring-2 ring-amber-400")

It goes on the element you would want to restyle: the outer element of most
components, the text box of a TextField or Select, the panel of a Dialog,
and the button of a Menu. To change the accent everywhere at once, set
`accent` under `[tool.spidder]` in `pyproject.toml`.

They are styled with Tailwind classes, written out in full so a production
build finds every one."""

from __future__ import annotations

from typing import Callable, Optional

from spidder import (
    after,
    merge_classes,
    Element,
    button,
    circle,
    component,
    dialog,
    div,
    h2,
    h3,
    img,
    input,
    kbd,
    li,
    option,
    p,
    path,
    preview,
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
    ul,
)

# The focus ring every control shares: a soft halo in the accent, only for keyboard
# focus (a mouse click does not show it).
ACCENT_RING = "focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-accent/50"

# The raised surface cards, tables and menus share: a hairline edge and two
# soft shadows, one close and one wide.
SURFACE = (
    "bg-white ring-1 ring-zinc-950/[0.07] "
    "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_8px_24px_-8px_rgb(24_24_27/0.08)]"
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
    "upload": "M7 17.5A4.5 4.5 0 0 1 6.3 8.55 6 6 0 0 1 17.75 9.1 4 4 0 0 1 17 17.5M12 12v8M9 15l3-3 3 3",
    "file": "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5",
    "image": "M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM4 16l4.5-4.5 3.5 3.5 2.5-2.5L20 18M15.5 8.5v.01",
    "more": "M5 12h.01M12 12h.01M19 12h.01",
    "calendar": "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
}

# Avatar colours, picked from the name so a person keeps theirs.
AVATAR_TONES = [
    "bg-linear-to-br from-zinc-600 to-zinc-900",
    "bg-linear-to-br from-emerald-400 to-teal-500",
    "bg-linear-to-br from-amber-400 to-orange-500",
    "bg-linear-to-br from-sky-400 to-blue-500",
    "bg-linear-to-br from-rose-400 to-pink-500",
    "bg-linear-to-br from-lime-500 to-green-600",
]


@component
def Icon(name: str, size: str = "md", className: str = ""):
    """An icon from the set in `ICONS`, drawn in the current text colour:
    check, x, plus, minus, chevron-down/up/left/right, chevrons-up-down,
    arrow-right, info, success, warning, error, search, mail, user, settings,
    edit, copy, trash, download, upload, file, image, more, calendar. `size` is "sm", "md" or "lg"."""
    return svg(
        view_box="0 0 24 24",
        fill="none",
        stroke="currentColor",
        stroke_width="2",
        stroke_linecap="round",
        stroke_linejoin="round",
        aria_hidden="true",
        className=merge_classes(
            "shrink-0 " + ("size-3.5" if size == "sm" else "size-5" if size == "lg" else "size-4"), className
        ),
        children=[path(d=ICONS.get(name, ""))],
    )


@component
def Spinner(label: str = "Loading", size: str = "md", variant: str = "ring", className: str = ""):
    """A loading indicator with a label, for while something loads. Screen
    readers announce the label; `label=""` shows the indicator alone.
    `variant` is "ring" (a spinning arc) or "dots" (three dots bouncing in a
    wave). With reduced motion the dots pulse gently instead."""
    return div(
        role="status",
        aria_label=label if label else "Loading",
        className=merge_classes(
            "inline-flex items-center gap-2.5 text-sm text-zinc-500", className
        ),
        children=[
            span(
                aria_hidden="true",
                className="inline-flex items-center "
                + ("h-3.5 gap-0.5" if size == "sm" else "h-6 gap-1.5" if size == "lg" else "h-4 gap-1"),
                children=[
                    span(
                        key=delay,
                        className="rounded-full bg-accent animate-spidder-dots "
                        "motion-reduce:animate-pulse "
                        + delay
                        + (" size-1" if size == "sm" else " size-2.5" if size == "lg" else " size-1.5"),
                    )
                    for delay in ["[animation-delay:-0.32s]", "[animation-delay:-0.16s]", "[animation-delay:0s]"]
                ],
            )
            if variant == "dots"
            else svg(
                view_box="0 0 24 24",
                fill="none",
                aria_hidden="true",
                className="animate-spin text-accent motion-reduce:animate-[spin_3s_linear_infinite] "
                + ("size-3.5" if size == "sm" else "size-6" if size == "lg" else "size-4"),
                children=[
                    circle(cx="12", cy="12", r="9", stroke="currentColor", stroke_width="3", className="opacity-15"),
                    path(d="M21 12a9 9 0 0 0-9-9", stroke="currentColor", stroke_width="3", stroke_linecap="round"),
                ],
            ),
            span(label) if label else None,
        ],
    )


@component
def Skeleton(width: str = "100%", height: str = "1rem", round: bool = False, className: str = ""):
    """A shimmering placeholder in the shape of content that is still
    loading, e.g. `Skeleton("60%")` for a line of text or
    `Skeleton("2.5rem", "2.5rem", round=True)` for an avatar. Hidden from
    screen readers: announce the loading with a `Spinner` or the page."""
    return span(
        aria_hidden="true",
        style=f"width: {width}; height: {height}",
        className=merge_classes(
            "block bg-[linear-gradient(90deg,var(--color-zinc-100)_0%,var(--color-zinc-200)_50%,"
        "var(--color-zinc-100)_100%)] bg-size-[200%_100%] animate-spidder-shimmer motion-reduce:animate-none "
        + ("rounded-full" if round else "rounded-md"), className
        ),
    )


@component
def Progress(value: float, label: str = "", tone: str = "accent", className: str = ""):
    """A progress bar for `value`, from 0 to 100, with an optional label and
    the percentage above it. `tone` is "accent" or "green" (done)."""
    shown = min(max(value, 0), 100)
    return div(
        className=merge_classes(
            "flex w-full flex-col gap-2", className
        ),
        children=[
            div(
                className="flex items-center justify-between text-sm",
                children=[
                    span(label, className="font-medium text-zinc-800"),
                    span(f"{round(shown)}%", className="text-zinc-500 tabular-nums"),
                ],
            )
            if label
            else None,
            div(
                role="progressbar",
                aria_label=label if label else "Progress",
                aria_valuemin="0",
                aria_valuemax="100",
                aria_valuenow=str(round(shown)),
                className="relative h-2 w-full overflow-hidden rounded-full bg-zinc-950/[0.06] "
                "inset-shadow-[0_1px_2px_rgb(24_24_27/0.08)]",
                children=[
                    div(
                        style=f"width: {shown}%",
                        className="relative h-full overflow-hidden rounded-full transition-[width] duration-500 ease-out "
                        "motion-reduce:transition-none "
                        + (
                            "bg-linear-to-r from-emerald-400 to-teal-500"
                            if tone == "green"
                            else "bg-accent"
                        ),
                        children=[
                            span(
                                className="absolute inset-0 bg-[linear-gradient(90deg,transparent,rgb(255_255_255/0.4),"
                                "transparent)] bg-size-[200%_100%] animate-spidder-shimmer motion-reduce:hidden"
                            )
                        ],
                    ),
                ],
            ),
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
    className: str = "",
):
    """A button. `variant` is "primary", "secondary", "soft", "ghost",
    "danger" or "beam" (light travels round its border: for the one action
    a page is about, used sparingly); `size` is "sm", "md" or "lg". `icon` names an `Icon` shown
    before the label, `end_icon` one after it (`"chevron-down"`, say).
    `loading=True` shows a spinner and disables it, e.g. `loading=saving`
    with `save, saving, error = post(...)`. `type="submit"` submits its form.

    Primary and danger buttons catch a sweep of light on hover."""
    return button(
        type=type,
        disabled=disabled or loading,
        aria_busy="true" if loading else None,
        on_click=on_click,
        className=merge_classes(
            "group/button relative isolate inline-flex w-fit shrink-0 cursor-pointer items-center "
        "justify-center gap-2 overflow-hidden font-medium whitespace-nowrap transition duration-150 ease-out "
        "select-none active:translate-y-px disabled:pointer-events-none disabled:opacity-50 "
        "motion-reduce:transition-none motion-reduce:active:translate-y-0 " + ACCENT_RING + " "
        + ("h-8 rounded-lg px-3 text-xs " if size == "sm" else "h-11 rounded-xl px-5 text-base " if size == "lg" else "h-9 rounded-lg px-3.5 text-sm ")
        + (
            "bg-white text-zinc-800 ring-1 ring-zinc-950/10 shadow-[0_1px_2px_rgb(24_24_27/0.06)] "
            "hover:bg-zinc-50 hover:text-zinc-950 hover:ring-zinc-950/15"
            if variant == "secondary"
            else "bg-accent-soft text-accent-ink ring-1 ring-inset ring-accent/10 hover:bg-accent/10"
            if variant == "soft"
            else "text-zinc-600 hover:bg-zinc-950/5 hover:text-zinc-950"
            if variant == "ghost"
            else "border border-transparent font-semibold text-zinc-900 animate-spidder-beam "
            "[background:linear-gradient(white,white)_padding-box,conic-gradient(from_var(--spidder-angle),"
            "var(--color-zinc-200)_0%,var(--color-zinc-200)_55%,var(--color-accent-light)_75%,"
            "var(--color-accent)_88%,var(--color-zinc-200)_100%)_border-box] "
            "shadow-md shadow-accent/15 hover:shadow-lg hover:shadow-accent/20 "
            "motion-reduce:animate-none"
            if variant == "beam"
            else "bg-red-600 bg-linear-to-b from-white/15 to-transparent text-white ring-1 ring-red-700/70 "
            "inset-shadow-[0_1px_0_rgb(255_255_255/0.22)] "
            "shadow-[0_1px_2px_rgb(127_29_29/0.25),0_6px_16px_-6px_rgb(220_38_38/0.55)] "
            "hover:bg-red-500 " + "before:absolute before:inset-0 before:-z-10 before:-translate-x-full "
            "before:bg-linear-to-r before:from-transparent before:via-white/25 before:to-transparent "
            "before:transition-transform before:duration-700 hover:before:translate-x-full motion-reduce:before:hidden"
            if variant == "danger"
            else "bg-accent bg-linear-to-b from-white/15 to-transparent text-accent-contrast ring-1 ring-accent-strong "
            "inset-shadow-[0_1px_0_rgb(255_255_255/0.18)] shadow-md shadow-accent/25 "
            "hover:shadow-lg hover:shadow-accent/30 "
            "before:absolute before:inset-0 before:-z-10 before:-translate-x-full "
            "before:bg-linear-to-r before:from-transparent before:via-white/25 before:to-transparent "
            "before:transition-transform before:duration-700 hover:before:translate-x-full motion-reduce:before:hidden"
        ), className
        ),
        children=[
            Spinner("", size="sm") if loading else Icon(icon, size="sm" if size == "sm" else "md") if icon else None,
            span(label),
            span(
                className="-mr-1 opacity-60 transition-transform duration-150 group-hover/button:translate-x-0.5",
                children=[Icon(end_icon, size="sm")],
            )
            if end_icon
            else None,
        ],
    )


@component
def Badge(label: str, tone: str = "slate", dot: bool = False, className: str = ""):
    """A small label. `tone` is "slate", "green", "amber", "red", "blue" or
    "indigo"; `dot=True` adds a status dot (a green one gently pulses, for
    something live)."""
    return span(
        className=merge_classes(
            "inline-flex w-fit items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium "
        "whitespace-nowrap ring-1 ring-inset "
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
        ), className
        ),
        children=[
            span(
                className="relative flex size-1.5",
                children=[
                    span(
                        className="absolute inline-flex size-full animate-ping rounded-full bg-emerald-400 opacity-60 "
                        "motion-reduce:hidden"
                    )
                    if tone == "green"
                    else None,
                    span(
                        className="relative inline-flex size-1.5 rounded-full "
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
                    ),
                ],
            )
            if dot
            else None,
            span(label),
        ],
    )


@component
def Avatar(name: str, size: str = "md", className: str = ""):
    """A person's initials in a coloured circle. The colour comes from the
    name, so the same person always gets the same one. `size` is "sm", "md"
    or "lg"."""
    initials = "".join([part[0] for part in name.split()][:2]).upper()
    # Spread over the colours by the initials and the length, so two names
    # of the same length rarely share one.
    letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    tone = (letters.find(initials[:1]) + letters.find(initials[-1:]) + len(name)) % 6
    return span(
        initials,
        role="img",
        aria_label=name,
        title=name,
        className=merge_classes(
            "inline-flex shrink-0 items-center justify-center rounded-full font-semibold text-white "
        "ring-2 ring-white shadow-[0_1px_2px_rgb(24_24_27/0.15)] "
        + ("size-7 text-[11px] " if size == "sm" else "size-12 text-base " if size == "lg" else "size-9 text-sm ")
        + AVATAR_TONES[tone], className
        ),
    )


@component
def Card(title: str = "", children=None, description: str = "", icon: str = "", highlight: bool = False, className: str = ""):
    """A panel. The title, description and `icon` (an `Icon` name, shown in a
    tinted tile beside the title) are optional; `children` go below.
    `highlight=True` sends light round its border and gives it a soft glow,
    to set one card apart, such as the plan you recommend."""
    return div(
        className=merge_classes(
            "flex flex-col gap-6 rounded-2xl p-6 "
        + (
            "border border-transparent animate-spidder-beam motion-reduce:animate-none "
            "[background:linear-gradient(white,white)_padding-box,conic-gradient(from_var(--spidder-angle),"
            "var(--color-zinc-200)_0%,var(--color-zinc-200)_50%,var(--color-accent-light)_72%,"
            "var(--color-accent)_86%,var(--color-zinc-200)_100%)_border-box] "
            "shadow-xl shadow-accent/10"
            if highlight
            else SURFACE
        ), className
        ),
        children=[
            div(
                className="flex items-start gap-3.5",
                children=[
                    span(
                        className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent-ink "
                        "ring-1 ring-inset ring-accent/10",
                        children=[Icon(icon, size="lg")],
                    )
                    if icon
                    else None,
                    div(
                        className="flex flex-col gap-1",
                        children=[
                            h3(title, className="text-base font-semibold tracking-tight text-zinc-950"),
                            p(description, className="text-sm text-zinc-500") if description else None,
                        ],
                    ),
                ],
            )
            if title
            else None,
            children,
        ],
    )


@component
def Stack(children=None, gap: str = "md", horizontal: bool = False, justify: str = "start", className: str = ""):
    """Lays its children out in a column, or a row with `horizontal=True`.
    `gap` is "sm", "md" or "lg"; `justify` is "start", "center", "end" or
    "between", e.g. `Stack(horizontal=True, justify="end")` for a row of
    buttons at the bottom of a dialog."""
    return div(
        children,
        className=merge_classes(
            "flex "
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
        ), className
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
    className: str = "",
):
    """A text box with an optional label, hint and leading `icon`. `on_input`
    receives the text on every keystroke. `error` shows the box in red with
    the message under it, in place of the hint."""
    return label(
        className="group/field flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-zinc-800") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    span(
                        className="pointer-events-none absolute left-3 transition-colors duration-150 "
                        + ("text-red-400" if error else "text-zinc-400 group-focus-within/field:text-accent-ink"),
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
                        className=merge_classes(
            "h-10 w-full rounded-lg bg-white px-3 text-sm text-zinc-950 "
                        "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset transition duration-150 "
                        "placeholder:text-zinc-400 focus:outline-4 focus:outline-offset-0 "
                        + ("pl-9.5 " if icon else "")
                        + (
                            "ring-red-300 focus:ring-red-500 focus:outline-red-500/15"
                            if error
                            else "ring-zinc-950/12 hover:ring-zinc-950/20 focus:ring-accent focus:outline-accent/10"
                        ), className
        ),
                    ),
                ],
            ),
            span(
                className="flex items-center gap-1.5 text-xs font-medium text-red-600",
                children=[Icon("error", size="sm"), span(error)],
            )
            if error
            else span(hint, className="text-xs text-zinc-500")
            if hint
            else None,
        ],
    )


@component
def Checkbox(checked: bool, on_change: Callable[[bool], None], label: str, description: str = "", disabled: bool = False, className: str = ""):
    """A checkbox with its label, and an optional description under it.
    Clicking anywhere on it toggles it; it is a real checkbox underneath, so
    keyboards and forms treat it as one.
    `disabled` locks it as it is: it is dimmed, and neither mouse nor keyboard can toggle it."""
    return label(
        className=merge_classes(
            "group flex w-fit items-start gap-3 select-none "
            + ("cursor-not-allowed opacity-50" if disabled else "cursor-pointer"),
            className,
        ),
        children=[
            input(
                type="checkbox",
                checked=checked,
                aria_label=label,
                disabled=disabled,
                on_change=on_change,
                className="peer sr-only",
            ),
            span(
                className="mt-px flex size-[18px] shrink-0 items-center justify-center rounded-[6px] "
                "transition duration-150 peer-focus-visible:outline-3 "
                "peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent/50 "
                "motion-reduce:transition-none "
                + ("" if disabled else "group-active:scale-90 ")
                + (
                    "bg-accent bg-linear-to-b from-white/15 to-transparent text-accent-contrast ring-1 ring-accent-strong "
                    "inset-shadow-[0_1px_0_rgb(255_255_255/0.18)] shadow-sm shadow-accent/30"
                    if checked
                    else "bg-white text-transparent ring-1 ring-zinc-950/15 shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                    + ("" if disabled else "group-hover:ring-accent/40")
                ),
                children=[
                    span(
                        className="transition duration-200 ease-[cubic-bezier(.34,1.56,.64,1)] "
                        + ("scale-100 rotate-0 opacity-100" if checked else "scale-0 -rotate-45 opacity-0"),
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
def Switch(checked: bool, on_change: Callable[[bool], None], label: str = "", description: str = "", disabled: bool = False, className: str = ""):
    """An on/off switch, with its label beside it. `on_change` receives the
    new state; clicking the label toggles it too. Its knob stretches while
    pressed and springs across.
    `disabled` locks it as it is: it is dimmed, and neither mouse, keyboard nor
    a click on the label can toggle it."""
    return div(
        className=merge_classes(
            "flex w-fit items-start gap-3" + (" cursor-not-allowed opacity-50" if disabled else ""), className
        ),
        children=[
            button(
                type="button",
                role="switch",
                aria_checked="true" if checked else "false",
                aria_label=label,
                disabled=disabled,
                on_click=lambda: on_change(not checked) if not disabled else None,
                className="group/switch relative mt-px inline-flex h-6 w-11 shrink-0 items-center "
                + ("cursor-not-allowed " if disabled else "cursor-pointer ")
                + "rounded-full p-0.5 transition-colors duration-200 ease-out motion-reduce:transition-none " + ACCENT_RING + " "
                + (
                    "bg-accent inset-shadow-[0_1px_2px_rgb(0_0_0/0.25)] "
                    "justify-end"
                    if checked
                    else "bg-zinc-200 inset-shadow-[0_1px_2px_rgb(0_0_0/0.1)] justify-start"
                    + ("" if disabled else " hover:bg-zinc-300")
                ),
                children=[
                    span(
                        className="h-5 w-5 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.25),0_1px_1px_rgb(0_0_0/0.06)] "
                        "transition-all duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] motion-reduce:transition-none"
                        + ("" if disabled else " group-active/switch:w-6"),
                    ),
                ],
            ),
            span(
                className="flex flex-col gap-0.5 select-none " + ("cursor-not-allowed" if disabled else "cursor-pointer"),
                on_click=lambda: on_change(not checked) if not disabled else None,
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
def Select(value: str, options: list, on_change: Callable[[str], None], label: str = "", className: str = ""):
    """A drop-down of `options`, a list of strings. `on_change` receives the
    option picked."""
    return label(
        className="group/field flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-zinc-800") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    select(
                        value=value,
                        aria_label=label,
                        on_change=on_change,
                        className=merge_classes(
            "h-10 w-full cursor-pointer appearance-none rounded-lg bg-white pr-9 pl-3 text-sm "
                        "text-zinc-950 shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset ring-zinc-950/12 "
                        "transition duration-150 hover:ring-zinc-950/20 focus:outline-4 focus:outline-offset-0 "
                        "focus:outline-accent/10 focus:ring-accent", className
        ),
                        children=[option(choice, value=choice, key=choice) for choice in options],
                    ),
                    span(
                        className="pointer-events-none absolute right-2.5 text-zinc-400 transition-colors "
                        "group-focus-within/field:text-accent-ink",
                        children=[Icon("chevrons-up-down")],
                    ),
                ],
            ),
        ],
    )


@component
def Tabs(tabs: list, selected: str, on_select: Callable[[str], None], variant: str = "pills", className: str = ""):
    """A row of tabs, a list of strings. `on_select` receives the tab clicked;
    show its content yourself, e.g. `Panel() if tab == "Panel" else None`.
    `variant` is "pills" (a segmented control) or "underline"."""
    return div(
        role="tablist",
        className=(
            merge_classes(
            "flex gap-2 border-b border-zinc-950/10"
            if variant == "underline"
            else "inline-flex w-fit gap-1 rounded-xl bg-zinc-950/[0.04] p-1 ring-1 ring-inset ring-zinc-950/[0.04]", className
        )
        ),
        children=[
            button(
                tab,
                key=tab,
                type="button",
                role="tab",
                aria_selected="true" if tab == selected else "false",
                on_click=lambda: on_select(tab),
                className="relative cursor-pointer text-sm font-medium transition duration-150 "
                "motion-reduce:transition-none " + ACCENT_RING + " "
                + (
                    (
                        "mb-[-1px] rounded-t-md px-3 pt-1.5 pb-3 after:absolute after:inset-x-2 after:bottom-0 "
                        "after:h-0.5 after:rounded-full after:transition "
                        + (
                            "text-zinc-950 after:bg-accent"
                            if tab == selected
                            else "text-zinc-500 after:bg-transparent hover:text-zinc-800 hover:after:bg-zinc-300"
                        )
                    )
                    if variant == "underline"
                    else (
                        "rounded-lg px-3.5 py-1.5 "
                        + (
                            "bg-white text-zinc-950 ring-1 ring-zinc-950/[0.06] "
                            "shadow-[0_1px_2px_rgb(24_24_27/0.08),0_2px_6px_-2px_rgb(24_24_27/0.06)]"
                            if tab == selected
                            else "text-zinc-500 hover:bg-white/60 hover:text-zinc-900"
                        )
                    )
                ),
            )
            for tab in tabs
        ],
    )


@component
def Alert(title: str, children=None, tone: str = "info", className: str = ""):
    """A message box with an icon. `tone` is "info", "success", "warning" or
    "error"."""
    return div(
        role="alert",
        className=merge_classes(
            "relative flex gap-3.5 overflow-hidden rounded-xl bg-white p-4 text-sm ring-1 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04)] "
        + (
            "bg-linear-to-r from-emerald-50 via-white to-white ring-emerald-600/15"
            if tone == "success"
            else "bg-linear-to-r from-amber-50 via-white to-white ring-amber-600/20"
            if tone == "warning"
            else "bg-linear-to-r from-red-50 via-white to-white ring-red-600/15"
            if tone == "error"
            else "bg-linear-to-r from-sky-50 via-white to-white ring-sky-600/15"
        ), className
        ),
        children=[
            span(
                className="absolute inset-y-0 left-0 w-1 "
                + (
                    "bg-emerald-500"
                    if tone == "success"
                    else "bg-amber-500"
                    if tone == "warning"
                    else "bg-red-500"
                    if tone == "error"
                    else "bg-sky-500"
                ),
            ),
            span(
                className="flex size-8 shrink-0 items-center justify-center rounded-lg ring-1 ring-inset "
                + (
                    "bg-emerald-100 text-emerald-600 ring-emerald-600/15"
                    if tone == "success"
                    else "bg-amber-100 text-amber-600 ring-amber-600/20"
                    if tone == "warning"
                    else "bg-red-100 text-red-600 ring-red-600/15"
                    if tone == "error"
                    else "bg-sky-100 text-sky-600 ring-sky-600/15"
                ),
                children=[Icon(tone if tone == "success" or tone == "warning" or tone == "error" else "info")],
            ),
            div(
                className="flex flex-col gap-1 pt-1",
                children=[
                    span(title, className="font-semibold text-zinc-950"),
                    div(children, className="text-zinc-600"),
                ],
            ),
        ],
    )


@component
def Toast(message: str, on_close: Callable[[], None], seconds: float = 3, tone: str = "info", title: str = "", className: str = ""):
    """A message in the corner of the screen that closes itself after
    `seconds` (a thin bar shows the time left), or when its close button is
    clicked. `tone` is "info", "success" or "error". Show it conditionally
    and hide it in `on_close`::

        Toast("Saved", on_close=lambda: set_saved(False)) if saved else None
    """
    after(seconds, lambda: on_close())
    return div(
        role="status",
        className=merge_classes(
            "fixed right-6 bottom-6 z-50 flex w-84 items-start gap-3 overflow-hidden rounded-2xl "
        "bg-zinc-900/95 p-4 text-sm text-white ring-1 ring-white/10 backdrop-blur-md "
        "shadow-[0_16px_40px_-12px_rgb(0_0_0/0.45)] transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] "
        "starting:translate-y-4 starting:scale-95 starting:opacity-0 motion-reduce:transition-none", className
        ),
        children=[
            span(
                className="flex size-7 shrink-0 items-center justify-center rounded-full ring-1 "
                + (
                    "bg-emerald-400/15 text-emerald-400 ring-emerald-400/30"
                    if tone == "success"
                    else "bg-red-400/15 text-red-400 ring-red-400/30"
                    if tone == "error"
                    else "bg-white/10 text-zinc-200 ring-white/20"
                ),
                children=[Icon("check" if tone == "success" else "x" if tone == "error" else "info", size="sm")],
            ),
            div(
                className="flex flex-1 flex-col gap-0.5 pt-0.5",
                children=[
                    span(title, className="font-semibold text-white") if title else None,
                    span(message, className="text-zinc-400" if title else "font-medium text-white"),
                ],
            ),
            button(
                type="button",
                aria_label="Close",
                on_click=on_close,
                className="-m-1 cursor-pointer rounded-md p-1 text-zinc-500 transition hover:bg-white/10 hover:text-white "
                + ACCENT_RING,
                children=[Icon("x")],
            ),
            div(
                style=f"transition-duration: {seconds}s",
                className="absolute inset-x-0 bottom-0 h-0.5 origin-left scale-x-0 transition-transform ease-linear "
                "starting:scale-x-100 "
                + (
                    "bg-linear-to-r from-emerald-400 to-teal-300"
                    if tone == "success"
                    else "bg-linear-to-r from-red-400 to-rose-300"
                    if tone == "error"
                    else "bg-linear-to-r from-white/70 to-white/30"
                ),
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
    className: str = "",
):
    """What to show while data loads: a Spinner while `loading`, an Alert if
    there is an `error` (with a Retry button if you pass `on_retry`), and
    `children` once it has arrived. Made for the values `fetch` gives::

        users, loading, error, reload = fetch("/api/users")
        AsyncView(loading, error, on_retry=reload, children=ul([li(u["name"], key=u["id"]) for u in users]))
    """
    return div(
        className=merge_classes("", className),
        children=[
            div(className="flex justify-center py-8", children=[Spinner(label, variant="dots")])
            if loading
            else Alert(
                "Something went wrong",
                tone="error",
                children=div(
                    className="flex flex-col items-start gap-3",
                    children=[
                        p(error),
                        Button("Try again", on_click=on_retry, variant="secondary", size="sm", icon="arrow-right")
                        if on_retry
                        else None,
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
    icon: str = "",
    tone: str = "default",
    className: str = "",
):
    """A window over the page. Show it conditionally, and hide it in
    `on_close`, which runs on its close button, on Escape and on a click
    outside it::

        Dialog("Delete project?", on_close=lambda: set_asking(False), children=[...]) if asking else None

    While it is open, focus stays inside it and the page behind cannot be
    clicked or tabbed to; when it closes, focus returns to where it was.
    `size` is "sm", "md" or "lg". `icon` (an `Icon` name) is shown in a
    glowing badge beside the title; `tone="danger"` makes it red, for
    something that cannot be undone."""
    return dialog(
        modal=True,
        aria_label=title,
        on_close=on_close,
        className="fixed inset-0 m-0 h-dvh max-h-none w-full max-w-none overflow-y-auto bg-transparent p-0 "
        "backdrop:bg-transparent",
        children=[
            div(
                on_click=on_close,
                className="fixed inset-0 bg-zinc-950/40 backdrop-blur-sm transition-opacity duration-200 "
                "starting:opacity-0 motion-reduce:transition-none",
            ),
            div(
                className="pointer-events-none relative flex min-h-full items-center justify-center p-4",
                children=[
                    # Focus lands on the panel when it opens, not on its first
                    # button, so no focus ring appears until Tab is pressed.
                    div(
                        tabindex="-1",
                        autofocus=True,
                        className=merge_classes(
            "pointer-events-auto relative flex w-full flex-col gap-6 rounded-2xl bg-white p-6 "
                        "focus:outline-none "
                        "ring-1 ring-zinc-950/10 shadow-[0_24px_64px_-16px_rgb(24_24_27/0.4)] transition duration-300 "
                        "ease-[cubic-bezier(.34,1.56,.64,1)] starting:translate-y-3 starting:scale-95 starting:opacity-0 "
                        "motion-reduce:transition-none "
                        + ("max-w-sm" if size == "sm" else "max-w-2xl" if size == "lg" else "max-w-md"), className
        ),
                        children=[
                            div(
                                className="flex items-start gap-4 pr-8",
                                children=[
                                    span(
                                        className="flex size-10 shrink-0 items-center justify-center rounded-full ring-8 "
                                        + (
                                            "bg-red-100 text-red-600 ring-red-50"
                                            if tone == "danger"
                                            else "bg-accent-soft text-accent-ink ring-accent/5"
                                        ),
                                        children=[Icon(icon, size="lg")],
                                    )
                                    if icon
                                    else None,
                                    div(
                                        className="flex flex-col gap-1.5 " + ("pt-1" if icon else ""),
                                        children=[
                                            h2(title, className="text-lg font-semibold tracking-tight text-zinc-950"),
                                            p(description, className="text-sm/6 text-zinc-500") if description else None,
                                        ],
                                    ),
                                ],
                            ),
                            button(
                                type="button",
                                aria_label="Close",
                                on_click=on_close,
                                className="absolute top-4 right-4 cursor-pointer rounded-lg p-1.5 text-zinc-400 transition "
                                "hover:rotate-90 hover:bg-zinc-950/5 hover:text-zinc-700 motion-reduce:hover:rotate-0 "
                                + ACCENT_RING,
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
    className: str = "",
):
    """A button that opens a list of actions. `items` is a list of dicts:
    `{"label": "Edit"}`, plus optional `"icon"` (an `Icon` name),
    `"shortcut"` (shown on the right as a key) and `"danger": True` (red).
    `on_select` receives the label picked.

    It opens on click (or Enter or Space on its button), the arrow keys,
    Home and End move through it, Enter or Space picks, and Escape, Tab or a
    click outside closes it. `align="end"` lines it up with the button's
    right edge."""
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
                className=className,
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
                className="absolute top-full z-50 mt-2 flex min-w-56 flex-col gap-px rounded-xl bg-white/95 p-1.5 "
                "ring-1 ring-zinc-950/[0.08] backdrop-blur-xl "
                "shadow-[0_2px_6px_rgb(24_24_27/0.05),0_16px_40px_-12px_rgb(24_24_27/0.25)] transition duration-200 "
                "ease-[cubic-bezier(.34,1.56,.64,1)] focus:outline-none starting:-translate-y-1 starting:scale-95 "
                "starting:opacity-0 motion-reduce:transition-none "
                + ("right-0 origin-top-right" if align == "end" else "left-0 origin-top-left"),
                children=[
                    button(
                        key=item["label"],
                        type="button",
                        role="menuitem",
                        tabindex="-1",
                        on_click=lambda: (set_open(False), on_select(item["label"])),
                        on_mouseenter=lambda: set_active(i),
                        className="flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 text-left "
                        "text-sm transition-colors duration-75 focus:outline-none "
                        + (
                            ("bg-red-50 text-red-700" if i == active else "text-red-600")
                            if item.get("danger", False)
                            else ("bg-zinc-100 text-zinc-950" if i == active else "text-zinc-700")
                        ),
                        children=[
                            span(
                                className="transition-colors "
                                + (
                                    "opacity-80"
                                    if item.get("danger", False)
                                    else "text-accent-ink"
                                    if i == active
                                    else "text-zinc-400"
                                ),
                                children=[Icon(item.get("icon", ""))],
                            )
                            if item.get("icon", "")
                            else None,
                            span(item["label"], className="flex-1"),
                            kbd(
                                item.get("shortcut", ""),
                                className="min-w-5 rounded-md bg-white px-1.5 py-px text-center font-sans text-[11px] "
                                "font-medium text-zinc-500 ring-1 ring-zinc-950/10 shadow-[0_1px_0_rgb(24_24_27/0.08)]",
                            )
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
    cell: Callable[[dict, str], Element] = None,
    className: str = "",
):
    """A table. `columns` is a list of dicts: `{"key": "name", "label":
    "Name"}`, plus any of:

    - `"align": "right"`, for numbers;
    - `"sortable": False`;
    - `"avatar": True`, to show the value (a name) with its `Avatar`;
    - `"badge": {"Active": "green", "Away": "amber"}`, to show the value as
      a `Badge`, coloured by the tone given for it (others are grey).

    `rows` is a list of dicts, one per row. Clicking a column's header sorts
    by it; clicking again reverses the order, and a third time restores the
    original. With no rows it shows `empty`.

    `cell` puts your own elements in cells: a lambda given the row and the
    column's key, which returns elements for that cell, or `None` for the
    table's own (`TableCell`)::

        Table(columns, people, cell=lambda row, key: Button(
            "Remove", size="sm", on_click=lambda: remove(row["id"])
        ) if key == "actions" else None)

    The lambda can use your component's state. A column only your lambda
    fills needs no value in the rows, if it is not sortable:
    `{"key": "actions", "label": "", "sortable": False}`."""
    sort_by, set_sort_by = state("")
    descending, set_descending = state(False)
    shown = sorted(rows, key=lambda row: row[sort_by], reverse=descending) if sort_by else rows
    return div(
        className=merge_classes(
            "overflow-x-auto rounded-2xl " + SURFACE, className
        ),
        children=[
            table(
                className="w-full border-collapse text-left text-sm",
                children=[
                    thead(
                        className="border-b border-zinc-950/[0.06] bg-zinc-50/80",
                        children=[
                            tr(
                                children=[
                                    th(
                                        key=column["key"],
                                        scope="col",
                                        aria_sort=("descending" if descending else "ascending")
                                        if column["key"] == sort_by
                                        else None,
                                        className="px-5 py-3 text-[11px] font-semibold tracking-wider text-zinc-500 uppercase "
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
                                                "px-1.5 py-0.5 uppercase transition hover:text-zinc-950 " + ACCENT_RING + " "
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
                        className="divide-y divide-zinc-950/[0.05]",
                        children=[
                            tr(
                                className="transition-colors hover:bg-zinc-50/80 "
                                "hover:shadow-[inset_3px_0_0_var(--color-accent)] "
                                + ("even:bg-zinc-50/60" if striped else ""),
                                children=[
                                    td(
                                        key=column["key"],
                                        className="px-5 py-3.5 whitespace-nowrap "
                                        + (
                                            "text-right text-zinc-700 tabular-nums"
                                            if column.get("align", "left") == "right"
                                            else "font-medium text-zinc-950"
                                            if column["key"] == columns[0]["key"]
                                            else "text-zinc-600"
                                        ),
                                        children=[
                                            cell(row, column["key"]) or TableCell(column, row)
                                            if cell
                                            else TableCell(column, row)
                                        ],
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
                className="flex flex-col items-center gap-3 px-4 py-14 text-center",
                children=[
                    span(
                        className="flex size-12 items-center justify-center rounded-2xl bg-linear-to-b from-zinc-50 "
                        "to-zinc-100 text-zinc-400 ring-1 ring-inset ring-zinc-950/5",
                        children=[Icon("search", size="lg")],
                    ),
                    span(empty, className="text-sm font-medium text-zinc-500"),
                ],
            )
            if not shown
            else None,
        ],
    )


@component
def TableCell(column: dict, row: dict, className: str = ""):
    """What `Table` shows in a cell: the row's value for the column, as text,
    with its `Avatar`, or as a `Badge`, as the column says. A `cell` lambda
    can show it beside elements of its own."""
    return (
        div(
            className=merge_classes("flex items-center gap-3", className),
            children=[Avatar(str(row[column["key"]]), size="sm"), span(str(row[column["key"]]))],
        )
        if column.get("avatar", False)
        else Badge(
            str(row[column["key"]]),
            tone=column["badge"].get(str(row[column["key"]]), "slate"),
            dot=True,
            className=className,
        )
        if column.get("badge", None)
        else span(str(row[column["key"]]), className=className)
    )


def file_size_label(size):
    """`2_000_000` → "2 MB": the size a person reads, in B, KB, MB or GB.
    Counted in thousands, as macOS does, so a limit of 5_000_000 reads "5 MB"."""
    kb = size / 1000
    mb = kb / 1000
    return (
        f"{size} B" if size < 1000
        else f"{kb:.0f} KB" if kb < 999.5
        else (f"{mb:.0f} MB" if mb >= 10 or mb == int(mb) else f"{mb:.1f} MB") if mb < 999.5
        else f"{mb / 1000:.1f} GB"
    )


def file_extension(file):
    """`report.pdf` → "PDF", at most four letters, for a file with no picture."""
    parts = file["name"].split(".")
    return parts[-1].upper()[:4] if len(parts) > 1 and parts[-1] else "FILE"


def file_is_image(file):
    return file["type"].startswith("image/")


def file_problem(file, accept, max_size):
    """Why `file` can't be taken, or "" if it can. `accept` is as for an
    input: ".pdf,image/*". A dropped file skips the browser's own `accept`
    filter, so it is checked here."""
    name = file["name"].lower()
    kind = file["type"].lower()
    wanted = [entry.strip().lower() for entry in accept.split(",") if entry.strip()]
    matches = [
        entry
        for entry in wanted
        if (name.endswith(entry) if entry.startswith(".") else kind.startswith(entry[:-1]) if entry.endswith("/*") else kind == entry)
    ]
    return (
        "it isn't an accepted type" if wanted and not matches
        else f"it's larger than {file_size_label(max_size)}" if max_size and file["size"] > max_size
        else ""
    )


def file_turned_away(chosen, accept, max_size):
    """What to tell the person when the one file in `chosen` can't be
    taken, or "" when it can (or nothing was chosen)."""
    problem = file_problem(chosen[0], accept, max_size) if chosen else ""
    return f"{chosen[0]['name']} can't be used: {problem}." if problem else ""


def files_fresh(files, chosen, accept, max_size):
    """The files in `chosen` that can be taken: of an accepted type and size,
    and not in `files` already (the same name and size)."""
    return [
        f
        for f in chosen
        if not file_problem(f, accept, max_size)
        and not [g for g in files if g["name"] == f["name"] and g["size"] == f["size"]]
    ]


def files_added(files, chosen, accept, max_size, max_files):
    """`files` with the fresh ones in `chosen` added, up to `max_files`."""
    fresh = files_fresh(files, chosen, accept, max_size)
    room = max(max_files - len(files), 0) if max_files else len(fresh)
    # list() on both: `files` is a parameter, so the compiler can't tell
    # it's a list, and `+` on two values it can't tell apart is JavaScript's.
    return list(files) + list(fresh[:room])


def files_skipped(files, chosen, accept, max_size, max_files):
    """What to tell the person about files in `chosen` that weren't added,
    or "" if every one was (or was already there)."""
    wrong = [f for f in chosen if file_problem(f, accept, max_size)]
    taken = len(files_added(files, chosen, accept, max_size, max_files)) - len(files)
    fresh = files_fresh(files, chosen, accept, max_size)
    first = f"{wrong[0]['name']} wasn't added: {file_problem(wrong[0], accept, max_size)}." if wrong else ""
    many = f"{len(wrong)} files weren't added. {wrong[0]['name']}: {file_problem(wrong[0], accept, max_size)}." if wrong else ""
    full = f"You can add up to {max_files} files." if taken < len(fresh) else ""
    return (many if len(wrong) > 1 else first) + (" " if wrong and full else "") + full


def files_total_label(files):
    count = len(files)
    total = sum([f["size"] for f in files])
    return f"{count} file{'' if count == 1 else 's'} · {file_size_label(total)}"


@component
def FileThumbnail(file: dict, size: str = "md", className: str = ""):
    """A picked file's picture: the image itself, through `preview()`, or a
    page with its extension on it ("PDF"). `file` is a dict of "name",
    "size" and "type", as a file input or `on_drop` gives it. `size` is "md"
    (a 44px square, for a row) or "fill" (the whole of its box, for a tile).
    The pickers use it; it shows a picked file anywhere else too."""
    # Always one element, the box, so it can be a list row of its own.
    return div(
        className=merge_classes(
            ("size-full" if size == "fill" else "size-11 rounded-lg")
            + " relative flex shrink-0 items-center justify-center overflow-hidden "
            # A hairline drawn over the picture, so a white image keeps its edge.
            "after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:ring-1 after:ring-inset "
            + (
                "bg-zinc-100 after:ring-zinc-950/5"
                if file_is_image(file)
                else "bg-accent-soft text-accent-ink after:ring-accent/10"
            ),
            className,
        ),
        children=[
            img(src=preview(file), alt="", className="size-full object-cover")
            if file_is_image(file)
            else Icon("file", size="lg", className="size-7 stroke-[1.5]" if size == "fill" else "stroke-[1.5]"),
            None
            if file_is_image(file)
            else span(
                file_extension(file),
                className="absolute rounded-[4px] bg-accent px-1 font-semibold tracking-wide text-accent-contrast "
                "shadow-sm shadow-accent/30 "
                + ("bottom-[calc(50%-1.6rem)] text-[10px] leading-4" if size == "fill" else "bottom-1 text-[8px] leading-3"),
            ),
        ],
    )


@component
def _FileDropArea(
    action: str,
    rest: str,
    hint: str,
    over: bool,
    compact: bool,
    invalid: bool,
    disabled: bool,
    children=None,
    className: str = "",
):
    """The dashed area of a picker, drawn for the moment: idle, a drag over
    it (`over`), in error (`invalid`) or `disabled`. It reads `action`, in
    the accent, then `rest`. `children` is its file input. Used by
    FilePicker and MultiFilePicker."""
    return div(
        className=merge_classes(
            "relative flex flex-col items-center justify-center gap-3 rounded-2xl border border-dashed text-center "
            "transition duration-200 ease-out motion-reduce:transition-none "
            + ("px-5 py-5 sm:flex-row sm:gap-4 sm:text-left " if compact else "px-6 py-9 ")
            + (
                "cursor-not-allowed border-zinc-950/10 bg-zinc-50 opacity-60"
                if disabled
                else "border-accent bg-accent-soft shadow-[0_0_0_4px] shadow-accent/10"
                if over
                else "border-red-300 bg-red-50/40 hover:border-red-400"
                if invalid
                else "border-zinc-950/15 bg-zinc-50/60 hover:border-accent/50 hover:bg-accent-soft/60"
            ),
            className,
        ),
        children=[
            span(
                className="pointer-events-none relative flex shrink-0 items-center justify-center rounded-full "
                "transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] motion-reduce:transition-none "
                + ("size-10 " if compact else "size-12 ")
                + (
                    "-translate-y-1 scale-110 bg-accent text-accent-contrast shadow-lg shadow-accent/30"
                    if over
                    else "bg-white text-accent-ink shadow-[0_1px_2px_rgb(24_24_27/0.06)] ring-1 ring-zinc-950/[0.07] "
                    + ("" if disabled else "group-hover/drop:-translate-y-0.5")
                ),
                children=[Icon("upload", size="lg")],
            ),
            span(
                className="pointer-events-none flex flex-col gap-1",
                children=[
                    span(
                        className="text-sm text-zinc-600",
                        children=[
                            span("Drop to add", className="font-semibold text-accent-ink") if over else span(
                                children=[
                                    span(action, className="font-semibold text-accent-ink") if action else None,
                                    (" " + rest) if action else rest,
                                ]
                            ),
                        ],
                    ),
                    span(hint, className="text-xs text-zinc-500") if hint else None,
                ],
            ),
            children,
        ],
    )


@component
def _FileMessage(text: str, className: str = ""):
    """The line under a picker that says what went wrong."""
    return span(
        role="alert",
        className=merge_classes("flex items-start gap-1.5 text-xs font-medium text-red-600", className),
        children=[Icon("error", size="sm", className="mt-px"), span(text)],
    )


@component
def FilePicker(
    file: Optional[dict],
    on_change: Callable[[Optional[dict]], None],
    label: str = "",
    accept: str = "",
    hint: str = "",
    max_size: int = 0,
    uploading: bool = False,
    progress: float = 0,
    error: str = "",
    disabled: bool = False,
    className: str = "",
):
    """Pick one file, by clicking or by dropping it on the picker. Once
    picked, the file shows as a card with its picture (an image's own, or
    its extension), name and size, and buttons to replace or remove it.

    `file` is the picked file, or None: a dict of "name", "size" and "type",
    as spidder gives it. `on_change` receives the new one, or None when it
    is removed. Send it with `post`: `upload({"photo": file})`.

    `accept` limits the types, as for an input (".pdf", "image/*",
    ".png,.jpg"), and `max_size` the size in bytes (5_000_000 is 5 MB; 0,
    no limit). A file
    that breaks either is turned away with a message, dropped or picked.
    `hint` is the line under the prompt ("PNG or JPG, up to 5 MB").

    `uploading` and `progress` (0 to 100) show an upload under the card and
    lock it while it runs: pass `post`'s second and fifth names. `error`
    shows the picker in red with the message under it. `disabled` locks it."""
    over, set_over = state(False)
    turned_away, set_turned_away = state("")
    locked = disabled or uploading
    message = error or turned_away
    # A new file input for each pick, so picking the file just removed fires
    # again: a browser fires nothing when the same file is chosen twice.
    picks, set_picks = state(0)

    return div(
        className=merge_classes("flex w-full min-w-0 flex-col gap-2", className),
        children=[
            span(label, className="text-sm font-medium text-zinc-800") if label else None,
            label(
                className="group/drop block rounded-2xl has-[:focus-visible]:outline-3 has-[:focus-visible]:outline-offset-2 "
                "has-[:focus-visible]:outline-accent/50 " + ("" if locked else "cursor-pointer"),
                on_dragenter=lambda: set_over(not locked),
                on_dragleave=lambda: set_over(False),
                on_drop=lambda dropped: (
                    set_over(False),
                    set_turned_away(file_turned_away(dropped, accept, max_size)),
                    on_change(dropped[0])
                    if dropped and not locked and not file_problem(dropped[0], accept, max_size)
                    else None,
                ),
                children=[
                    _FileDropArea(
                        "Choose a file",
                        "or drag it here",
                        hint,
                        over=over,
                        compact=False,
                        invalid=bool(message),
                        disabled=locked,
                        children=[
                            input(
                                type="file",
                                key=str(n),
                                accept=accept,
                                disabled=locked,
                                aria_label=label if label else "Choose a file",
                                aria_invalid="true" if message else None,
                                className="sr-only",
                                on_change=lambda chosen: (
                                    set_picks(picks + 1),
                                    set_turned_away(file_turned_away(chosen, accept, max_size)),
                                    on_change(chosen[0])
                                    if chosen and not file_problem(chosen[0], accept, max_size)
                                    else None,
                                ),
                            )
                            for n in [picks]
                        ],
                    ),
                ],
            )
            if not file
            else div(
                className=SURFACE
                + " group/card flex items-center gap-3 rounded-2xl p-2.5 pr-3 transition duration-300 ease-out "
                "starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none "
                + ("ring-accent! shadow-[0_0_0_4px] shadow-accent/10!" if over else ""),
                on_dragenter=lambda: set_over(not locked),
                on_dragleave=lambda: set_over(False),
                on_drop=lambda dropped: (
                    set_over(False),
                    set_turned_away(file_turned_away(dropped, accept, max_size)),
                    on_change(dropped[0])
                    if dropped and not locked and not file_problem(dropped[0], accept, max_size)
                    else None,
                ),
                children=[
                    FileThumbnail(file),
                    div(
                        className="flex min-w-0 flex-1 flex-col gap-0.5 contain-inline-size",
                        children=[
                            span(file["name"], title=file["name"], className="truncate text-sm font-medium text-zinc-900"),
                            span(
                                className="flex flex-col gap-1.5 pt-0.5",
                                children=[
                                    span(f"Uploading… {round(min(max(progress, 0), 100))}%", className="text-xs tabular-nums text-zinc-500"),
                                    Progress(progress, className="[&_[role=progressbar]]:h-1"),
                                ],
                            )
                            if uploading
                            else span(
                                className="flex items-center gap-1.5 text-xs text-zinc-500",
                                children=[
                                    span(file_size_label(file["size"]), className="tabular-nums"),
                                    span("·", aria_hidden="true"),
                                    span(file_extension(file) if file_extension(file) != "FILE" else "File"),
                                ],
                            ),
                        ],
                    ),
                    label(
                        className="relative inline-flex h-8 shrink-0 items-center rounded-lg px-2.5 text-xs font-medium "
                        "text-zinc-700 ring-1 ring-zinc-950/10 transition duration-150 has-[:focus-visible]:outline-3 "
                        "has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-accent/50 "
                        + ("pointer-events-none opacity-40" if locked else "cursor-pointer hover:bg-zinc-50 hover:text-zinc-950"),
                        children=[
                            "Replace",
                            input(
                                type="file",
                                accept=accept,
                                disabled=locked,
                                aria_label=f"Replace {file['name']}",
                                className="sr-only",
                                on_change=lambda chosen: (
                                    set_turned_away(file_turned_away(chosen, accept, max_size)),
                                    on_change(chosen[0])
                                    if chosen and not file_problem(chosen[0], accept, max_size)
                                    else None,
                                ),
                            ),
                        ],
                    ),
                    button(
                        type="button",
                        aria_label=f"Remove {file['name']}",
                        disabled=locked,
                        on_click=lambda: (set_turned_away(""), on_change(None)),
                        className="flex size-8 shrink-0 items-center justify-center rounded-lg text-zinc-400 transition "
                        "duration-150 hover:bg-red-50 hover:text-red-600 disabled:pointer-events-none disabled:opacity-40 "
                        + ACCENT_RING,
                        children=[Icon("x")],
                    ),
                ],
            ),
            _FileMessage(message) if message else None,
        ],
    )


@component
def MultiFilePicker(
    files: list,
    on_change: Callable[[list], None],
    label: str = "",
    accept: str = "",
    hint: str = "",
    max_size: int = 0,
    max_files: int = 0,
    view: str = "list",
    uploading: bool = False,
    progress: float = 0,
    error: str = "",
    disabled: bool = False,
    className: str = "",
):
    """Pick several files, by clicking or by dropping them on the picker, a
    few at a time. Each shows with its picture (an image's own, or its
    extension), name and size, and a button to remove it; a header counts
    them and clears them all.

    `files` is the list picked so far, each a dict of "name", "size" and
    "type", and `on_change` receives the new list. A file already in the
    list (the same name and size) isn't added twice. Send them with `post`:
    `upload({"photos": files})`.

    `accept` limits the types, as for an input (".pdf", "image/*"),
    `max_size` each file's size in bytes (5_000_000 is 5 MB), and
    `max_files` how many there can be (0, no limit). Files that break a limit are left out, and a
    message says which and why. `hint` is the line under the prompt.

    `view` is "list" (rows) or "grid" (tiles, for photos). `uploading` and
    `progress` (0 to 100) show an upload under the files and lock them while
    it runs: pass `post`'s second and fifth names. `error` shows the picker
    in red with the message under it. `disabled` locks it."""
    over, set_over = state(False)
    turned_away, set_turned_away = state("")
    picks, set_picks = state(0)
    locked = disabled or uploading
    full = bool(max_files) and len(files) >= max_files
    message = error or turned_away

    return div(
        className=merge_classes("flex w-full min-w-0 flex-col gap-3", className),
        children=[
            div(
                className="flex min-h-5 items-end justify-between gap-3",
                children=[
                    span(label, className="text-sm font-medium text-zinc-800"),
                    span(
                        className="flex items-center gap-3 text-xs text-zinc-500",
                        children=[
                            span(
                                files_total_label(files) + (f" of {max_files}" if max_files else ""),
                                className="tabular-nums",
                            ),
                            button(
                                "Clear all",
                                type="button",
                                disabled=locked,
                                on_click=lambda: (set_turned_away(""), on_change([])),
                                className="rounded font-medium text-zinc-600 underline-offset-2 transition "
                                "hover:text-red-600 hover:underline disabled:pointer-events-none disabled:opacity-40 "
                                + ACCENT_RING,
                            ),
                        ],
                    )
                    if files
                    else None,
                ],
            )
            if label or files
            else None,
            label(
                className="group/drop block rounded-2xl has-[:focus-visible]:outline-3 has-[:focus-visible]:outline-offset-2 "
                "has-[:focus-visible]:outline-accent/50 " + ("" if locked or full else "cursor-pointer"),
                on_dragenter=lambda: set_over(not locked and not full),
                on_dragleave=lambda: set_over(False),
                on_drop=lambda dropped: (
                    set_over(False),
                    (
                        set_turned_away(files_skipped(files, dropped, accept, max_size, max_files)),
                        on_change(files_added(files, dropped, accept, max_size, max_files)),
                    )
                    if not locked
                    else None,
                ),
                children=[
                    _FileDropArea(
                        "" if full else "Choose files",
                        f"All {max_files} files added" if full else "or drag them here",
                        "Remove one to add another." if full else hint,
                        over=over,
                        compact=bool(files),
                        invalid=bool(message),
                        disabled=locked or full,
                        children=[
                            input(
                                type="file",
                                key=str(n),
                                multiple=True,
                                accept=accept,
                                disabled=locked or full,
                                aria_label=label if label else "Choose files",
                                aria_invalid="true" if message else None,
                                className="sr-only",
                                on_change=lambda chosen: (
                                    set_picks(picks + 1),
                                    set_turned_away(files_skipped(files, chosen, accept, max_size, max_files)),
                                    on_change(files_added(files, chosen, accept, max_size, max_files)),
                                ),
                            )
                            for n in [picks]
                        ],
                    ),
                ],
            ),
            _FileMessage(message) if message else None,
            ul(
                aria_label="Files picked",
                className="grid grid-cols-3 gap-2 sm:grid-cols-4" if view == "grid" else "flex flex-col gap-2",
                children=[
                    li(
                        key=f"{f['name']}:{f['size']}",
                        className=(
                            "group/tile relative aspect-square overflow-hidden rounded-xl ring-1 ring-zinc-950/[0.07] "
                            "transition duration-300 ease-out starting:scale-95 starting:opacity-0 motion-reduce:transition-none"
                            if view == "grid"
                            else SURFACE
                            + " flex items-center gap-3 rounded-xl p-2 pr-2.5 transition duration-300 ease-out "
                            "starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none"
                        ),
                        children=[
                            FileThumbnail(f, size="fill") if view == "grid" else FileThumbnail(f),
                            span(
                                className="pointer-events-none absolute inset-x-0 bottom-0 bg-linear-to-t from-zinc-950/70 "
                                "to-transparent px-2 pt-6 pb-1.5 text-left",
                                children=[
                                    span(f["name"], className="block truncate text-[11px] font-medium text-white"),
                                    span(file_size_label(f["size"]), className="block text-[10px] tabular-nums text-white/70"),
                                ],
                            )
                            if view == "grid"
                            else span(
                                className="flex min-w-0 flex-1 flex-col gap-0.5 contain-inline-size",
                                children=[
                                    span(f["name"], title=f["name"], className="truncate text-sm font-medium text-zinc-900"),
                                    span(
                                        f"{file_size_label(f['size'])} · {file_extension(f) if file_extension(f) != 'FILE' else 'File'}",
                                        className="text-xs tabular-nums text-zinc-500",
                                    ),
                                ],
                            ),
                            button(
                                type="button",
                                aria_label=f"Remove {f['name']}",
                                disabled=locked,
                                on_click=lambda: (
                                    set_turned_away(""),
                                    on_change([g for g in files if not (g["name"] == f["name"] and g["size"] == f["size"])]),
                                ),
                                className=(
                                    "absolute top-1.5 right-1.5 flex size-7 items-center justify-center rounded-full "
                                    "bg-zinc-950/55 text-white backdrop-blur-sm transition duration-150 hover:bg-red-600 "
                                    "sm:opacity-0 sm:group-hover/tile:opacity-100 focus-visible:opacity-100 disabled:invisible "
                                    if view == "grid"
                                    else "flex size-8 shrink-0 items-center justify-center rounded-lg text-zinc-400 "
                                    "transition duration-150 hover:bg-red-50 hover:text-red-600 disabled:pointer-events-none "
                                    "disabled:opacity-40 "
                                )
                                + ACCENT_RING,
                                children=[Icon("x", size="sm")],
                            ),
                        ],
                    )
                    for f in files
                ],
            )
            if files
            else None,
            Progress(progress, label=f"Uploading {len(files)} file{'' if len(files) == 1 else 's'}")
            if uploading
            else None,
        ],
    )
