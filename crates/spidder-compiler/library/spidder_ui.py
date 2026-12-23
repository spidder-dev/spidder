# Generated from https://github.com/spidder-dev/components (19d0d0d)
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

Components: Button, Badge, Avatar, Image, Card, Stack, Page, Icon, TextField, Textarea, Checkbox, RadioGroup,
Switch, Slider, Select, Combobox, Tabs, Alert, Spinner, Skeleton, Progress, Toast, Tooltip, AsyncView,
Dialog, DatePicker, Drawer and DrawerFooter, Accordion, Menu, Table and TableCell, VirtualList, Pagination,
FilePicker, MultiFilePicker, FileThumbnail, AudioPlayer and VideoPlayer.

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

from datetime import date, timedelta

from typing import Callable, Optional

from spidder import (
    merge_classes,
    Element,
    audio,
    button,
    circle,
    component,
    dialog,
    div,
    every,
    fieldset,
    figcaption,
    figure,
    focus,
    h1,
    h2,
    h3,
    img,
    input,
    kbd,
    label,
    legend,
    li,
    main,
    nav,
    ol,
    option,
    p,
    page_title,
    path,
    preview,
    section,
    select,
    source,
    span,
    state,
    svg,
    table,
    tbody,
    td,
    textarea,
    th,
    thead,
    tr,
    track,
    ul,
    unique_id,
    video,
)

# The focus ring every control shares: a soft halo in the accent, only for keyboard
# focus (a mouse click does not show it).
ACCENT_RING = "focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-accent/50"

# The raised surface cards, tables and menus share: a hairline edge and two
# soft shadows, one close and one wide. High Contrast mode drops rings and
# shadows, so there it has a border instead, in the mode's own text colour.
SURFACE = (
    "bg-white ring-1 ring-zinc-950/[0.07] "
    "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_8px_24px_-8px_rgb(24_24_27/0.08)] forced-colors:border"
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
    "users": "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.3a3.5 3.5 0 0 1 0 6.4M18.5 14.4a6.5 6.5 0 0 1 3 5.6",
    "home": "M4 10.5L12 4l8 6.5V19a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zM10 20v-5.5h4V20",
    "folder": "M3.5 6.5a1.5 1.5 0 0 1 1.5-1.5h4l2 2.5h8a1.5 1.5 0 0 1 1.5 1.5v9.5a1.5 1.5 0 0 1-1.5 1.5H5a1.5 1.5 0 0 1-1.5-1.5z",
    "chart": "M4 4v15a1 1 0 0 0 1 1h15M8.5 16v-4M12.5 16V8M16.5 16v-6",
    "help": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.6 9.4a2.5 2.5 0 1 1 3.4 2.4c-.6.3-1 .8-1 1.5v.5M12 17v.01",
    "log-out": "M10 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4M15 8l4 4-4 4M19 12H9",
    "panel-left": "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM9.5 4v16",
    "trending-up": "M3 17l6-6 4 4 8-8M15 7h6v6",
    "trending-down": "M3 7l6 6 4-4 8 8M15 17h6v-6",
    "clock": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7.5V12l3 2",
    "edit": "M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4",
    "copy": "M9 9h11v11H9zM5 15H4V4h11v1",
    "trash": "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
    "download": "M12 4v11M7 10l5 5 5-5M5 20h14",
    "upload": "M7 17.5A4.5 4.5 0 0 1 6.3 8.55 6 6 0 0 1 17.75 9.1 4 4 0 0 1 17 17.5M12 12v8M9 15l3-3 3 3",
    "file": "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8zM14 3v5h5",
    "image": "M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM4 16l4.5-4.5 3.5 3.5 2.5-2.5L20 18M15.5 8.5v.01",
    "more": "M5 12h.01M12 12h.01M19 12h.01",
    "calendar": "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
    "play": "M7 4.5v15l12-7.5z",
    "pause": "M6.5 5h3.5v14H6.5zM14 5h3.5v14H14z",
    "volume": "M11 5L6 9H3v6h3l5 4zM15.5 8.5a5 5 0 0 1 0 7M18.5 5.5a9 9 0 0 1 0 13",
    "volume-off": "M11 5L6 9H3v6h3l5 4zM16 9.5l5 5M21 9.5l-5 5",
    "external-link": "M20 4l-9 9M15 4h5v5M18 14v5H5V5h5",
    "eye": "M2 12c2.5-4 6-6 10-6s7.5 2 10 6c-2.5 4-6 6-10 6S4.5 16 2 12zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
    "eye-off": "M4 4l16 16M10.6 6.2A9.6 9.6 0 0 1 12 6c4 0 7.5 2 10 6a16.4 16.4 0 0 1-3.4 3.8M6.9 7.9A16 16 0 0 0 2 12c2.5 4 6 6 10 6a9.7 9.7 0 0 0 4.3-1M9.9 9.9a3 3 0 0 0 4.2 4.2",
    "menu": "M4 7h16M4 12h16M4 17h16",
    "bell": "M12 3a6 6 0 0 0-6 6v5l-2 3h16l-2-3V9a6 6 0 0 0-6-6zM10 20a2 2 0 0 0 4 0",
}

# Avatar colours, picked from the name so a person keeps theirs. White
# letters stay at 4.5:1 or more (WCAG AA) on both ends of each gradient.
AVATAR_TONES = [
    "bg-linear-to-br from-zinc-600 to-zinc-900",
    "bg-linear-to-br from-emerald-700 to-teal-800",
    "bg-linear-to-br from-amber-700 to-orange-800",
    "bg-linear-to-br from-sky-700 to-blue-800",
    "bg-linear-to-br from-rose-700 to-pink-800",
    "bg-linear-to-br from-lime-700 to-green-800",
]

# A centred column at a readable width.
_COLUMN = "mx-auto w-full max-w-2xl px-6 py-12 sm:py-16"

_HEADING = "text-3xl font-semibold tracking-tight text-balance text-zinc-950"

# The content, evenly spaced. Text, paragraphs, headings and lists placed
# straight in it look finished with no classes. These rules add no
# specificity (`:where`), so an element's own classes win, and they reach
# only the Page's direct children: nothing inside a component changes.
_CONTENT = (
    "mt-6 flex flex-col gap-4 text-sm leading-relaxed text-zinc-600 "
    "[:where(&>h2)]:pt-4 [:where(&>h2)]:text-lg [:where(&>h2)]:font-semibold [:where(&>h2)]:text-zinc-950 "
    "[:where(&>ul,&>ol)]:overflow-hidden [:where(&>ul,&>ol)]:rounded-xl [:where(&>ul,&>ol)]:border "
    "[:where(&>ul,&>ol)]:border-zinc-950/10 [:where(&>ul,&>ol)]:bg-white [:where(&>ul,&>ol)]:shadow-sm "
    "[:where(&>ol)]:list-inside [:where(&>ol)]:list-decimal "
    "[:where(&>ul>li,&>ol>li)]:px-4 [:where(&>ul>li,&>ol>li)]:py-2.5 [:where(&>ul>li,&>ol>li)]:text-zinc-700 "
    "[:where(&>ul>li+li,&>ol>li+li)]:border-t [:where(&>ul>li+li,&>ol>li+li)]:border-zinc-950/5 "
    "[:where(&>ul>li>strong,&>ol>li>strong)]:font-medium [:where(&>ul>li>strong,&>ol>li>strong)]:text-zinc-950"
)

# Every thumb rule twice: Chrome, Safari and Edge style ::-webkit-slider-thumb,
# Firefox ::-moz-range-thumb, and a selector list naming both would be dropped.
_THUMB = (
    "[&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full "
    "[&::-webkit-slider-thumb]:bg-white [&::-webkit-slider-thumb]:transition-transform "
    "[&::-webkit-slider-thumb]:duration-150 [&::-webkit-slider-thumb]:ease-[cubic-bezier(.34,1.56,.64,1)] "
    "[&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:bg-white "
    "[&::-moz-range-thumb]:transition-transform [&::-moz-range-thumb]:duration-150 "
    "[&::-moz-range-thumb]:ease-[cubic-bezier(.34,1.56,.64,1)] "
    "focus-visible:[&::-webkit-slider-thumb]:outline-3 focus-visible:[&::-webkit-slider-thumb]:outline-offset-2 "
    "focus-visible:[&::-webkit-slider-thumb]:outline-accent/50 "
    "focus-visible:[&::-moz-range-thumb]:outline-3 focus-visible:[&::-moz-range-thumb]:outline-offset-2 "
    "focus-visible:[&::-moz-range-thumb]:outline-accent/50 "
    "motion-reduce:[&::-webkit-slider-thumb]:transition-none motion-reduce:[&::-moz-range-thumb]:transition-none "
    # High Contrast: a Canvas handle ringed in CanvasText, on the CanvasText fill.
    "forced-colors:[&::-webkit-slider-thumb]:forced-color-adjust-none "
    "forced-colors:[&::-webkit-slider-thumb]:bg-[color:Canvas] "
    "forced-colors:[&::-webkit-slider-thumb]:shadow-[0_0_0_2px_CanvasText] "
    "forced-colors:[&::-moz-range-thumb]:forced-color-adjust-none "
    "forced-colors:[&::-moz-range-thumb]:bg-[color:Canvas] "
    "forced-colors:[&::-moz-range-thumb]:shadow-[0_0_0_2px_CanvasText] "
)

# Where the tip sits, and where its arrow points, for each side.
_PLACE = {
    "top": "bottom-full left-1/2 mb-2 -translate-x-1/2 origin-bottom",
    "bottom": "top-full left-1/2 mt-2 -translate-x-1/2 origin-top",
    "left": "right-full top-1/2 mr-2 -translate-y-1/2 origin-right",
    "right": "left-full top-1/2 ml-2 -translate-y-1/2 origin-left",
}

_ARROW = {
    "top": "-bottom-1 left-1/2 -ml-1 border-r border-b",
    "bottom": "-top-1 left-1/2 -ml-1 border-l border-t",
    "left": "-right-1 top-1/2 -mt-1 border-t border-r",
    "right": "-left-1 top-1/2 -mt-1 border-b border-l",
}

# The few pixels it slides in from, towards the thing it points at, and the
# move back once shown: along one axis only, as the other centres it.
_FROM = {
    "top": "translate-y-1 starting:translate-y-1! group-hover/tip:translate-y-0 group-has-[:focus-visible]/tip:translate-y-0",
    "bottom": "-translate-y-1 starting:-translate-y-1! group-hover/tip:translate-y-0 group-has-[:focus-visible]/tip:translate-y-0",
    "left": "translate-x-1 starting:translate-x-1! group-hover/tip:translate-x-0 group-has-[:focus-visible]/tip:translate-x-0",
    "right": "-translate-x-1 starting:-translate-x-1! group-hover/tip:translate-x-0 group-has-[:focus-visible]/tip:translate-x-0",
}

_WEEKDAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]

_MONTHS = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
]

# Where the panel sits, per side and look, and the edge it slides in from.
_PANEL = {
    "right": "inset-y-0 right-0 h-dvh w-full border-l",
    "left": "inset-y-0 left-0 h-dvh w-full border-r",
    "bottom": "inset-x-0 bottom-0 max-h-[85dvh] w-full rounded-t-3xl border-t",
}

_FLOATING = {
    "right": "inset-y-3 right-3 h-[calc(100dvh-1.5rem)] w-[calc(100%-1.5rem)] rounded-3xl",
    "left": "inset-y-3 left-3 h-[calc(100dvh-1.5rem)] w-[calc(100%-1.5rem)] rounded-3xl",
    "bottom": "inset-x-3 bottom-3 mx-auto max-h-[85dvh] rounded-3xl",
}

_SLIDE_FROM = {
    "right": "starting:translate-x-full",
    "left": "starting:-translate-x-full",
    "bottom": "starting:translate-y-full",
}

_WIDTH = {"sm": "max-w-sm", "md": "max-w-md", "lg": "max-w-xl"}

_STEP = (
    "inline-flex h-9 items-center gap-1.5 rounded-lg px-2.5 text-sm font-medium transition duration-150 "
    "select-none motion-reduce:transition-none "
)

# The player's own glyphs, drawn on a 24×24 grid: filled, or a 2px line.
_VIDEO_PLAY = "M8 5.5v13l10.5-6.5z"

_VIDEO_PAUSE = "M7 5h3v14H7zM14 5h3v14h-3z"

_VIDEO_BACK = "M3 12a9 9 0 1 0 2.6-6.4L3 8M3 3v5h5"

_VIDEO_FORWARD = "M21 12a9 9 0 1 1-2.6-6.4L21 8M21 3v5h-5"

_VIDEO_SPEAKER = "M4 9.5v5h3.5L12 18V6L7.5 9.5z"

_VIDEO_LOUD = "M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"

_VIDEO_SILENT = "M16 9.5l5 5M21 9.5l-5 5"

_VIDEO_LIST = "M4 6h16M4 12h16M4 18h10"

_VIDEO_CLOSE = "M6 6l12 12M18 6L6 18"

_VIDEO_SPEEDS = ["0.5", "0.75", "1", "1.25", "1.5", "2"]

_VIDEO_SKIP = 10.0


@component
def Icon(name: str, size: str = "md", className: str = ""):
    """An icon from the set in `ICONS`, drawn in the current text colour:
    check, x, plus, minus, chevron-down/up/left/right, chevrons-up-down,
    arrow-right, info, success, warning, error, search, mail, user, users,
    settings, home, folder, chart, help, log-out, panel-left, trending-up,
    trending-down, clock, edit, copy, trash, download, upload, file, image,
    more, calendar, play, pause, volume, volume-off, external-link, eye,
    eye-off, menu, bell. `size` is "sm", "md" or "lg"."""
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
                "inset-shadow-[0_1px_2px_rgb(24_24_27/0.08)] forced-colors:border forced-colors:border-[color:CanvasText]",
                children=[
                    div(
                        style=f"width: {shown}%",
                        className="relative h-full overflow-hidden rounded-full transition-[width] duration-500 ease-out "
                        "motion-reduce:transition-none forced-colors:forced-color-adjust-none "
                        "forced-colors:bg-[color:CanvasText] forced-colors:bg-none "
                        + (
                            "bg-linear-to-r from-emerald-400 to-teal-500"
                            if tone == "green"
                            else "bg-accent"
                        ),
                        children=[
                            span(
                                className="absolute inset-0 bg-[linear-gradient(90deg,transparent,rgb(255_255_255/0.4),"
                                "transparent)] bg-size-[200%_100%] animate-spidder-shimmer motion-reduce:hidden forced-colors:hidden"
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
    expanded: Optional[bool] = None,
    popup: str = "",
    id: str = "",
):
    """A button. `variant` is "primary", "secondary", "soft", "ghost",
    "danger" or "beam" (light travels round its border: for the one action
    a page is about, used sparingly); `size` is "sm", "md" or "lg". `icon` names an `Icon` shown
    before the label, `end_icon` one after it (`"chevron-down"`, say).
    `loading=True` shows a spinner and disables it, e.g. `loading=saving`
    with `save, saving, error = post(...)`. `type="submit"` submits its form.

    For a button that shows and hides something, `expanded` says whether
    it is showing (`expanded=open`), and `popup` what it opens: "menu",
    "listbox" or "dialog". Screen readers announce both.

    `id` is the button's id, for `focus(id)`: after a dialog closes or an
    edit is cancelled, focus can go back to the button that started it.

    Primary and danger buttons catch a sweep of light on hover."""
    return button(
        id=id if id else None,
        type=type,
        disabled=disabled or loading,
        aria_busy="true" if loading else None,
        aria_expanded=None if expanded is None else "true" if expanded else "false",
        aria_haspopup=popup if popup else None,
        on_click=on_click,
        className=merge_classes(
            "group/button relative isolate inline-flex w-fit shrink-0 cursor-pointer items-center "
        "justify-center gap-2 overflow-hidden font-medium whitespace-nowrap transition duration-150 ease-out "
        "select-none active:translate-y-px disabled:pointer-events-none disabled:opacity-50 "
        "motion-reduce:transition-none motion-reduce:active:translate-y-0 " + ACCENT_RING + " "
        + ("h-8 rounded-lg px-3 text-xs " if size == "sm" else "h-11 rounded-xl px-5 text-base " if size == "lg" else "h-9 rounded-lg px-3.5 text-sm ")
        + (
            "bg-white text-zinc-800 ring-1 ring-zinc-950/10 shadow-[0_1px_2px_rgb(24_24_27/0.06)] "
            "hover:bg-zinc-50 hover:text-zinc-950 hover:ring-zinc-950/15 forced-colors:border"
            if variant == "secondary"
            else "bg-accent-soft text-accent-ink ring-1 ring-inset ring-accent/10 hover:bg-accent/10 forced-colors:border"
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
            else "bg-red-600 bg-linear-to-b from-red-600 to-red-700 text-white ring-1 ring-red-700/70 "
            "inset-shadow-[0_1px_0_rgb(255_255_255/0.22)] "
            "shadow-[0_1px_2px_rgb(127_29_29/0.25),0_6px_16px_-6px_rgb(220_38_38/0.55)] "
            "hover:from-red-700 hover:to-red-800 forced-colors:border " + "before:absolute before:inset-0 before:-z-10 before:-translate-x-full "
            "before:bg-linear-to-r before:from-transparent before:via-white/25 before:to-transparent "
            "before:transition-transform before:duration-700 hover:before:translate-x-full motion-reduce:before:hidden"
            if variant == "danger"
            else "bg-accent bg-linear-to-b from-white/15 to-transparent text-accent-contrast ring-1 ring-accent-strong "
            "inset-shadow-[0_1px_0_rgb(255_255_255/0.18)] shadow-md shadow-accent/25 "
            "hover:shadow-lg hover:shadow-accent/30 forced-colors:border "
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
def _ImageBox(
    src: str,
    alt: str,
    width: int,
    height: int,
    srcset: str,
    sizes: str,
    ratio: str,
    fit: str,
    lazy: bool,
    fallback: str,
    className: str,
):
    # The box and the image in it, with what it knows about loading: Image's
    # own element when it has no caption, the figure's first child when it has.
    loaded, set_loaded = state(False)
    failed, set_failed = state(False)
    waiting = not loaded and not failed
    # The shape, written out in full so Tailwind finds each class.
    shape = (
        "aspect-square"
        if ratio == "square"
        else "aspect-video"
        if ratio == "video"
        else "aspect-[3/2]"
        if ratio == "photo"
        else "aspect-[3/4]"
        if ratio == "portrait"
        else ""
    )
    measured = shape == "" and width > 0 and height > 0
    sized = shape != "" or measured
    return div(
        style=f"aspect-ratio: {width} / {height}" if measured else None,
        className=merge_classes("relative overflow-hidden rounded-xl bg-zinc-100 forced-colors:border " + shape, className),
        children=[
            span(
                aria_hidden="true",
                className="absolute inset-0 bg-[linear-gradient(90deg,var(--color-zinc-100)_0%,var(--color-zinc-200)_50%,"
                "var(--color-zinc-100)_100%)] bg-size-[200%_100%] animate-spidder-shimmer motion-reduce:animate-none",
            )
            if waiting
            else None,
            span(
                aria_hidden="true",
                className="absolute inset-0 flex flex-col items-center justify-center gap-2 p-3 text-center text-sm text-zinc-600",
                children=[Icon("image", className="text-zinc-400"), span(fallback)],
            )
            if failed
            else None,
            img(
                src=src,
                alt=alt,
                width=width if width > 0 else None,
                height=height if height > 0 else None,
                srcset=srcset if srcset else None,
                sizes=sizes if sizes else None,
                loading="lazy" if lazy else None,
                decoding="async" if lazy else None,
                on_load=lambda: set_loaded(True),
                on_error=lambda: set_failed(True),
                className="relative block transition-opacity duration-300 motion-reduce:transition-none "
                + ("size-full " if sized else "h-auto max-w-full ")
                + ("object-contain " if fit == "contain" else "object-cover ")
                + ("opacity-100" if loaded else "opacity-0")
                # Until it loads, an unsized image has no height: the placeholder and the fallback need some.
                + (" min-h-24 w-full" if not loaded and not sized else ""),
            ),
        ],
    )


@component
def Image(
    src: str,
    alt: str,
    width: int = 0,
    height: int = 0,
    srcset: str = "",
    sizes: str = "",
    ratio: str = "",
    fit: str = "cover",
    lazy: bool = True,
    caption: str = "",
    fallback: str = "Image unavailable",
    className: str = "",
):
    """An image with a shimmering placeholder while it loads, a fade in once
    it has, and a quiet fallback if it can't be loaded.

    `alt` describes the image for people who can't see it; pass "" for an
    image that is only decoration. `ratio` gives the box its shape before the
    image arrives: "square", "video" (16:9), "photo" (3:2) or "portrait"
    (3:4). Without it, `width` and `height` give the shape, and without them
    the box takes the image's own size once loaded.

    `fit` is "cover" (fill the box, cropping the edges) or "contain" (show it
    all). `srcset` and `sizes` let the browser pick a file for the space, and
    `lazy` waits until the image is about to scroll into view. `caption`
    wraps it in a figure with the caption below. `fallback` is shown, with an
    image icon, when the file can't be loaded; screen readers still read
    `alt`. `className` goes on the box, or on the figure with a caption.

    The placeholder starts again only for a new Image: give it a `key` that
    changes with `src` to show it for each new picture."""
    return (
        figure(
            className=merge_classes("flex flex-col gap-2", className),
            children=[
                _ImageBox(src, alt, width, height, srcset, sizes, ratio, fit, lazy, fallback, ""),
                figcaption(caption, className="text-sm text-zinc-500"),
            ],
        )
        if caption
        else _ImageBox(src, alt, width, height, srcset, sizes, ratio, fit, lazy, fallback, className)
    )


@component
def Card(title: str = "", *content, children=None, description: str = "", icon: str = "", highlight: bool = False, className: str = ""):
    """A panel. The title, description and `icon` (an `Icon` name, shown in a
    tinted tile beside the title) are optional; the content goes below, after
    the title by position, `Card("Plan", p("..."), p("..."))`, or as
    `children=`. A card without a title takes `Card("", ...)`.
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
            content,
            children,
        ],
    )


@component
def Stack(*content, children=None, gap: str = "md", horizontal: bool = False, justify: str = "start", className: str = ""):
    """Lays its children out in a column, or a row with `horizontal=True`:
    `Stack(p("..."), Button("Save"))`, or `children=[...]`. `gap` is "sm",
    "md" or "lg"; `justify` is "start", "center", "end" or "between", e.g.
    `Stack(Button("Cancel"), Button("Delete"), horizontal=True, justify="end")`
    for a row of buttons at the bottom of a dialog."""
    return div(
        content,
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
def Page(
    title: str,
    *content,
    children=None,
    lang: str = "en",
    embedded: bool = False,
    className: str = "",
):
    """A whole page that looks finished with no classes: the title as its
    heading, the content in a centred column at a readable width, evenly
    spaced. Plain text, paragraphs, `h2` headings and lists placed straight
    in it get a finished look too::

        @component
        def App():
            query, set_query = state("")
            found = [x for x in PEOPLE if query.lower() in x["name"].lower()]
            return Page(
                "Team directory",
                TextField(query, set_query, label="Search"),
                f"{len(found)} people",
                ul([li(strong(x["name"]), " · ", x["role"], key=x["name"]) for x in found]),
            )

    It names the browser tab after `title`, through `page_title()`, so a
    pre-rendered page carries it too. The content is the page's `main`
    landmark, with `title` as its `h1`, so screen readers can jump to both,
    and `lang` is its language, for them to read it in.

    Inside a `Router`, each page returns its own `Page(...)`: the tab shows
    the page on screen's title, and the layout around the `Router` stays
    outside the column. Around the `Router`, use a `div`, not `main`: each
    `Page` is the page's `main`, and a page has only one.

    `embedded=True` is the same look shown inside another page, as in a
    preview or a docs page: a `section` with an `h2`, and the tab's title
    left alone. An app's own page never needs it."""
    return (
        _EmbeddedPage(title, content, children=children, lang=lang, className=className)
        if embedded
        else _FullPage(title, content, children=children, lang=lang, className=className)
    )


@component
def _FullPage(title: str, *content, children=None, lang: str = "en", className: str = ""):
    page_title(title)
    return main(
        h1(title, className=_HEADING),
        div(content, children, className=_CONTENT),
        lang=lang,
        className=merge_classes(_COLUMN, className),
    )


@component
def _EmbeddedPage(title: str, *content, children=None, lang: str = "en", className: str = ""):
    return section(
        h2(title, className=_HEADING),
        div(content, children, className=_CONTENT),
        lang=lang,
        className=merge_classes(_COLUMN, className),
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
    id: str = "",
    autocomplete: str = "",
    on_blur: Optional[Callable[[], None]] = None,
    className: str = "",
):
    """A text box with an optional label, hint and leading `icon`. `on_input`
    receives the text on every keystroke. `error` shows the box in red with
    the message under it, in place of the hint.

    `id` is the box's id, for `focus(id)`: a form can move the keyboard to
    its first field with an error. `autocomplete` tells the browser what the
    box holds, so it can offer what it knows: `"name"`, `"email"`, `"tel"`,
    `"username"`, `"current-password"`, `"new-password"`, `"one-time-code"`,
    or `"off"`. `on_blur` runs when the box loses focus, for checking a
    field once the person has left it rather than at every keystroke.

    Without a `label`, screen readers name the box by its `placeholder`:
    give it one or the other. They read the hint, or the error, after the
    name."""
    generated = unique_id("field")
    field = id if id else generated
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
                        id=id if id else None,
                        type=type,
                        value=value,
                        autocomplete=autocomplete if autocomplete else None,
                        placeholder=placeholder,
                        aria_label=label if label else placeholder if placeholder else None,
                        aria_invalid="true" if error else None,
                        aria_describedby=f"{field}-error" if error else f"{field}-hint" if hint else None,
                        on_input=on_input,
                        on_blur=on_blur,
                        className=merge_classes(
            "h-10 w-full rounded-lg bg-white px-3 text-sm text-zinc-950 "
                        "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset transition duration-150 forced-colors:border "
                        "placeholder:text-zinc-500 focus:outline-4 focus:outline-offset-0 "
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
                id=f"{field}-error",
                className="flex items-center gap-1.5 text-xs font-medium text-red-600",
                children=[Icon("error", size="sm"), span(error)],
            )
            if error
            else span(hint, id=f"{field}-hint", className="text-xs text-zinc-500")
            if hint
            else None,
        ],
    )


@component
def Textarea(
    value: str,
    on_input: Callable[[str], None],
    label: str = "",
    placeholder: str = "",
    hint: str = "",
    error: str = "",
    rows: int = 4,
    max_length: int = 0,
    autogrow: bool = False,
    variant: str = "outline",
    disabled: bool = False,
    className: str = "",
):
    """A box for longer text: a bio, a comment, a message. `on_input`
    receives the text on every keystroke. `error` shows it in red with the
    message under it, in place of the hint.

    `max_length` stops the text at that many characters and counts them
    under the box, turning amber near the end. `autogrow=True` lets the box
    grow with its text (up to 18rem) where the browser can, starting from
    `rows` lines. `variant` is "outline" (a white box with an edge) or
    "filled" (a soft grey box that turns white while you type).

    Screen readers read the hint or the error, and the count, after the
    name. Without a `label`, they name the box by its `placeholder`."""
    box = unique_id("textarea")
    count = len(value)
    described = " ".join(
        [f"{box}-error" if error else f"{box}-hint" if hint else ""] + [f"{box}-count" if max_length else ""]
    ).strip()
    return label(
        className="group/field flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-zinc-800") if label else None,
            textarea(
                value=value,
                placeholder=placeholder,
                rows=rows,
                maxlength=max_length if max_length else None,
                disabled=disabled,
                aria_label=label if label else placeholder if placeholder else None,
                aria_invalid="true" if error else None,
                aria_describedby=described if described else None,
                on_input=on_input,
                className=merge_classes(
                    "block w-full rounded-xl px-3.5 py-2.5 text-sm/6 text-zinc-950 transition duration-150 "
                    "placeholder:text-zinc-500 focus:outline-4 focus:outline-offset-0 disabled:cursor-not-allowed "
                    "disabled:opacity-50 motion-reduce:transition-none forced-colors:border "
                    + ("field-sizing-content max-h-72 resize-none " if autogrow else "resize-y ")
                    + (
                        "bg-white shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset "
                        if variant == "outline"
                        else "bg-zinc-950/[0.04] ring-1 ring-inset hover:bg-zinc-950/[0.06] focus:bg-white "
                    )
                    + (
                        "ring-red-300 focus:ring-red-500 focus:outline-red-500/15"
                        if error
                        else "ring-zinc-950/12 hover:ring-zinc-950/20 focus:ring-accent focus:outline-accent/10"
                        if variant == "outline"
                        else "ring-transparent focus:ring-accent focus:outline-accent/10"
                    ),
                    className,
                ),
            ),
            div(
                className="flex items-start justify-between gap-3",
                children=[
                    span(
                        id=f"{box}-error",
                        className="flex items-center gap-1.5 text-xs font-medium text-red-600",
                        children=[Icon("error", size="sm"), span(error)],
                    )
                    if error
                    else span(hint, id=f"{box}-hint", className="text-xs text-zinc-500")
                    if hint
                    else span(),
                    span(
                        f"{count}/{max_length}",
                        id=f"{box}-count",
                        className="shrink-0 text-xs tabular-nums transition-colors "
                        + (
                            "font-medium text-red-600"
                            if count >= max_length
                            else "font-medium text-amber-700"
                            if count >= max_length * 0.9
                            else "text-zinc-500"
                        ),
                    )
                    if max_length
                    else None,
                ],
            )
            if error or hint or max_length
            else None,
        ],
    )


@component
def Checkbox(checked: bool, on_change: Callable[[bool], None], label: str, description: str = "", disabled: bool = False, className: str = ""):
    """A checkbox with its label, and an optional description under it.
    Clicking anywhere on it toggles it; it is a real checkbox underneath, so
    keyboards and forms treat it as one.
    `disabled` locks it as it is: it is dimmed, and neither mouse nor keyboard can toggle it.
    Screen readers read the description after the label."""
    box = unique_id("checkbox")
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
                aria_describedby=f"{box}-description" if description else None,
                disabled=disabled,
                on_change=on_change,
                className="peer sr-only",
            ),
            span(
                className="mt-px flex size-[18px] shrink-0 items-center justify-center rounded-[6px] "
                "transition duration-150 peer-focus-visible:outline-3 "
                "peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent/50 "
                "motion-reduce:transition-none forced-colors:border forced-colors:border-[color:CanvasText] "
                + ("" if disabled else "group-active:scale-90 ")
                + (
                    "bg-accent bg-linear-to-b from-white/15 to-transparent text-accent-contrast ring-1 ring-accent-strong "
                    "inset-shadow-[0_1px_0_rgb(255_255_255/0.18)] shadow-sm shadow-accent/30 "
                    "forced-colors:forced-color-adjust-none forced-colors:border-[color:CanvasText] "
                    "forced-colors:bg-[color:CanvasText] forced-colors:text-[color:Canvas]"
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
                    span(description, id=f"{box}-description", className="text-sm text-zinc-500") if description else None,
                ],
            ),
        ],
    )


@component
def RadioGroup(
    options: list,
    value: str,
    on_change: Callable[[str], None],
    label: str = "",
    variant: str = "list",
    columns: int = 1,
    disabled: bool = False,
    className: str = "",
):
    """Pick one of a few choices. Each option is a string, or a dict with a
    `value`, a `label`, and optionally a `description` and `disabled`.
    `on_change` receives the value of the option picked.

    `variant` is "list" (round buttons, one under another) or "cards"
    (each choice a tile, `columns` to a row, the picked one outlined).

    These are real radio buttons, so a keyboard moves between the choices
    with the arrow keys, and Tab enters and leaves the group in one step.
    `label` names the group for screen readers, which read each choice's
    description after its label."""
    group = unique_id("radio")
    items = [
        {"value": option, "label": option} if isinstance(option, str) else option for option in options
    ]
    cards = variant == "cards"
    return fieldset(
        disabled=disabled,
        className=merge_classes("flex min-w-0 flex-col gap-3", className),
        children=[
            legend(label, className="mb-3 text-sm font-medium text-zinc-800") if label else None,
            span(
                className="grid gap-3 "
                + ("sm:grid-cols-2" if cards and columns == 2 else "sm:grid-cols-3" if cards and columns >= 3 else ""),
                children=[
                    _RadioChoice(
                        group,
                        i,
                        item,
                        item["value"] == value,
                        cards,
                        disabled or item.get("disabled", False),
                        on_change,
                    )
                    for i, item in enumerate(items)
                ],
            ),
        ],
    )


@component
def _RadioChoice(group: str, i: int, item: dict, picked: bool, cards: bool, off: bool, on_change: Callable[[str], None]):
    description = item.get("description", "")
    return label(
        className="group relative flex items-start gap-3 select-none "
        + ("cursor-not-allowed opacity-50 " if off else "cursor-pointer ")
        + (
            "rounded-xl p-4 ring-1 transition duration-150 motion-reduce:transition-none "
            "has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent/50 "
            "forced-colors:border "
            + (
                "bg-accent-soft ring-2 ring-accent forced-colors:border-[color:Highlight] "
                if picked
                else "bg-white ring-zinc-950/10 shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                + ("" if off else "hover:ring-zinc-950/20 hover:shadow-sm ")
            )
            if cards
            else ""
        ),
        children=[
            input(
                type="radio",
                name=group,
                value=item["value"],
                checked=picked,
                disabled=off,
                aria_label=item["label"],
                aria_describedby=f"{group}-{i}-description" if description else None,
                on_change=lambda _: on_change(item["value"]),
                className="peer sr-only",
            ),
            span(
                className="mt-px flex size-[18px] shrink-0 items-center justify-center rounded-full "
                "transition duration-150 motion-reduce:transition-none "
                "forced-colors:border forced-colors:border-[color:CanvasText] "
                + ("order-last ml-auto " if cards else "peer-focus-visible:outline-3 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent/50 ")
                + ("" if off else "group-active:scale-90 ")
                + (
                    "bg-accent bg-linear-to-b from-white/15 to-transparent ring-1 ring-accent-strong "
                    "shadow-sm shadow-accent/30 forced-colors:forced-color-adjust-none "
                    "forced-colors:bg-[color:CanvasText]"
                    if picked
                    else "bg-white ring-1 ring-zinc-950/15 shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                    + ("" if off else "group-hover:ring-accent/40")
                ),
                children=[
                    span(
                        className="size-1.5 rounded-full bg-white transition duration-200 "
                        "ease-[cubic-bezier(.34,1.56,.64,1)] forced-colors:bg-[color:Canvas] "
                        + ("scale-100 opacity-100" if picked else "scale-0 opacity-0")
                    )
                ],
            ),
            span(
                className="flex min-w-0 flex-col gap-0.5",
                children=[
                    span(
                        item["label"],
                        className="text-sm font-medium " + ("text-accent-ink" if cards and picked else "text-zinc-900"),
                    ),
                    span(
                        description,
                        id=f"{group}-{i}-description",
                        className="text-sm " + ("text-zinc-600" if cards and picked else "text-zinc-500"),
                    )
                    if description
                    else None,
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
    a click on the label can toggle it. Screen readers read the description
    after the label."""
    switch = unique_id("switch")
    # A label around the button: a click on the text presses the switch, and
    # the text belongs to it, so it is exempt from contrast rules when the
    # switch is disabled, as WCAG allows.
    return label(
        for_=f"{switch}-control",
        className=merge_classes(
            "flex w-fit items-start gap-3" + (" cursor-not-allowed opacity-50" if disabled else ""), className
        ),
        children=[
            button(
                id=f"{switch}-control",
                type="button",
                role="switch",
                aria_checked="true" if checked else "false",
                aria_label=label if label else None,
                aria_describedby=f"{switch}-description" if description and label else None,
                disabled=disabled,
                on_click=lambda: on_change(not checked) if not disabled else None,
                className="group/switch relative mt-px inline-flex h-6 w-11 shrink-0 items-center "
                + ("cursor-not-allowed " if disabled else "cursor-pointer ")
                + "rounded-full p-0.5 transition-colors duration-200 ease-out motion-reduce:transition-none " + ACCENT_RING + " "
                + "forced-colors:border forced-colors:border-[color:CanvasText] forced-colors:p-px "
                + (
                    "bg-accent inset-shadow-[0_1px_2px_rgb(0_0_0/0.25)] "
                    "forced-colors:forced-color-adjust-none forced-colors:border-[color:CanvasText] "
                    "forced-colors:bg-[color:CanvasText] justify-end"
                    if checked
                    else "bg-zinc-200 inset-shadow-[0_1px_2px_rgb(0_0_0/0.1)] justify-start"
                    + ("" if disabled else " hover:bg-zinc-300")
                ),
                children=[
                    span(
                        className="h-5 w-5 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.25),0_1px_1px_rgb(0_0_0/0.06)] "
                        "transition-all duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] motion-reduce:transition-none "
                        "forced-colors:forced-color-adjust-none "
                        + ("forced-colors:bg-[color:Canvas]" if checked else "forced-colors:bg-[color:CanvasText]")
                        + ("" if disabled else " group-active/switch:w-6"),
                    ),
                ],
            ),
            span(
                className="flex flex-col gap-0.5 select-none " + ("cursor-not-allowed" if disabled else "cursor-pointer"),
                children=[
                    span(label, className="text-sm font-medium text-zinc-900"),
                    span(description, id=f"{switch}-description", className="text-sm text-zinc-500") if description else None,
                ],
            )
            if label
            else None,
        ],
    )


@component
def Slider(
    value: float,
    on_input: Callable[[float], None],
    label: str = "",
    min: float = 0,
    max: float = 100,
    step: float = 1,
    suffix: str = "",
    variant: str = "default",
    disabled: bool = False,
    className: str = "",
):
    """Pick a number in a range by dragging, or with the arrow keys. `on_input`
    receives the number as it moves. `label` and the value (with `suffix`,
    such as "%") sit above the bar.

    `variant` is "default" (a thin bar with a round handle) or "thick" (a
    tall bar the fill runs through, with the handle inside it).

    It is a real range input, so keyboards, touch and forms treat it as one:
    arrows move it a `step`, Page Up and Page Down further, Home and End to
    the ends. Screen readers read the value with its `suffix`."""
    slider = unique_id("slider")
    thick = variant == "thick"
    # The handle's centre runs from half its width in from one end to half its
    # width in from the other, so the fill ends there, not at the bare percentage.
    thumb = 24 if thick else 18
    part = (min(max(value, min), max) - min) / (max - min) * 100 if max > min else 0
    reach = thumb - part * thumb / 100 if thick else thumb / 2 - part * thumb / 100
    return div(
        className=merge_classes(
            "flex w-full flex-col gap-2.5 " + ("opacity-50" if disabled else ""), className
        ),
        children=[
            label(
                for_=slider,
                className="flex items-center justify-between text-sm",
                children=[
                    span(label, className="font-medium text-zinc-800"),
                    span(f"{value}{suffix}", aria_hidden="true", className="text-zinc-500 tabular-nums"),
                ],
            )
            if label
            else None,
            div(
                className="relative flex items-center " + ("h-6" if thick else "h-[18px]"),
                children=[
                    div(
                        className="absolute inset-x-0 overflow-hidden rounded-full forced-colors:border forced-colors:border-[color:CanvasText] "
                        + (
                            "h-6 bg-zinc-950/[0.06] inset-shadow-[0_1px_2px_rgb(24_24_27/0.1)]"
                            if thick
                            else "h-1.5 bg-zinc-950/[0.08] inset-shadow-[0_1px_1px_rgb(24_24_27/0.08)]"
                        ),
                        children=[
                            div(
                                style=f"width: calc({part}% + {reach}px)",
                                className="h-full rounded-full bg-accent bg-linear-to-b from-white/15 to-transparent "
                                "forced-colors:forced-color-adjust-none forced-colors:bg-[color:CanvasText] forced-colors:bg-none",
                            )
                        ],
                    ),
                    input(
                        type="range",
                        id=slider,
                        # After min, max and step: set first, the browser would fit the
                        # value to the default 0 to 100 in steps of 1, and keep it there.
                        min=min,
                        max=max,
                        step=step,
                        value=value,
                        disabled=disabled,
                        aria_label=label if label else None,
                        aria_valuetext=f"{value}{suffix}",
                        on_input=on_input,
                        className="relative m-0 w-full appearance-none bg-transparent focus:outline-none "
                        "[&::-webkit-slider-runnable-track]:h-full [&::-moz-range-track]:h-full "
                        "[&::-moz-range-track]:bg-transparent "
                        + _THUMB
                        + ("cursor-not-allowed " if disabled else "cursor-grab active:cursor-grabbing ")
                        + (
                            "h-6 [&::-webkit-slider-thumb]:size-6 [&::-webkit-slider-thumb]:border-[3px] "
                            "[&::-webkit-slider-thumb]:border-solid [&::-webkit-slider-thumb]:border-transparent "
                            "[&::-webkit-slider-thumb]:bg-clip-padding "
                            "[&::-webkit-slider-thumb]:shadow-[0_1px_3px_rgb(24_24_27/0.3)] "
                            "[&::-moz-range-thumb]:size-6 [&::-moz-range-thumb]:border-[3px] "
                            "[&::-moz-range-thumb]:border-solid [&::-moz-range-thumb]:border-transparent "
                            "[&::-moz-range-thumb]:bg-clip-padding "
                            "[&::-moz-range-thumb]:shadow-[0_1px_3px_rgb(24_24_27/0.3)] "
                            if thick
                            else "h-[18px] [&::-webkit-slider-thumb]:size-[18px] "
                            "[&::-webkit-slider-thumb]:shadow-[0_0_0_1px_rgb(24_24_27/0.12),0_1px_3px_rgb(24_24_27/0.2)] "
                            "[&::-moz-range-thumb]:size-[18px] [&::-moz-range-thumb]:border-0 "
                            "[&::-moz-range-thumb]:shadow-[0_0_0_1px_rgb(24_24_27/0.12),0_1px_3px_rgb(24_24_27/0.2)] "
                        )
                        + (
                            ""
                            if disabled
                            else "hover:[&::-webkit-slider-thumb]:scale-110 hover:[&::-moz-range-thumb]:scale-110 "
                            "active:[&::-webkit-slider-thumb]:scale-95 active:[&::-moz-range-thumb]:scale-95"
                        ),
                    ),
                ],
            ),
        ],
    )


@component
def Select(value: str, options: list, on_change: Callable[[str], None], label: str = "", placeholder: str = "", className: str = ""):
    """A drop-down of `options`, a list of strings. `on_change` receives the
    option picked. `placeholder` is shown while `value` is `""`, and can't be
    picked itself."""
    return label(
        className="group/field flex flex-col gap-1.5",
        children=[
            span(label, className="text-sm font-medium text-zinc-800") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    select(
                        value=value,
                        aria_label=label if label else None,
                        on_change=on_change,
                        className=merge_classes(
            "h-10 w-full cursor-pointer appearance-none rounded-lg bg-white pr-9 pl-3 text-sm "
                        + ("text-zinc-500 " if placeholder and value == "" else "text-zinc-950 ") +
                        "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset ring-zinc-950/12 "
                        "transition duration-150 hover:ring-zinc-950/20 focus:outline-4 focus:outline-offset-0 "
                        "focus:outline-accent/10 focus:ring-accent forced-colors:border", className
        ),
                        # The placeholder is its own option, with a fixed value="": one
                        # made in the comprehension below lost its empty value, so the
                        # select matched nothing and showed a blank box (#95).
                        children=[option(placeholder, value="", disabled=True) if placeholder else None]
                        + [option(choice, value=choice, key=choice) for choice in options],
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
def Combobox(
    options: list,
    value: str,
    on_change: Callable[[str], None],
    label: str = "",
    placeholder: str = "Search…",
    empty: str = "No results",
    variant: str = "field",
    className: str = "",
):
    """Pick one of many options by typing part of it. `options` is a list
    of strings; `on_change` receives the one picked.

    `variant` is "field" (a text box: type, and the matches open under it)
    or "button" (a button showing the choice, opening a search box with the
    list under it, for forms where the choice matters more than typing).

    The arrow keys move through the matches, Enter picks, and Escape or Tab
    closes, putting back the choice there was. Screen readers hear it as a
    combo box, the option the arrow keys reach, and "No results" when
    nothing matches."""
    combo = unique_id("combobox")
    field = variant == "field"
    open, set_open = state(False)
    query, set_query = state(value if field else "")
    active, set_active = state(0)
    # Enter picks when it comes up, if it went down here: picked on the way
    # down, the focus would be on the button by the time the browser turns
    # that same press into a click, and the click would open the list again.
    armed, set_armed = state(False)
    # While the box still shows the choice, every option is a match: the
    # list filters once something else is typed.
    matches = options if query == "" or (field and query == value) else [
        option for option in options if query.lower() in option.lower()
    ]
    home = f"{combo}-input" if field else f"{combo}-trigger"
    return div(
        className=merge_classes("relative flex w-full flex-col gap-1.5", className),
        children=[
            span(label, id=f"{combo}-label", className="text-sm font-medium text-zinc-800") if label else None,
            button(
                id=f"{combo}-trigger",
                type="button",
                aria_haspopup="listbox",
                aria_expanded="true" if open else "false",
                aria_labelledby=f"{combo}-label {combo}-trigger" if label else None,
                on_click=lambda: (set_query(""), set_active(0), set_open(not open), focus(f"{combo}-input")),
                className="flex h-10 w-full items-center justify-between gap-2 rounded-lg bg-white px-3 text-left "
                "text-sm shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-zinc-950/12 ring-inset transition "
                "hover:ring-zinc-950/20 forced-colors:border " + ACCENT_RING,
                children=[
                    span(value if value else placeholder, className="truncate " + ("text-zinc-950" if value else "text-zinc-500")),
                    span(className="text-zinc-400", children=[Icon("chevrons-up-down", size="sm")]),
                ],
            )
            if not field
            else None,
            div(
                on_click=lambda: (set_open(False), set_query(value if field else "")),
                className="fixed inset-0 z-40",
            )
            if open
            else None,
            div(
                className=(
                    "relative z-50"
                    if field
                    else "absolute top-full left-0 z-50 mt-2 w-full min-w-60 overflow-hidden rounded-xl bg-white/95 "
                    "ring-1 ring-zinc-950/[0.08] backdrop-blur-xl forced-colors:border "
                    "shadow-[0_2px_6px_rgb(24_24_27/0.05),0_16px_40px_-12px_rgb(24_24_27/0.25)] transition duration-200 "
                    "ease-[cubic-bezier(.34,1.56,.64,1)] starting:-translate-y-1 starting:scale-95 starting:opacity-0 "
                    "origin-top motion-reduce:transition-none"
                ),
                children=[
                    div(
                        className="relative flex items-center"
                        + ("" if field else " border-b border-zinc-950/[0.06]"),
                        children=[
                            span(
                                className="pointer-events-none absolute left-3 text-zinc-400",
                                children=[Icon("search", size="sm")],
                            ),
                            input(
                                id=f"{combo}-input",
                                type="text",
                                role="combobox",
                                value=query,
                                placeholder=placeholder,
                                autocomplete="off",
                                aria_labelledby=f"{combo}-label" if label else None,
                                aria_label=None if label else placeholder,
                                aria_autocomplete="list",
                                aria_expanded="true" if open else "false",
                                aria_controls=f"{combo}-list" if open and matches else None,
                                aria_activedescendant=f"{combo}-option-{active}" if open and matches else None,
                                on_input=lambda text: (set_query(text), set_active(0), set_open(True)),
                                on_click=lambda: set_open(True),
                                on_keydown=lambda key: (set_active(0), set_open(True))
                                if key == "ArrowDown" and not open
                                else set_active((active + 1) % len(matches))
                                if key == "ArrowDown" and matches
                                else set_active((active - 1) % len(matches))
                                if key == "ArrowUp" and matches
                                else set_armed(True)
                                if key == "Enter" and open and matches
                                else (set_open(False), set_query(value if field else ""), focus(home))
                                if key == "Escape"
                                else (set_open(False), set_query(value if field else ""))
                                if key == "Tab"
                                else None,
                                on_keyup=lambda key: (
                                    set_armed(False),
                                    set_open(False),
                                    set_query(matches[active] if field else ""),
                                    on_change(matches[active]),
                                    focus(home),
                                )
                                if key == "Enter" and armed and open and matches
                                else None,
                                className="w-full pr-9 pl-9 text-sm text-zinc-950 placeholder:text-zinc-500 "
                                + (
                                    "h-10 rounded-lg bg-white shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset "
                                    "ring-zinc-950/12 transition duration-150 hover:ring-zinc-950/20 focus:ring-accent "
                                    "focus:outline-4 focus:outline-offset-0 focus:outline-accent/10 forced-colors:border"
                                    if field
                                    else "h-11 bg-transparent focus:outline-none"
                                ),
                            ),
                            button(
                                type="button",
                                tabindex="-1",
                                aria_hidden="true",
                                on_click=lambda: (set_active(0), set_open(not open), focus(home)),
                                className="absolute right-1.5 grid size-7 place-items-center rounded-md text-zinc-400 "
                                "transition hover:bg-zinc-950/5 hover:text-zinc-600",
                                children=[Icon("chevrons-up-down", size="sm")],
                            )
                            if field
                            else None,
                        ],
                    )
                    if field or open
                    else None,
                    div(
                        className=(
                            "absolute top-full left-0 mt-2 w-full overflow-hidden rounded-xl bg-white/95 ring-1 "
                            "ring-zinc-950/[0.08] backdrop-blur-xl forced-colors:border "
                            "shadow-[0_2px_6px_rgb(24_24_27/0.05),0_16px_40px_-12px_rgb(24_24_27/0.25)] transition "
                            "duration-200 ease-[cubic-bezier(.34,1.56,.64,1)] starting:-translate-y-1 starting:scale-95 "
                            "starting:opacity-0 origin-top motion-reduce:transition-none"
                            if field
                            else ""
                        ),
                        children=[
                            ul(
                                id=f"{combo}-list",
                                role="listbox",
                                aria_labelledby=f"{combo}-label" if label else None,
                                aria_label=None if label else placeholder,
                                className="flex max-h-64 flex-col gap-px overflow-y-auto p-1.5",
                                children=[
                                    li(
                                        key=option,
                                        id=f"{combo}-option-{i}",
                                        role="option",
                                        aria_selected="true" if option == value else "false",
                                        on_click=lambda: (
                                            set_open(False),
                                            set_query(option if field else ""),
                                            on_change(option),
                                            focus(home),
                                        ),
                                        on_mouseenter=lambda: set_active(i),
                                        className="flex h-9 cursor-pointer items-center gap-2.5 rounded-lg px-2.5 text-sm "
                                        "transition-colors duration-75 select-none forced-colors:forced-color-adjust-none "
                                        + (
                                            "bg-zinc-100 text-zinc-950 forced-colors:bg-[color:CanvasText] "
                                            "forced-colors:text-[color:Canvas]"
                                            if i == active
                                            else "text-zinc-700 forced-colors:text-[color:CanvasText]"
                                        ),
                                        children=[
                                            span(
                                                className="text-accent-ink transition "
                                                + ("opacity-100" if option == value else "opacity-0"),
                                                children=[Icon("check", size="sm")],
                                            ),
                                            span(option, className="flex-1 truncate"),
                                        ],
                                    )
                                    for i, option in enumerate(matches)
                                ],
                            )
                            if matches
                            else None,
                            p(empty, role="status", className="px-4 py-6 text-center text-sm text-zinc-500")
                            if not matches
                            else None,
                        ],
                    )
                    if open
                    else None,
                ],
            )
            if field or open
            else None,
        ],
    )


@component
def Tabs(
    tabs: list,
    selected: str,
    on_select: Callable[[str], None],
    *content,
    variant: str = "pills",
    className: str = "",
    children=None,
):
    """A row of tabs, a list of strings. `on_select` receives the tab picked.
    `variant` is "pills" (a segmented control) or "underline".

    Pass the selected tab's content after `on_select`, by position, or as
    `children=`, and it is shown under the row, in a panel tied to its tab,
    so a screen reader says which tab it belongs to::

        Tabs(["Profile", "Team"], tab, set_tab, Profile() if tab == "Profile" else Team())

    The row is one stop for the Tab key, on the selected tab. The arrow
    keys move to the next or previous tab and select it, and Home and End to
    the first and last."""
    row = unique_id("tabs")
    last = len(tabs) - 1
    # Where the selected tab is: empty when `selected` is none of them.
    at = [i for i, tab in enumerate(tabs) if tab == selected]
    return div(
        className="flex flex-col gap-4",
        children=[
            div(
                role="tablist",
                className=merge_classes(
                    "flex gap-2 border-b border-zinc-950/10"
                    if variant == "underline"
                    else "inline-flex w-fit gap-1 rounded-xl bg-zinc-950/[0.04] p-1 ring-1 ring-inset ring-zinc-950/[0.04]",
                    className,
                ),
                children=[
                    # A div, not a button: spidder keeps the arrow keys, Home
                    # and End on it from scrolling the page as well.
                    div(
                        tab,
                        key=tab,
                        id=f"{row}-{i}",
                        role="tab",
                        aria_selected="true" if tab == selected else "false",
                        aria_controls=f"{row}-panel" if tab == selected else None,
                        tabindex="0" if tab == selected or (i == 0 and not at) else "-1",
                        on_click=lambda: on_select(tab),
                        on_keydown=lambda key: (on_select(tabs[(i + 1) % len(tabs)]), focus(f"{row}-{(i + 1) % len(tabs)}"))
                        if key == "ArrowRight"
                        else (on_select(tabs[(i - 1) % len(tabs)]), focus(f"{row}-{(i - 1) % len(tabs)}"))
                        if key == "ArrowLeft"
                        else (on_select(tabs[0]), focus(f"{row}-0"))
                        if key == "Home"
                        else (on_select(tabs[last]), focus(f"{row}-{last}"))
                        if key == "End"
                        else None,
                        className="relative cursor-pointer text-sm font-medium transition duration-150 select-none "
                        "motion-reduce:transition-none " + ACCENT_RING + " "
                        + (
                            (
                                "mb-[-1px] rounded-t-md px-3 pt-1.5 pb-3 after:absolute after:inset-x-2 after:bottom-0 "
                                "after:h-0.5 after:rounded-full after:transition "
                                + (
                                    "text-zinc-950 after:bg-accent forced-colors:after:forced-color-adjust-none "
                                    "forced-colors:after:h-1 forced-colors:after:bg-[color:CanvasText]"
                                    if tab == selected
                                    else "text-zinc-600 after:bg-transparent hover:text-zinc-800 hover:after:bg-zinc-300"
                                )
                            )
                            if variant == "underline"
                            else (
                                "rounded-lg px-3.5 py-1.5 "
                                + (
                                    "bg-white text-zinc-950 ring-1 ring-zinc-950/[0.06] forced-colors:forced-color-adjust-none "
                                    "forced-colors:bg-[color:CanvasText] forced-colors:text-[color:Canvas] "
                                    "shadow-[0_1px_2px_rgb(24_24_27/0.08),0_2px_6px_-2px_rgb(24_24_27/0.06)]"
                                    if tab == selected
                                    else "text-zinc-600 hover:bg-white/60 hover:text-zinc-900"
                                )
                            )
                        ),
                    )
                    for i, tab in enumerate(tabs)
                ],
            ),
            div(
                content,
                children,
                id=f"{row}-panel",
                role="tabpanel",
                aria_labelledby=f"{row}-{at[0]}" if at else None,
                tabindex="0",
                # Without children the panel is empty, and hidden: Tabs is then
                # just the row, with its content placed by the caller.
                className="rounded-lg empty:hidden " + ACCENT_RING,
            ),
        ],
    )


@component
def Alert(title: str, *content, children=None, tone: str = "info", on_close: Optional[Callable[[], None]] = None, className: str = ""):
    """A message box with an icon. `tone` is "info", "success", "warning" or
    "error". Screen readers read an error or a warning out as soon as it
    appears, interrupting; an info or success message waits its turn. When
    `on_close` is given, a close button sits in the top-right corner and runs
    `on_close` on a click; the app decides whether to hide the alert, so the
    alert keeps no state of its own.

    The message goes after the title, by position, or as `children=`::

        Alert("Saved", p("Your changes are live."), tone="success")"""
    return div(
        role="alert" if tone == "error" or tone == "warning" else "status",
        className=merge_classes(
            "relative flex gap-3.5 overflow-hidden rounded-xl bg-white p-4 text-sm ring-1 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04)] forced-colors:border "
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
                className="flex flex-col gap-1 pt-1" + (" pr-8" if on_close else ""),
                children=[
                    span(title, className="font-semibold text-zinc-950"),
                    div(content, children, className="text-zinc-600"),
                ],
            ),
            button(
                type="button",
                aria_label="Dismiss",
                on_click=on_close,
                className="absolute top-3 right-3 cursor-pointer rounded-md p-1 text-zinc-500 transition hover:text-zinc-700 "
                + ACCENT_RING,
                children=[Icon("x", size="sm")],
            )
            if on_close
            else None,
        ],
    )


@component
def Toast(message: str, on_close: Callable[[], None], seconds: float = 5, tone: str = "info", title: str = "", className: str = ""):
    """A message in the corner of the screen that closes itself after
    `seconds` (a thin bar shows the time left), or when its close button is
    clicked or Escape pressed in it. `tone` is "info", "success" or
    "error". Show it conditionally and hide it in `on_close`::

        Toast("Saved", on_close=lambda: set_saved(False)) if saved else None

    The time stops while the pointer is over it or focus is in it, so
    nobody loses it while reading it or reaching for its button."""
    # The time left, in tenths of a second, counted down only while nothing
    # holds the toast open.
    left, set_left = state(round(seconds * 10))
    hovered, set_hovered = state(False)
    focused, set_focused = state(False)
    every(0.1, lambda: (on_close() if left <= 1 else set_left(left - 1)) if not hovered and not focused else None)
    return div(
        role="status",
        on_mouseenter=lambda: set_hovered(True),
        on_mouseleave=lambda: set_hovered(False),
        on_focusin=lambda: set_focused(True),
        on_focusout=lambda: set_focused(False),
        on_keydown=lambda key: on_close() if key == "Escape" else None,
        className=merge_classes(
            "fixed right-6 bottom-6 z-50 flex w-84 items-start gap-3 overflow-hidden rounded-2xl "
        "bg-zinc-900/95 p-4 text-sm text-white ring-1 ring-white/10 backdrop-blur-md "
        "shadow-[0_16px_40px_-12px_rgb(0_0_0/0.45)] transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] "
        "starting:translate-y-4 starting:scale-95 starting:opacity-0 motion-reduce:transition-none forced-colors:border", className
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
                style=f"transform: scaleX({left / round(seconds * 10)})",
                className="absolute inset-x-0 bottom-0 h-0.5 origin-left transition-transform duration-100 ease-linear "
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
def Tooltip(
    text: str,
    *content,
    children=None,
    side: str = "top",
    shortcut: str = "",
    variant: str = "dark",
    className: str = "",
):
    """A short label that appears beside its content while the pointer is
    over it or the keyboard focus is on it, after a moment's pause:
    `Tooltip("Copy link", button(Icon("copy"), aria_label="Copy link"))`, or
    `children=[...]`.
    `side` is "top", "bottom", "left" or "right"; `shortcut` shows a key
    after the text, such as "⌘C". `variant` is "dark" or "light".

    It stays while the pointer moves onto it, and Escape hides it.

    Screen readers do not read it: it is for people who see the screen.
    Give the control its own name with the same words, as in
    `button(aria_label="Copy", ...)`, so everyone gets it."""
    dismissed, set_dismissed = state(False)
    dark = variant == "dark"
    return span(
        className="group/tip relative inline-flex",
        on_keydown=lambda key: set_dismissed(True) if key == "Escape" else None,
        on_mouseenter=lambda: set_dismissed(False),
        on_focusin=lambda: set_dismissed(False),
        children=[
            content,
            children,
            span(
                role="tooltip",
                className=merge_classes(
                    # Hidden, it is display: none, so a tip near the edge of the
                    # screen never makes the page scroll sideways. The fade still
                    # runs: display waits out the transition, and the starting:
                    # values are where it fades in from (important, or the hover
                    # rules, which are more specific, would win). Invisible
                    # until the pause is over, so it cannot catch the pointer.
                    "pointer-events-none absolute z-50 hidden invisible w-max max-w-64 items-center gap-2 rounded-lg "
                    "px-2.5 py-1.5 text-xs/5 font-medium opacity-0 transition-[opacity,translate,scale,visibility,display] "
                    "transition-discrete duration-150 ease-out scale-95 starting:invisible! starting:opacity-0! "
                    "starting:scale-95! motion-reduce:transition-none forced-colors:border "
                    # A margin of hover round it, so the pointer can cross the gap.
                    "before:absolute before:-inset-2 before:content-[''] "
                    + _PLACE[side]
                    + " "
                    + _FROM[side]
                    + (
                        " "
                        if dismissed
                        else " group-hover/tip:pointer-events-auto group-hover/tip:flex group-hover/tip:visible group-hover/tip:opacity-100 "
                        "group-hover/tip:scale-100 group-hover/tip:delay-300 group-has-[:focus-visible]/tip:flex "
                        "group-has-[:focus-visible]/tip:visible "
                        "group-has-[:focus-visible]/tip:opacity-100 group-has-[:focus-visible]/tip:scale-100 "
                    )
                    + (
                        "bg-zinc-900 text-white shadow-lg shadow-zinc-950/20"
                        if dark
                        else "bg-white text-zinc-700 ring-1 ring-zinc-950/10 shadow-lg shadow-zinc-950/10"
                    ),
                    className,
                ),
                children=[
                    span(text),
                    kbd(
                        shortcut,
                        aria_hidden="true",
                        className="rounded-md px-1.5 font-sans text-[11px] tracking-wide "
                        + ("bg-white/10 text-zinc-300" if dark else "bg-zinc-100 text-zinc-600"),
                    )
                    if shortcut
                    else None,
                    span(
                        className="absolute size-2 rotate-45 "
                        + _ARROW[side]
                        + (" border-transparent bg-zinc-900" if dark else " border-zinc-950/10 bg-white")
                    ),
                ],
            ),
        ],
    )


@component
def AsyncView(
    loading: bool,
    error: Optional[str] = None,
    *content,
    children=None,
    label: str = "Loading",
    on_retry: Optional[Callable[[], None]] = None,
    className: str = "",
):
    """What to show while data loads: a Spinner while `loading`, an Alert if
    there is an `error` (with a Retry button if you pass `on_retry`), and
    its content once it has arrived: after `error`, by position, or as
    `children=`. Made for the values `fetch` gives::

        users, loading, error, reload = fetch("/api/users")
        AsyncView(loading, error, ul([li(u["name"], key=u["id"]) for u in users]), on_retry=reload)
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
            else div(content, children),
        ],
    )


@component
def Dialog(
    title: str,
    on_close: Callable[[], None],
    *content,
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

        Dialog("Delete project?", lambda: set_asking(False), p("..."), Stack(...)) if asking else None

    The content goes after `on_close`, by position, so `on_close` is passed
    by position too: Python allows no positional argument after a keyword
    one. Or pass `on_close=` and the content as `children=`.

    While it is open, focus stays inside it and the page behind cannot be
    clicked or tabbed to; when it closes, focus returns to where it was.
    `size` is "sm", "md" or "lg". `icon` (an `Icon` name) is shown in a
    glowing badge beside the title; `tone="danger"` makes it red, for
    something that cannot be undone. Screen readers read the title and the
    description when it opens."""
    window = unique_id("dialog")
    return dialog(
        modal=True,
        aria_labelledby=f"{window}-title",
        aria_describedby=f"{window}-description" if description else None,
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
                        "ring-1 ring-zinc-950/10 shadow-[0_24px_64px_-16px_rgb(24_24_27/0.4)] forced-colors:border transition duration-300 "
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
                                            h2(title, id=f"{window}-title", className="text-lg font-semibold tracking-tight text-zinc-950"),
                                            p(description, id=f"{window}-description", className="text-sm/6 text-zinc-500")
                                            if description
                                            else None,
                                        ],
                                    ),
                                ],
                            ),
                            button(
                                type="button",
                                aria_label="Close",
                                on_click=on_close,
                                className="absolute top-4 right-4 cursor-pointer rounded-lg p-1.5 text-zinc-500 transition "
                                "hover:rotate-90 hover:bg-zinc-950/5 hover:text-zinc-700 motion-reduce:hover:rotate-0 "
                                + ACCENT_RING,
                                children=[Icon("x")],
                            ),
                            div(content, children, className="text-sm text-zinc-700"),
                        ],
                    ),
                ],
            ),
        ],
    )


def _calendar_back(day: date, monday_first: bool) -> int:
    """How many days `day` is into its week."""
    return day.weekday() if monday_first else (day.weekday() + 1) % 7


def _calendar_days(month: str, monday_first: bool) -> list:
    """The 42 days a month's page shows: six whole weeks round it."""
    first = date.fromisoformat(month)
    start = first - timedelta(days=_calendar_back(first, monday_first))
    return [(start + timedelta(days=i)).isoformat() for i in range(42)]


def _calendar_move(day: str, days: int) -> str:
    return (date.fromisoformat(day) + timedelta(days=days)).isoformat()


def _calendar_move_months(day: str, months: int) -> str:
    """The same day `months` on, or the month's last day if it is shorter."""
    d = date.fromisoformat(day)
    index = d.month - 1 + months
    year = d.year + index // 12
    month = index % 12 + 1
    following = date(year + 1, 1, 1) if month == 12 else date(year, month + 1, 1)
    length = (following - date(year, month, 1)).days
    return date(year, month, min(d.day, length)).isoformat()


def _calendar_week_edge(day: str, monday_first: bool, end: bool) -> str:
    d = date.fromisoformat(day)
    start = d - timedelta(days=_calendar_back(d, monday_first))
    return (start + timedelta(days=6 if end else 0)).isoformat()


def _calendar_target(day: str, key: str, monday_first: bool) -> str:
    """The day a key moves to from `day`, or "" for a key that moves nowhere."""
    if key == "ArrowRight":
        return _calendar_move(day, 1)
    if key == "ArrowLeft":
        return _calendar_move(day, -1)
    if key == "ArrowDown":
        return _calendar_move(day, 7)
    if key == "ArrowUp":
        return _calendar_move(day, -7)
    if key == "Home":
        return _calendar_week_edge(day, monday_first, False)
    if key == "End":
        return _calendar_week_edge(day, monday_first, True)
    if key == "PageUp":
        return _calendar_move_months(day, -1)
    if key == "PageDown":
        return _calendar_move_months(day, 1)
    return ""


def _calendar_title(month: str) -> str:
    return f"{_MONTHS[int(month[5:7]) - 1]} {month[:4]}"


def _calendar_short(day: str) -> str:
    return f"{int(day[8:])} {_MONTHS[int(day[5:7]) - 1][:3]} {day[:4]}"


def _calendar_long(day: str) -> str:
    weekday = _WEEKDAYS[date.fromisoformat(day).weekday()]
    return f"{weekday}, {int(day[8:])} {_MONTHS[int(day[5:7]) - 1]} {day[:4]}"


@component
def DatePicker(
    value: str,
    on_change: Callable[[str], None],
    label: str = "",
    placeholder: str = "Pick a date",
    min: str = "",
    max: str = "",
    monday_first: bool = False,
    variant: str = "popover",
    className: str = "",
):
    """Pick a day from a calendar. `value` is the day picked, as an ISO
    string such as "2026-12-20" (or "" for none), and `on_change` receives
    the one picked, the same way. `min` and `max`, also ISO strings, keep
    the days before or after them from being picked.

    `variant` is "popover" (a button showing the day, opening the calendar
    under it) or "inline" (the calendar itself, in a card). Weeks start on
    Sunday, or Monday with `monday_first=True`.

    The arrow keys move a day or a week, Home and End to the ends of the
    week, Page Up and Page Down a month; Enter or Space picks, and Escape
    closes. Screen readers hear the whole date of each day, which one is
    picked, and the month as it changes."""
    calendar = unique_id("calendar")
    popover = variant == "popover"
    today = date.today().isoformat()
    start = value if value else today
    open, set_open = state(False)
    month, set_month = state(start[:8] + "01")
    focused, set_focused = state(start)
    # Enter and Space pick when they come up, if they went down on a day:
    # picked on the way down, the focus would be back on the button by the
    # time the browser turns that same press into a click, opening it again.
    armed, set_armed = state(False)
    days = _calendar_days(month, monday_first)
    # The day in reach of Tab: the one the keys are on, if this page shows
    # it, or else the 1st.
    reach = focused if focused[:7] == month[:7] else month
    names = _WEEKDAYS if monday_first else _WEEKDAYS[6:] + _WEEKDAYS[:6]
    return div(
        className=merge_classes("relative flex w-fit flex-col gap-1.5", className),
        children=[
            span(label, id=f"{calendar}-label", className="text-sm font-medium text-zinc-800") if label else None,
            button(
                id=f"{calendar}-trigger",
                type="button",
                aria_haspopup="dialog",
                aria_expanded="true" if open else "false",
                aria_labelledby=f"{calendar}-label {calendar}-trigger" if label else None,
                on_click=lambda: (
                    set_month(start[:8] + "01"),
                    set_focused(start),
                    set_open(not open),
                    focus(f"{calendar}-{start}"),
                ),
                className="flex h-10 w-64 items-center gap-2.5 rounded-lg bg-white px-3 text-left text-sm "
                "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-zinc-950/12 ring-inset transition "
                "hover:ring-zinc-950/20 forced-colors:border " + ACCENT_RING,
                children=[
                    span(className="text-zinc-400", children=[Icon("calendar", size="sm")]),
                    span(_calendar_short(value) if value else placeholder, className="text-zinc-950" if value else "text-zinc-500"),
                ],
            )
            if popover
            else None,
            div(on_click=lambda: set_open(False), className="fixed inset-0 z-40") if popover and open else None,
            div(
                role="dialog" if popover else "group",
                aria_label=f"Choose {label.lower() if label else 'a date'}",
                className="flex w-fit flex-col gap-3 rounded-2xl p-3 forced-colors:border "
                + (
                    "absolute top-full left-0 z-50 mt-2 bg-white/95 ring-1 ring-zinc-950/[0.08] backdrop-blur-xl "
                    "shadow-[0_2px_6px_rgb(24_24_27/0.05),0_16px_40px_-12px_rgb(24_24_27/0.25)] transition "
                    "duration-200 ease-[cubic-bezier(.34,1.56,.64,1)] starting:-translate-y-1 starting:scale-95 "
                    "starting:opacity-0 origin-top-left motion-reduce:transition-none"
                    if popover
                    else SURFACE
                ),
                children=[
                    div(
                        className="flex items-center justify-between gap-2 px-1",
                        children=[
                            button(
                                type="button",
                                aria_label="Previous month",
                                on_click=lambda: set_month(_calendar_move_months(month, -1)),
                                className="grid size-8 place-items-center rounded-lg text-zinc-500 transition "
                                "hover:bg-zinc-950/5 hover:text-zinc-900 " + ACCENT_RING,
                                children=[Icon("chevron-left", size="sm")],
                            ),
                            span(
                                _calendar_title(month),
                                id=f"{calendar}-title",
                                aria_live="polite",
                                className="text-sm font-semibold text-zinc-950",
                            ),
                            button(
                                type="button",
                                aria_label="Next month",
                                on_click=lambda: set_month(_calendar_move_months(month, 1)),
                                className="grid size-8 place-items-center rounded-lg text-zinc-500 transition "
                                "hover:bg-zinc-950/5 hover:text-zinc-900 " + ACCENT_RING,
                                children=[Icon("chevron-right", size="sm")],
                            ),
                        ],
                    ),
                    div(
                        role="grid",
                        aria_labelledby=f"{calendar}-title",
                        className="flex flex-col gap-1",
                        children=[
                            div(
                                role="row",
                                className="grid grid-cols-7",
                                children=[
                                    div(
                                        role="columnheader",
                                        aria_label=name,
                                        className="grid h-8 place-items-center text-[11px] font-medium text-zinc-500",
                                        children=[span(name[:2])],
                                    )
                                    for name in names
                                ],
                            ),
                            [
                                div(
                                    role="row",
                                    className="grid grid-cols-7 gap-y-1",
                                    children=[
                                        div(
                                            key=day,
                                            id=f"{calendar}-{day}",
                                            role="gridcell",
                                            tabindex="0" if day == reach else "-1",
                                            aria_label=_calendar_long(day),
                                            aria_selected="true" if day == value else "false",
                                            aria_current="date" if day == today else None,
                                            aria_disabled="true" if (min and day < min) or (max and day > max) else None,
                                            on_click=lambda: (
                                                set_focused(day),
                                                on_change(day),
                                                set_open(False),
                                                focus(f"{calendar}-trigger" if popover else f"{calendar}-{day}"),
                                            )
                                            if not ((min and day < min) or (max and day > max))
                                            else None,
                                            on_keydown=lambda key: (
                                                set_focused(_calendar_target(day, key, monday_first)),
                                                set_month(_calendar_target(day, key, monday_first)[:8] + "01"),
                                                focus(f"{calendar}-{_calendar_target(day, key, monday_first)}"),
                                            )
                                            if _calendar_target(day, key, monday_first)
                                            else set_armed(True)
                                            if key == "Enter" or key == " "
                                            else (set_open(False), focus(f"{calendar}-trigger"))
                                            if key == "Escape" and popover
                                            else None,
                                            on_keyup=lambda key: (
                                                set_armed(False),
                                                set_focused(day),
                                                on_change(day),
                                                set_open(False),
                                                focus(f"{calendar}-trigger" if popover else f"{calendar}-{day}"),
                                            )
                                            if (key == "Enter" or key == " ")
                                            and armed
                                            and not ((min and day < min) or (max and day > max))
                                            else None,
                                            className="relative grid size-9 place-items-center rounded-lg max-[22rem]:size-8 text-sm tabular-nums "
                                            "transition duration-100 select-none motion-reduce:transition-none "
                                            + ACCENT_RING
                                            + (
                                                " cursor-not-allowed text-zinc-300 line-through"
                                                if (min and day < min) or (max and day > max)
                                                else " cursor-pointer bg-accent bg-linear-to-b from-white/15 to-transparent "
                                                "font-semibold text-accent-contrast shadow-sm shadow-accent/30 "
                                                "forced-colors:forced-color-adjust-none forced-colors:bg-[color:CanvasText] "
                                                "forced-colors:text-[color:Canvas]"
                                                if day == value
                                                else " cursor-pointer hover:bg-zinc-950/5 "
                                                + ("text-zinc-950" if day[:7] == month[:7] else "text-zinc-500")
                                                + (" font-semibold" if day == today else "")
                                            ),
                                            children=[
                                                span(str(int(day[8:])), aria_hidden="true"),
                                                span(
                                                    aria_hidden="true",
                                                    className="absolute bottom-1 size-1 rounded-full "
                                                    + ("bg-accent-contrast" if day == value else "bg-accent"),
                                                )
                                                if day == today
                                                else None,
                                            ],
                                        )
                                        for day in days[row * 7 : row * 7 + 7]
                                    ],
                                )
                                for row in range(6)
                            ],
                        ],
                    ),
                ],
            )
            if open or not popover
            else None,
        ],
    )


@component
def Drawer(
    title: str,
    on_close: Callable[[], None],
    *content,
    children=None,
    description: str = "",
    side: str = "right",
    size: str = "md",
    variant: str = "attached",
    className: str = "",
):
    """A panel that slides in from the edge of the screen, over the page:
    settings, a form, details of something picked, a share sheet. Show it
    conditionally, and hide it in `on_close`, which runs on its close
    button, on Escape and on a click outside it::

        Drawer("Edit profile", lambda: set_editing(False), TextField(...), DrawerFooter(...)) if editing else None

    As with `Dialog`, the content goes after `on_close`, by position, or as
    `children=` with `on_close=`.

    `side` is "right", "left" or "bottom" (a sheet, with a handle on top).
    `size` ("sm", "md" or "lg") sets the width of a side panel, or of a
    floating sheet. `variant` is "attached" (flush with the edge) or
    "floating" (held off the edges, with round corners).

    End the content with a `DrawerFooter` for its actions: it stays at the
    bottom while the rest scrolls.

    Like `Dialog`, it keeps focus inside while open, the page behind can't
    be clicked or tabbed to, and focus goes back where it was on close.
    Screen readers read the title and the description when it opens."""
    panel = unique_id("drawer")
    floating = variant == "floating"
    return dialog(
        modal=True,
        aria_labelledby=f"{panel}-title",
        aria_describedby=f"{panel}-description" if description else None,
        on_close=on_close,
        className="fixed inset-0 m-0 h-dvh max-h-none w-full max-w-none overflow-hidden bg-transparent p-0 "
        "backdrop:bg-transparent",
        children=[
            div(
                on_click=on_close,
                className="fixed inset-0 bg-zinc-950/40 backdrop-blur-[2px] transition-opacity duration-300 "
                "starting:opacity-0 motion-reduce:transition-none",
            ),
            div(
                tabindex="-1",
                autofocus=True,
                className=merge_classes(
                    "fixed flex flex-col overflow-hidden bg-white focus:outline-none transition-transform duration-500 "
                    "ease-[cubic-bezier(.32,.72,0,1)] motion-reduce:transition-none forced-colors:border "
                    + (_FLOATING[side] if floating else _PANEL[side])
                    + " "
                    + _SLIDE_FROM[side]
                    + " "
                    + ("" if side == "bottom" and not floating else _WIDTH[size])
                    + (
                        " ring-1 ring-zinc-950/10 shadow-[0_24px_64px_-16px_rgb(24_24_27/0.45)]"
                        if floating
                        else " border-zinc-950/10 shadow-[0_0_64px_-16px_rgb(24_24_27/0.4)]"
                    ),
                    className,
                ),
                children=[
                    span(
                        aria_hidden="true",
                        className="mx-auto mt-3 h-1.5 w-12 shrink-0 rounded-full bg-zinc-950/10",
                    )
                    if side == "bottom"
                    else None,
                    div(
                        className="flex shrink-0 items-start justify-between gap-4 px-6 "
                        + ("pt-4 pb-2" if side == "bottom" else "pt-6 pb-4"),
                        children=[
                            div(
                                className="flex flex-col gap-1",
                                children=[
                                    h2(title, id=f"{panel}-title", className="text-lg font-semibold tracking-tight text-zinc-950"),
                                    p(description, id=f"{panel}-description", className="text-sm/6 text-zinc-500")
                                    if description
                                    else None,
                                ],
                            ),
                            button(
                                type="button",
                                aria_label="Close",
                                on_click=on_close,
                                className="-mt-1 -mr-2 shrink-0 cursor-pointer rounded-lg p-1.5 text-zinc-500 transition "
                                "hover:rotate-90 hover:bg-zinc-950/5 hover:text-zinc-700 motion-reduce:hover:rotate-0 "
                                + ACCENT_RING,
                                children=[Icon("x")],
                            ),
                        ],
                    ),
                    # The footer, if any, ends the scrolling part: no padding under it.
                    div(
                        content,
                        children,
                        className="flex min-h-0 flex-1 flex-col overflow-y-auto px-6 pb-6 text-sm text-zinc-700 "
                        "has-[>[data-drawer-footer]]:pb-0",
                    ),
                ],
            ),
        ],
    )


@component
def DrawerFooter(*content, children=None, className: str = ""):
    """A `Drawer`'s actions, such as Cancel and Save, by position:
    `DrawerFooter(Button("Cancel", ...), Button("Save", ...))`. Put it last in
    the drawer's content: it sits at the bottom, and stays there while the
    rest scrolls."""
    return div(
        content,
        children,
        data_drawer_footer="",
        className=merge_classes(
            "sticky bottom-0 -mx-6 mt-auto flex items-center justify-end gap-2 border-t border-zinc-950/[0.06] "
            "bg-white/90 px-6 py-4 backdrop-blur-md",
            className,
        ),
    )


@component
def Accordion(
    items: list,
    multiple: bool = False,
    default_open: list = [],
    level: int = 3,
    variant: str = "lines",
    className: str = "",
):
    """Questions and answers, or any sections, each opened by its title.
    `items` is a list of dicts with a `title` and `content` (text; a blank
    line starts a new paragraph). One opens at a time, closing the last,
    unless `multiple=True`. `default_open` lists the titles open at first.

    `variant` is "lines" (titles between thin rules) or "cards" (each
    section its own card).

    Each title is a button inside a heading (`level` 3 unless set), so
    screen readers list the titles among the page's headings, and say
    whether each section is expanded or collapsed. A closed section's
    content is out of reach of Tab."""
    accordion = unique_id("accordion")
    opened, set_opened = state(default_open)
    cards = variant == "cards"
    return div(
        className=merge_classes("flex w-full flex-col " + ("gap-3" if cards else ""), className),
        children=[
            div(
                className=(
                    "rounded-2xl " + SURFACE
                    if cards
                    else "border-b border-zinc-950/[0.08] last:border-b-0"
                ),
                children=[
                    div(
                        role="heading",
                        aria_level=str(level),
                        children=[
                            button(
                                id=f"{accordion}-{i}",
                                aria_expanded="true" if item["title"] in opened else "false",
                                aria_controls=f"{accordion}-{i}-panel",
                                on_click=lambda: set_opened(
                                    [title for title in opened if title != item["title"]]
                                    if item["title"] in opened
                                    else opened + [item["title"]]
                                    if multiple
                                    else [item["title"]]
                                ),
                                className="group flex w-full items-center justify-between gap-4 text-left text-sm "
                                "font-medium text-zinc-900 transition-colors " + ACCENT_RING
                                + (" rounded-2xl px-5 py-4 hover:bg-zinc-950/[0.02]" if cards else " rounded-md py-4 hover:text-zinc-600"),
                                children=[
                                    span(item["title"]),
                                    span(
                                        className="grid size-6 shrink-0 place-items-center rounded-full text-zinc-500 "
                                        "transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] "
                                        "motion-reduce:transition-none "
                                        + (
                                            "bg-zinc-950/[0.04] group-hover:bg-zinc-950/[0.07] "
                                            + ("rotate-45 bg-accent-soft text-accent-ink" if item["title"] in opened else "")
                                            if cards
                                            else ("rotate-180" if item["title"] in opened else "")
                                        ),
                                        children=[Icon("plus" if cards else "chevron-down", size="sm")],
                                    ),
                                ],
                            )
                        ],
                    ),
                    div(
                        id=f"{accordion}-{i}-panel",
                        role="region",
                        aria_labelledby=f"{accordion}-{i}",
                        className="grid transition-[grid-template-rows,visibility] duration-300 ease-out "
                        "motion-reduce:transition-none "
                        + ("grid-rows-[1fr]" if item["title"] in opened else "invisible grid-rows-[0fr]"),
                        children=[
                            div(
                                className="overflow-hidden",
                                children=[
                                    p(
                                        item["content"],
                                        className="pb-4 text-sm/6 whitespace-pre-line text-zinc-600 "
                                        + ("px-5 pb-5" if cards else "pr-10"),
                                    )
                                ],
                            )
                        ],
                    ),
                ],
            )
            for i, item in enumerate(items)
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
    right edge. Focus stays on the menu while the arrow keys move, and a
    screen reader is told which item they reached."""
    menu = unique_id("menu")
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
                expanded=open,
                popup="menu",
            ),
            div(on_click=lambda: set_open(False), className="fixed inset-0 z-40") if open else None,
            div(
                role="menu",
                tabindex="-1",
                autofocus=True,
                aria_label=label,
                aria_activedescendant=f"{menu}-{active}",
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
                "ring-1 ring-zinc-950/[0.08] backdrop-blur-xl forced-colors:border "
                "shadow-[0_2px_6px_rgb(24_24_27/0.05),0_16px_40px_-12px_rgb(24_24_27/0.25)] transition duration-200 "
                "ease-[cubic-bezier(.34,1.56,.64,1)] focus:outline-none starting:-translate-y-1 starting:scale-95 "
                "starting:opacity-0 motion-reduce:transition-none "
                + ("right-0 origin-top-right" if align == "end" else "left-0 origin-top-left"),
                children=[
                    button(
                        key=item["label"],
                        id=f"{menu}-{i}",
                        type="button",
                        role="menuitem",
                        aria_keyshortcuts=item.get("shortcut", "") if item.get("shortcut", "") else None,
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
                                aria_hidden="true",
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
def Pagination(
    page: int,
    pages: int,
    on_change: Callable[[int], None],
    variant: str = "numbers",
    siblings: int = 1,
    label: str = "Pages",
    className: str = "",
):
    """Move between the pages of a long list. `page` is the one showing,
    counting from 1, of `pages`; `on_change` receives the page picked.

    `variant` is "numbers" (the first and last pages, the pages either side
    of this one, `siblings` to a side, and … for the rest) or "simple"
    (Previous and Next either side of "Page 3 of 10"). On a phone, the
    numbers give way to "Page 3 of 10" too, so the row fits.

    Screen readers hear it as a navigation region named `label`, with the
    page showing marked as the current one. Previous and Next stay in reach
    of Tab at the ends, saying they are unavailable, so the keyboard focus
    is never lost."""
    # A gap of a single page shows that page: "1 2 3 4" reads better than "1 … 3 4".
    shown = [
        n
        for n in range(1, pages + 1)
        if n == 1
        or n == pages
        or abs(n - page) <= siblings
        or (n == 2 and page - siblings == 3)
        or (n == pages - 1 and page + siblings == pages - 2)
    ]
    first = page <= 1
    last = page >= pages
    return nav(
        aria_label=label,
        className=merge_classes("flex", className),
        children=[
            ul(
                className="flex items-center gap-1",
                children=[
                    li(
                        children=[
                            button(
                                type="button",
                                aria_label="Previous page",
                                aria_disabled="true" if first else None,
                                on_click=lambda: on_change(page - 1) if not first else None,
                                className=_STEP
                                + ACCENT_RING
                                + (
                                    " cursor-not-allowed text-zinc-400"
                                    if first
                                    else " text-zinc-700 hover:bg-zinc-950/[0.04] hover:text-zinc-950"
                                )
                                + (" pr-3 ring-1 ring-zinc-950/10 shadow-xs" if variant == "simple" else ""),
                                children=[Icon("chevron-left", size="sm"), span("Previous", className="max-sm:sr-only")],
                            )
                        ]
                    ),
                    # "Page 3 of 10": the simple look, and the numbers' stand-in on phones,
                    # where a row of them would not fit.
                    li(
                        className="px-3 text-sm whitespace-nowrap text-zinc-500 tabular-nums "
                        + ("" if variant == "simple" else "sm:hidden"),
                        children=[
                            span("Page "),
                            span(str(page), className="font-medium text-zinc-900"),
                            span(f" of {pages}"),
                        ],
                    ),
                    [
                        li(
                            key=str(n),
                            className="flex items-center gap-1 max-sm:hidden",
                            children=[
                                span("…", aria_hidden="true", className="grid w-6 place-items-center text-zinc-400")
                                if i > 0 and n - shown[i - 1] > 1
                                else None,
                                button(
                                    str(n),
                                    type="button",
                                    aria_label=f"Page {n}",
                                    aria_current="page" if n == page else None,
                                    on_click=lambda: on_change(n),
                                    className="grid h-9 min-w-9 place-items-center rounded-lg px-2 text-sm "
                                    "tabular-nums transition duration-150 motion-reduce:transition-none "
                                    + ACCENT_RING
                                    + (
                                        " bg-accent bg-linear-to-b from-white/15 to-transparent font-semibold "
                                        "text-accent-contrast shadow-sm shadow-accent/25 ring-1 ring-accent-strong "
                                        "forced-colors:forced-color-adjust-none forced-colors:bg-[color:CanvasText] "
                                        "forced-colors:text-[color:Canvas]"
                                        if n == page
                                        else " font-medium text-zinc-600 hover:bg-zinc-950/[0.04] hover:text-zinc-950"
                                    ),
                                ),
                            ],
                        )
                        for i, n in enumerate(shown)
                    ]
                    if variant != "simple"
                    else None,
                    li(
                        children=[
                            button(
                                type="button",
                                aria_label="Next page",
                                aria_disabled="true" if last else None,
                                on_click=lambda: on_change(page + 1) if not last else None,
                                className=_STEP
                                + ACCENT_RING
                                + (
                                    " cursor-not-allowed text-zinc-400"
                                    if last
                                    else " text-zinc-700 hover:bg-zinc-950/[0.04] hover:text-zinc-950"
                                )
                                + (" pl-3 ring-1 ring-zinc-950/10 shadow-xs" if variant == "simple" else ""),
                                children=[span("Next", className="max-sm:sr-only"), Icon("chevron-right", size="sm")],
                            )
                        ]
                    ),
                ],
            )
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
    label: str = "",
    page_size: int = 0,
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
    `{"key": "actions", "label": "", "sortable": False}`. A header with no
    label is still named, for screen readers, by its key.

    `label` names the table for screen readers, e.g. `label="Team"`.

    `page_size` shows that many rows at a time, with a `Pagination` under
    them to move between pages. Sorting goes back to the first page."""
    sort_by, set_sort_by = state("")
    descending, set_descending = state(False)
    page, set_page = state(1)
    pages = max(1, (len(rows) + page_size - 1) // page_size) if page_size else 1
    # Removing rows can leave fewer pages than the one showing.
    current = min(page, pages)
    start = (current - 1) * page_size
    end = min(start + page_size, len(rows))
    shown = sorted(rows, key=lambda row: row[sort_by], reverse=descending) if sort_by else rows
    # relative: the scroll box holds the hidden header text of a column
    # without a label too, which is absolutely positioned; without it, that
    # text sits outside the box and makes a narrow page scroll sideways.
    return div(
        className=merge_classes(
            "relative overflow-x-auto rounded-2xl " + SURFACE, className
        ),
        children=[
            table(
                aria_label=label if label else None,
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
                                                on_click=lambda: (set_sort_by(column["key"]), set_descending(False), set_page(1))
                                                if sort_by != column["key"]
                                                else (set_descending(True), set_page(1))
                                                if not descending
                                                else (set_sort_by(""), set_descending(False), set_page(1)),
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
                                            else span(column["label"])
                                            if column["label"]
                                            else span(column["key"], className="sr-only"),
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
                            for row in (shown[start:end] if page_size else shown)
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
            div(
                className="flex flex-wrap items-center justify-between gap-3 border-t border-zinc-950/[0.06] px-5 py-3",
                children=[
                    span(
                        f"{start + 1}–{end} of {len(rows)}" if end > start + 1 else f"{end} of {len(rows)}",
                        className="text-sm text-zinc-500 tabular-nums",
                    ),
                    # The margin is on a wrapper: a className on Pagination would
                    # ship class merging to every app with a Table.
                    div(
                        className="-my-1",
                        children=[
                            Pagination(
                                current,
                                pages,
                                on_change=set_page,
                                label=f"{label} pages" if label else "Table pages",
                            ),
                        ],
                    ),
                ],
            )
            if pages > 1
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


@component
def VirtualList(
    items: list,
    row: Callable[[dict], Element] = None,
    row_height: int = 44,
    height: int = 400,
    id_field: str = "",
    label: str = "",
    empty: str = "Nothing here yet",
    overscan: int = 4,
    className: str = "",
):
    """A long list that builds only the rows in view, so 5,000 rows cost what
    a screenful does. `items` is the list; `row` is a lambda that gives the
    elements for one item, or `None` to show the item as text::

        VirtualList(people, row=lambda person: div(
            span(person["name"], className="font-medium"),
            span(person["role"], className="text-zinc-500"),
        ), id_field="id", label="Team")

    The list is a box `height` pixels tall that scrolls, and every row is
    `row_height` pixels tall: that is how it knows where each row is without
    building it, so a row's elements must fit in that height. `overscan`
    rows are built above and below the ones in view, so a quick scroll shows
    no gap.

    `id_field` names the field that tells items apart (`"id"`), so a row
    keeps its elements, and what someone typed in them, when the list
    changes around it. Without it, rows are told apart by their place.

    `label` names the list for screen readers, e.g. `label="Team"`, and
    each row says where it is: "37 of 5,000". The list takes the focus, so
    the arrow keys, Page Up and Page Down, Home and End scroll it.

    What a browser can't see in a row that isn't built: find in page (Ctrl+F)
    finds only the rows built, and a page made at build time holds the first
    screenful. With no items it shows `empty`."""
    top, set_top = state(0.0)
    count = len(items)
    # The rows in view, and `overscan` more on each side.
    fit = (height + row_height - 1) // row_height + 1
    first = min(max(0, int(top // row_height) - overscan), max(0, count - fit - overscan))
    # Each built row's item, where it is in the list, and what tells it apart:
    # a key worked out from the row alone stays put while the list scrolls.
    built = [
        {"item": item, "at": first + place, "id": item[id_field] if id_field else first + place}
        for place, item in enumerate(items[first : first + fit + 2 * overscan])
    ]
    return (
        div(
            role="list",
            aria_label=label if label else None,
            tabindex="0",
            on_scroll=set_top,
            # What makes it scroll and places its rows is in its style, as its
            # height is, not in classes: so it scrolls the same without
            # Tailwind, in a `spidder test` page or an app built --no-css.
            style=f"height: {height}px; overflow-y: auto; position: relative",
            className=merge_classes("overscroll-contain rounded-2xl " + SURFACE + " " + ACCENT_RING, className),
            children=[
                # As tall as every row together, so the scroll bar is the whole list's.
                div(
                    role="presentation",
                    style=f"height: {count * row_height}px; position: relative",
                    children=[
                        div(
                            role="listitem",
                            aria_setsize=count,
                            aria_posinset=entry["at"] + 1,
                            key=entry["id"],
                            style=f"position: absolute; left: 0; right: 0; top: {entry['at'] * row_height}px; height: {row_height}px",
                            className="flex items-center overflow-hidden border-b border-zinc-950/[0.06] px-4 text-sm text-zinc-700",
                            children=[row(entry["item"]) or span(str(entry["item"])) if row else span(str(entry["item"]))],
                        )
                        for entry in built
                    ],
                )
            ],
        )
        if count
        else div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 " + SURFACE, className),
            children=[span(empty)],
        )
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
            else _FileIcon("file", "size-7 stroke-[1.5]" if size == "fill" else "size-5 stroke-[1.5]"),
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
def _FileIcon(name: str, classes: str):
    """An `Icon` drawn with classes of the pickers' own, which replace its
    size. Given as plain classes, not a className, so an app with a picker
    doesn't ship class merging for them."""
    return svg(
        view_box="0 0 24 24",
        fill="none",
        stroke="currentColor",
        stroke_width="2",
        stroke_linecap="round",
        stroke_linejoin="round",
        aria_hidden="true",
        className="shrink-0 " + classes,
        children=[path(d=ICONS.get(name, ""))],
    )


@component
def _FileMessage(text: str, className: str = ""):
    """The line under a picker that says what went wrong."""
    return span(
        role="alert",
        className=merge_classes("flex items-start gap-1.5 text-xs font-medium text-red-600", className),
        children=[_FileIcon("error", "size-3.5 mt-px"), span(text)],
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
                                    # The thin bar is set from a wrapper: a className on Progress
                                    # would ship class merging to every app with a picker.
                                    span(className="block [&_[role=progressbar]]:h-1", children=[Progress(progress)]),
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
                        className="flex size-8 shrink-0 items-center justify-center rounded-lg text-zinc-500 transition "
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
                                    else "flex size-8 shrink-0 items-center justify-center rounded-lg text-zinc-500 "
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


def _media_clock(seconds: float) -> str:
    """0:07, 1:05: minutes and seconds, as players show a time."""
    whole = int(seconds)
    return f"{whole // 60}:{whole % 60:02d}"


@component
def AudioPlayer(
    src: str,
    title: str = "",
    subtitle: str = "",
    autoplay: bool = False,
    on_ended: Optional[Callable[[], None]] = None,
    className: str = "",
):
    """A compact player for one sound: a play button in the accent, the
    title and subtitle, a seek bar with the time, and mute.

    `autoplay` starts it as soon as it appears. Browsers usually allow that
    only once the person has clicked, tapped or pressed a key on the page,
    as for the next track of a playlist; otherwise it waits for Play.
    `on_ended` runs when it reaches the end.

    The player keeps its place when `src` changes. To start a new track
    fresh, give it a `key`, as a playlist does::

        AudioPlayer(track["src"], title=track["title"], key=track["id"], autoplay=True, on_ended=next_track)

    The seek bar is a range input, named by the title, so the arrow keys
    move through the sound and screen readers hear "0:12 of 1:05"."""
    playing, set_playing = state(autoplay)
    at, set_at = state(0.0)
    length, set_length = state(0.0)
    muted, set_muted = state(False)
    problem, set_problem = state("")

    def failed(why: str):
        # A start the browser refused before anyone clicked isn't a fault of the file: the player just waits
        # for Play.
        set_problem("" if why.startswith("The browser wouldn't start") else why)

    part = min(at / length, 1.0) * 100 if length > 0 else 0
    return div(
        className=merge_classes(SURFACE + " flex w-full max-w-md items-center gap-4 rounded-2xl p-4", className),
        children=[
            # Never seen: the controls beside it drive it.
            audio(
                src=src,
                preload="metadata",
                paused=not playing,
                current_time=at,
                muted=muted,
                on_play=lambda: set_playing(True),
                on_pause=lambda: set_playing(False),
                on_timeupdate=set_at,
                on_loadedmetadata=lambda seconds: set_length(seconds or 0.0),
                # At the end a browser also pauses it, which on_pause hears.
                on_ended=on_ended,
                on_error=failed,
            ),
            button(
                Icon("pause" if playing else "play", size="lg", className="fill-current"),
                type="button",
                aria_label=("Pause " if playing else "Play ") + (title if title else "audio"),
                on_click=lambda: set_playing(not playing),
                className="grid size-11 shrink-0 cursor-pointer place-items-center rounded-full bg-accent text-accent-contrast "
                "shadow-md shadow-accent/25 transition hover:brightness-110 active:scale-95 motion-reduce:transition-none "
                + ACCENT_RING,
            ),
            div(
                className="flex min-w-0 flex-1 flex-col gap-1.5",
                children=[
                    div(
                        className="flex min-w-0 items-baseline gap-2",
                        children=[
                            span(title, className="truncate text-sm font-medium text-zinc-900") if title else None,
                            span(subtitle, className="truncate text-xs text-zinc-500") if subtitle else None,
                        ],
                    )
                    if title or subtitle
                    else None,
                    div(
                        className="relative flex h-[18px] items-center",
                        children=[
                            div(
                                className="absolute inset-x-0 h-1.5 overflow-hidden rounded-full bg-zinc-950/[0.08] "
                                "forced-colors:border forced-colors:border-[color:CanvasText]",
                                children=[
                                    div(
                                        style=f"width: calc({part}% + {9 - part * 18 / 100}px)",
                                        className="h-full rounded-full bg-accent forced-colors:forced-color-adjust-none "
                                        "forced-colors:bg-[color:CanvasText]",
                                    )
                                ],
                            ),
                            input(
                                type="range",
                                min=0,
                                max=length,
                                step=0.1,
                                value=at,
                                disabled=length <= 0,
                                aria_label=title if title else "Position",
                                aria_valuetext=f"{_media_clock(at)} of {_media_clock(length)}",
                                on_input=lambda moved: set_at(float(moved)),
                                className="relative m-0 h-[18px] w-full cursor-pointer appearance-none bg-transparent "
                                "focus:outline-none disabled:cursor-default "
                                "[&::-webkit-slider-runnable-track]:h-full [&::-moz-range-track]:h-full "
                                "[&::-moz-range-track]:bg-transparent "
                                + _THUMB
                                # _THUMB ends with a space; this one starts with one too, so the compiler can see
                                # that no class name is split at the joint.
                                + " [&::-webkit-slider-thumb]:size-[14px] [&::-moz-range-thumb]:size-[14px] "
                                "[&::-moz-range-thumb]:border-0 "
                                "[&::-webkit-slider-thumb]:shadow-[0_0_0_1px_rgb(24_24_27/0.12),0_1px_3px_rgb(24_24_27/0.2)] "
                                "[&::-moz-range-thumb]:shadow-[0_0_0_1px_rgb(24_24_27/0.12),0_1px_3px_rgb(24_24_27/0.2)] "
                                "hover:[&::-webkit-slider-thumb]:scale-110 hover:[&::-moz-range-thumb]:scale-110",
                            ),
                        ],
                    ),
                    div(
                        aria_hidden="true",
                        className="flex justify-between font-mono text-[11px] tabular-nums text-zinc-500",
                        children=[span(_media_clock(at)), span(_media_clock(length) if length > 0 else "–:––")],
                    ),
                    p(problem, role="alert", className="text-xs text-red-700") if problem else None,
                ],
            ),
            button(
                Icon("volume-off" if muted else "volume"),
                type="button",
                aria_label="Mute",
                aria_pressed="true" if muted else "false",
                on_click=lambda: set_muted(not muted),
                className="grid size-9 shrink-0 cursor-pointer place-items-center rounded-full text-zinc-500 transition "
                "hover:bg-zinc-950/[0.05] hover:text-zinc-900 " + ACCENT_RING,
            ),
        ],
    )


def _video_clock(seconds: float) -> str:
    """0:07, 1:05, 1:02:03: a time as players show it."""
    whole = int(seconds)
    hours = whole // 3600
    if hours > 0:
        return f"{hours}:{whole % 3600 // 60:02d}:{whole % 60:02d}"
    return f"{whole // 60}:{whole % 60:02d}"


def _chapter_at(marks: list, seconds: float) -> int:
    """The chapter `seconds` is in: the last one that has started."""
    current = 0
    for index, mark in enumerate(marks):
        if seconds >= mark["start"]:
            current = index
    return current


def _chapter_end(marks: list, index: int, length: float) -> float:
    """Where a chapter ends: where the next starts, or, for the last, the end of the video."""
    if index + 1 < len(marks):
        return marks[index + 1]["start"]
    return max(length, marks[index]["start"] + 1)


def _chapter_played(marks: list, index: int, at: float, length: float) -> float:
    """How much of a chapter has played, from 0 to 100."""
    start = marks[index]["start"]
    share = (at - start) / (_chapter_end(marks, index, length) - start)
    return min(max(share, 0.0), 1.0) * 100


@component
def _VideoGlyph(d: str, solid: bool = True, size: str = "size-5"):
    return svg(
        path(d=d, fill="currentColor")
        if solid
        else path(d=d, fill="none", stroke="currentColor", stroke_width="2", stroke_linecap="round", stroke_linejoin="round"),
        view_box="0 0 24 24",
        className="shrink-0 " + size,
        aria_hidden="true",
    )


@component
def VideoPlayer(
    src: str,
    poster: str = "",
    title: str = "",
    captions: str = "",
    captions_label: str = "English",
    captions_lang: str = "en",
    chapters: list = [],
    on_ended: Optional[Callable[[], None]] = None,
    className: str = "",
):
    """A video with controls of its own, laid over the picture as modern
    players lay them: play and pause, back and forward 10 seconds, mute and
    volume, the time, and speed. They fade while it plays, and come back
    when the pointer or the keyboard is on the player.

    `poster` is shown before it plays. `title` names the video for screen
    readers. `captions` is a WebVTT file, shown from the start and named
    `captions_label` in `captions_lang`.

    `chapters` is a list of `{"start": seconds, "title": "..."}`, in order,
    the first starting at 0. With them, the seek bar is split into one
    segment per chapter, the chapter playing is named beside the time, and
    a Chapters button opens a list over the video that jumps to one; Escape
    closes it. `on_ended` runs when the video reaches the end.

    With the video focused, Space or K plays and pauses, the arrow keys skip
    10 seconds and M mutes. The controls are white, as players' are, since
    the video under them is usually dark."""
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    volume, set_volume = state(1.0)
    muted, set_muted = state(False)
    speed, set_speed = state("1")
    length, set_length = state(0.0)
    problem, set_problem = state("")
    listing, set_listing = state(False)

    ids = unique_id("video")
    # Without chapters, the whole video is one segment.
    marks = chapters if chapters else [{"start": 0.0, "title": ""}]
    now = _chapter_at(marks, at)
    name = title if title else "Video"

    def go_to(seconds: float):
        # Stay between the start and the end.
        set_at(min(max(0.0, seconds), length))

    def key(pressed: str):
        if pressed == " " or pressed == "k":
            set_playing(not playing)
        elif pressed == "ArrowLeft":
            go_to(at - _VIDEO_SKIP)
        elif pressed == "ArrowRight":
            go_to(at + _VIDEO_SKIP)
        elif pressed == "m":
            set_muted(not muted)

    def loudness(level: float):
        # Moving the volume unmutes, as players do.
        set_volume(level / 100)
        set_muted(False)

    def play_chapter(index: int):
        set_at(marks[index]["start"])
        set_playing(True)
        set_listing(False)

    def close_list():
        set_listing(False)
        focus(f"{ids}-chapters")

    def clicked():
        # A click on the video closes the chapters list if it is open; otherwise it plays or pauses.
        if listing:
            set_listing(False)
        else:
            set_playing(not playing)

    def failed(why: str):
        # A start the browser refused before anyone clicked isn't a fault of the file.
        set_problem("" if why.startswith("The browser wouldn't start") else why)

    # The controls size themselves by the player's width, not the screen's: a small player has smaller buttons,
    # and the skip buttons and speed give way first.
    button_look = (
        "size-8 shrink-0 cursor-pointer place-items-center rounded-full text-white/90 transition "
        "hover:bg-white/15 hover:text-white focus-visible:outline-2 focus-visible:outline-white @md:size-9"
    )
    control = "grid " + button_look
    skip = "hidden @xs:grid " + button_look
    return section(
        aria_label=name,
        # Escape closes the chapters list from anywhere in the player, the Chapters button included.
        on_keydown=lambda pressed: close_list() if pressed == "Escape" and listing else None,
        className=merge_classes(
            "@container group/player relative w-full overflow-hidden rounded-2xl bg-black text-white shadow-xl ring-1 ring-zinc-950/10 "
            "forced-colors:border",
            className,
        ),
        children=[
            video(
                source(src=src),
                track(kind="captions", src=captions, srclang=captions_lang, label=captions_label, default=True)
                if captions
                else None,
                poster=poster if poster else None,
                crossorigin="anonymous" if captions else None,
                preload="metadata",
                playsinline=True,
                tabindex=0,
                aria_label=f"{name}. Space plays and pauses, the arrow keys skip 10 seconds, M mutes.",
                paused=not playing,
                current_time=at,
                volume=volume,
                muted=muted,
                playback_rate=float(speed),
                on_play=lambda: set_playing(True),
                on_pause=lambda: set_playing(False),
                on_timeupdate=set_at,
                on_loadedmetadata=lambda seconds: set_length(seconds or 0.0),
                on_ended=on_ended,
                on_error=failed,
                on_click=clicked,
                on_keydown=key,
                # Captions sit above the controls, in the browsers that let a page move them (not Firefox).
                className="block aspect-video w-full cursor-pointer focus-visible:outline-2 focus-visible:-outline-offset-2 "
                "focus-visible:outline-white [&::-webkit-media-text-track-container]:[transform:translateY(-4rem)] "
                "@md:[&::-webkit-media-text-track-container]:[transform:translateY(-4.5rem)]",
            ),
            # A big play sign while paused. A click on it reaches the video below. On a small player it centres in the
            # space above the controls, so it never covers them.
            div(
                aria_hidden="true",
                className="pointer-events-none absolute inset-x-0 top-0 bottom-14 grid place-items-center @md:bottom-0",
                children=[
                    span(
                        _VideoGlyph(_VIDEO_PLAY, size="size-5 translate-x-0.5 @3xs:size-6 @md:size-8"),
                        className="grid size-12 place-items-center rounded-full bg-white/15 shadow-xl ring-1 ring-white/30 "
                        "backdrop-blur-md transition group-hover/player:scale-105 group-hover/player:bg-white/25 "
                        "motion-reduce:transition-none @3xs:size-14 @md:size-18",
                    )
                ],
            )
            if not playing and not problem and not listing
            else None,
            p(
                problem,
                role="alert",
                className="absolute inset-x-6 top-1/2 -translate-y-1/2 rounded-xl bg-black/75 px-4 py-3 text-center text-sm "
                "backdrop-blur",
            )
            if problem
            else None,
            # The chapters, while Chapters is open: over the whole video on a small player, above the controls on a
            # wider one.
            div(
                id=f"{ids}-list",
                className="absolute inset-2 z-10 overflow-y-auto rounded-xl bg-zinc-900/95 p-1.5 shadow-2xl ring-1 "
                "ring-white/10 backdrop-blur-xl @md:inset-auto @md:right-3 @md:bottom-[4.75rem] "
                "@md:max-h-[calc(100%-5.5rem)] @md:w-64 @md:rounded-2xl @md:bg-zinc-900/90",
                children=[
                    div(
                        className="flex items-center justify-between",
                        children=[
                            p("Chapters", className="px-2.5 text-xs font-medium text-white/60"),
                            # A way out on a touch screen, where there is no Escape key.
                            button(
                                _VideoGlyph(_VIDEO_CLOSE, solid=False, size="size-4"),
                                type="button",
                                aria_label="Close chapters",
                                on_click=close_list,
                                className="grid size-8 cursor-pointer place-items-center rounded-full text-white/70 transition "
                                "hover:bg-white/10 hover:text-white focus-visible:outline-2 focus-visible:outline-white",
                            ),
                        ],
                    ),
                    ol(
                        children=[
                            li(
                                key=f"{index}",
                                children=[
                                    button(
                                        span(_video_clock(mark["start"]), className="w-12 shrink-0 font-mono text-[11px] tabular-nums text-white/60"),
                                        span(
                                            span(mark["title"], className="block truncate text-sm"),
                                            span(
                                                span(
                                                    style=f"width: {_chapter_played(marks, index, at, length)}%",
                                                    className="block h-full bg-white",
                                                ),
                                                className="mt-1.5 block h-0.5 overflow-hidden rounded-full bg-white/15",
                                            ),
                                            className="min-w-0 flex-1",
                                        ),
                                        type="button",
                                        aria_label=f"{mark['title']}, from {_video_clock(mark['start'])}",
                                        aria_current="true" if index == now else None,
                                        on_click=lambda: play_chapter(index),
                                        className="flex w-full cursor-pointer items-center gap-2 rounded-xl px-2.5 py-2 text-left "
                                        "transition focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-white "
                                        + ("bg-white/15 text-white" if index == now else "text-white/85 hover:bg-white/10"),
                                    )
                                ],
                            )
                            for index, mark in enumerate(marks)
                        ],
                    ),
                ],
            )
            if listing and chapters
            else None,
            # The controls, over a dark fade. While it plays they fade away, and come back for the pointer or keyboard;
            # on a touch screen, which has no pointer to hover, they stay.
            div(
                className="pointer-events-none absolute inset-x-0 bottom-0 bg-linear-to-t from-black/85 via-black/40 "
                "to-transparent px-2 pt-10 pb-1.5 transition-opacity duration-300 motion-reduce:transition-none "
                "@md:px-4 @md:pt-16 @md:pb-2.5 "
                + (
                    "opacity-0 group-hover/player:opacity-100 group-focus-within/player:opacity-100 pointer-coarse:opacity-100"
                    if playing and not listing
                    else "opacity-100"
                ),
                children=[
                    # The seek bar: a segment per chapter, filled as far as it has played, under an invisible range
                    # input that does the seeking and speaks to screen readers.
                    div(
                        className="group/bar pointer-events-auto relative mx-1 flex h-5 items-center rounded "
                        "has-[input:focus-visible]:outline-2 has-[input:focus-visible]:outline-white",
                        children=[
                            div(
                                aria_hidden="true",
                                className="flex w-full gap-[3px]",
                                children=[
                                    div(
                                        key=f"{index}",
                                        style=f"flex: {_chapter_end(marks, index, length) - mark['start']} 1 0%",
                                        className="h-1 overflow-hidden rounded-full bg-white/25 transition-[height] "
                                        "group-hover/bar:h-1.5 motion-reduce:transition-none",
                                        children=[
                                            div(
                                                style=f"width: {_chapter_played(marks, index, at, length)}%",
                                                className="h-full bg-white",
                                            )
                                        ],
                                    )
                                    for index, mark in enumerate(marks)
                                ],
                            ),
                            span(
                                aria_hidden="true",
                                style=f"left: {at / length * 100 if length > 0 else 0}%",
                                className="absolute size-3.5 -translate-x-1/2 scale-0 rounded-full bg-white shadow transition "
                                "group-hover/bar:scale-100 motion-reduce:transition-none",
                            ),
                            input(
                                type="range",
                                min=0,
                                max=length,
                                step=0.1,
                                value=at,
                                aria_label="Position",
                                aria_valuetext=f"{_video_clock(at)} of {_video_clock(length)}"
                                + (f", {marks[now]['title']}" if chapters else ""),
                                on_input=lambda moved: set_at(float(moved)),
                                className="absolute inset-0 w-full cursor-pointer opacity-0",
                            ),
                        ],
                    ),
                    div(
                        className="pointer-events-auto mt-0.5 flex items-center @md:mt-1 @md:gap-0.5",
                        children=[
                            button(
                                _VideoGlyph(_VIDEO_PAUSE if playing else _VIDEO_PLAY),
                                type="button",
                                aria_label="Pause" if playing else "Play",
                                on_click=lambda: set_playing(not playing),
                                className=control,
                            ),
                            button(
                                _VideoGlyph(_VIDEO_BACK, solid=False),
                                type="button",
                                aria_label="Back 10 seconds",
                                on_click=lambda: go_to(at - _VIDEO_SKIP),
                                className=skip,
                            ),
                            button(
                                _VideoGlyph(_VIDEO_FORWARD, solid=False),
                                type="button",
                                aria_label="Forward 10 seconds",
                                on_click=lambda: go_to(at + _VIDEO_SKIP),
                                className=skip,
                            ),
                            button(
                                svg(
                                    path(d=_VIDEO_SPEAKER, fill="currentColor"),
                                    path(
                                        d=_VIDEO_SILENT if muted else _VIDEO_LOUD,
                                        fill="none",
                                        stroke="currentColor",
                                        stroke_width="2",
                                        stroke_linecap="round",
                                    ),
                                    view_box="0 0 24 24",
                                    className="size-5",
                                    aria_hidden="true",
                                ),
                                type="button",
                                aria_label="Mute",
                                aria_pressed="true" if muted else "false",
                                on_click=lambda: set_muted(not muted),
                                className=control,
                            ),
                            input(
                                type="range",
                                min=0,
                                max=100,
                                step=5,
                                value=0 if muted else volume * 100,
                                aria_label="Volume",
                                aria_valuetext="Muted" if muted else f"{volume * 100:.0f}%",
                                on_input=lambda level: loudness(float(level)),
                                className="hidden w-20 cursor-pointer accent-white @md:block",
                            ),
                            p(
                                className="ml-1 flex min-w-0 flex-1 items-baseline gap-2 text-sm @md:ml-2",
                                children=[
                                    span(
                                        f"{_video_clock(at)} / {_video_clock(length)}",
                                        className="shrink-0 font-mono text-xs tabular-nums text-white/90",
                                    ),
                                    span(marks[now]["title"], className="hidden truncate text-white/70 @lg:inline")
                                    if chapters
                                    else None,
                                ],
                            ),
                            button(
                                _VideoGlyph(_VIDEO_LIST, solid=False, size="size-4"),
                                span("Chapters", className="hidden @md:inline"),
                                type="button",
                                id=f"{ids}-chapters",
                                aria_label="Chapters",
                                aria_expanded="true" if listing else "false",
                                aria_controls=f"{ids}-list" if listing else None,
                                on_click=lambda: set_listing(not listing),
                                className="flex shrink-0 cursor-pointer items-center gap-1.5 rounded-full px-2 py-1.5 text-xs font-medium "
                                "transition focus-visible:outline-2 focus-visible:outline-white @md:px-3 "
                                + ("bg-white/25" if listing else "bg-white/10 hover:bg-white/20"),
                            )
                            if chapters
                            else None,
                            select(
                                [option(f"{s}×", value=s, className="bg-zinc-900") for s in _VIDEO_SPEEDS],
                                value=speed,
                                aria_label="Speed",
                                on_change=set_speed,
                                className="ml-1 hidden shrink-0 cursor-pointer appearance-none rounded-full bg-white/10 px-2.5 py-1.5 "
                                "text-xs font-medium tabular-nums text-white transition [text-align-last:center] hover:bg-white/20 "
                                "focus-visible:outline-2 focus-visible:outline-white @3xs:block @md:ml-1.5 @md:px-3",
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
