# Generated from https://github.com/spidder-dev/components (6d20712)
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
Switch, Slider, Select, Combobox, Tabs, Alert, Spinner, Skeleton, Progress, Toast, Tooltip, ThemeToggle, AsyncView,
Dialog, DatePicker, Drawer and DrawerFooter, Accordion, Menu, Table and TableCell, DataTable, DataChart, ChartCell, VirtualList, BarChart, LineChart, AreaChart, Stat and Sparkline, SegmentedBar and Donut, Histogram and Waterfall, FunnelChart and GoalBars, ScatterChart, Heatmap, Pagination,
FilePicker, MultiFilePicker, FileThumbnail, AudioPlayer and VideoPlayer.

The look: zinc greys with one accent colour (near-black unless you set
`accent` under `[tool.spidder]`), surfaces lifted by a
hairline edge and two soft shadows, tinted icon tiles, and dark glass toasts.
Motion is short and has a purpose: a sweep of light across a primary button,
a switch that springs, a dialog that settles into place. It all stops for
people who ask their system to reduce motion.

Every component has a dark look too, shown when the page is dark: set
`theme` under `[tool.spidder]` ("light", the default, "dark" or "auto"),
or let visitors choose with `ThemeToggle`.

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

from json import dumps

from urllib.parse import quote, quote_plus

from spidder import (
    after,
    merge_classes,
    Element,
    audio,
    button,
    circle,
    component,
    dialog,
    div,
    download,
    every,
    fetch,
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
    location,
    main,
    nav,
    navigate,
    ol,
    option,
    p,
    page_title,
    path,
    post,
    preview,
    section,
    select,
    set_theme,
    source,
    span,
    state,
    svg,
    table,
    tbody,
    td,
    textarea,
    tfoot,
    th,
    thead,
    theme,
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
    "bg-white dark:bg-zinc-900 ring-1 ring-zinc-950/[0.07] dark:ring-white/10 "
    "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_8px_24px_-8px_rgb(24_24_27/0.08)] forced-colors:border"
)

# A tick box, ticked and not: Checkbox's, and the ones in DataTable's rows.
BOX_ON = (
    "bg-accent bg-linear-to-b from-white/15 to-transparent text-accent-contrast ring-1 ring-accent-strong "
    "inset-shadow-[0_1px_0_rgb(255_255_255/0.18)] shadow-sm shadow-accent/30 "
    "forced-colors:forced-color-adjust-none forced-colors:border-[color:CanvasText] "
    "forced-colors:bg-[color:CanvasText] forced-colors:text-[color:Canvas]"
)

BOX_OFF = (
    "bg-white dark:bg-zinc-900 text-transparent ring-1 ring-zinc-950/15 dark:ring-white/[0.21] shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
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
    "sun": "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4L6 18M18 6l1.4-1.4",
    "moon": "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z",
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

_HEADING = "text-3xl font-semibold tracking-tight text-balance text-zinc-950 dark:text-zinc-50"

# The content, evenly spaced. Text, paragraphs, headings and lists placed
# straight in it look finished with no classes. These rules add no
# specificity (`:where`), so an element's own classes win, and they reach
# only the Page's direct children: nothing inside a component changes.
_CONTENT = (
    "mt-6 flex flex-col gap-4 text-sm leading-relaxed text-zinc-600 dark:text-zinc-400 "
    "[:where(&>h2)]:pt-4 [:where(&>h2)]:text-lg [:where(&>h2)]:font-semibold [:where(&>h2)]:text-zinc-950 dark:[:where(&>h2)]:text-zinc-50 "
    "[:where(&>ul,&>ol)]:overflow-hidden [:where(&>ul,&>ol)]:rounded-xl [:where(&>ul,&>ol)]:border "
    "[:where(&>ul,&>ol)]:border-zinc-950/10 dark:[:where(&>ul,&>ol)]:border-white/[0.14] [:where(&>ul,&>ol)]:bg-white dark:[:where(&>ul,&>ol)]:bg-zinc-900 [:where(&>ul,&>ol)]:shadow-sm "
    "[:where(&>ol)]:list-inside [:where(&>ol)]:list-decimal "
    "[:where(&>ul>li,&>ol>li)]:px-4 [:where(&>ul>li,&>ol>li)]:py-2.5 [:where(&>ul>li,&>ol>li)]:text-zinc-700 dark:[:where(&>ul>li,&>ol>li)]:text-zinc-300 "
    "[:where(&>ul>li+li,&>ol>li+li)]:border-t [:where(&>ul>li+li,&>ol>li+li)]:border-zinc-950/5 dark:[:where(&>ul>li+li,&>ol>li+li)]:border-white/10 "
    "[:where(&>ul>li>strong,&>ol>li>strong)]:font-medium [:where(&>ul>li>strong,&>ol>li>strong)]:text-zinc-950 dark:[:where(&>ul>li>strong,&>ol>li>strong)]:text-zinc-50"
)

# Every thumb rule twice: Chrome, Safari and Edge style ::-webkit-slider-thumb,
# Firefox ::-moz-range-thumb, and a selector list naming both would be dropped.
_THUMB = (
    "[&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full "
    "[&::-webkit-slider-thumb]:bg-white dark:[&::-webkit-slider-thumb]:bg-zinc-900 [&::-webkit-slider-thumb]:transition-transform "
    "[&::-webkit-slider-thumb]:duration-150 [&::-webkit-slider-thumb]:ease-[cubic-bezier(.34,1.56,.64,1)] "
    "[&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:bg-white dark:[&::-moz-range-thumb]:bg-zinc-900 "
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

# The look that Table and DataTable share.
TABLE = "w-full border-collapse text-left text-sm"

TABLE_HEAD = "border-b border-zinc-950/[0.06] dark:border-white/10 bg-zinc-50/80 dark:bg-zinc-800/40"

TABLE_BODY = "divide-y divide-zinc-950/[0.05] dark:divide-white/10"

TABLE_ROW = (
    "transition-colors hover:bg-zinc-50/80 dark:hover:bg-zinc-800/40 hover:shadow-[inset_3px_0_0_var(--color-accent)] "
)

TABLE_STRIPE = "even:bg-zinc-50/60 dark:even:bg-zinc-800/30"

# A small chart's height in pixels: an Avatar's, so it doesn't make its row taller.
_CELL_CHART_HEIGHT = 28

# The boxes are 44 px to tap, without making the rows taller.
_PICK_CELL = "w-px py-0 pr-0 pl-2"

# A choice to turn on and off, in the panels above the rows.
_CHOICE = "h-8 cursor-pointer rounded-full px-3 text-sm ring-1 ring-inset transition motion-reduce:transition-none " + ACCENT_RING

_CHOICE_ON = " bg-accent text-accent-contrast ring-accent-strong forced-colors:border-4"

_CHOICE_OFF = (
    " bg-white text-zinc-700 ring-zinc-950/12 hover:ring-zinc-950/25 forced-colors:border "
    "dark:bg-zinc-900 dark:text-zinc-300 dark:ring-white/[0.17] dark:hover:ring-white/[0.28]"
)

# Each series' colour, by its place: the first in the accent, the second in grey behind it, as a
# period before is drawn, then orange and aqua. That order is colour-blind safe, and a series keeps
# its colour when others are added or taken away.
_CHART_STROKES = ["stroke-accent", "stroke-zinc-400 dark:stroke-zinc-500", "stroke-[#f47230] dark:stroke-[#e76624]", "stroke-[#00b894] dark:stroke-[#00a888]"]

_CHART_FILLS = ["bg-accent", "bg-zinc-400 dark:bg-zinc-500", "bg-[#f47230] dark:bg-[#e76624]", "bg-[#00b894] dark:bg-[#00a888]"]

# The parts of a whole, in the tested colour-blind-safe order: blue, orange, aqua and yellow, then
# magenta and green. Parts past the last fold into "Other", in grey.
_CHART_PARTS = ["bg-[#257de0] dark:bg-[#338ced]", "bg-[#f47230] dark:bg-[#e76624]", "bg-[#00b894] dark:bg-[#00a888]", "bg-[#f2a600] dark:bg-[#d28e05]", "bg-[#ee7fac] dark:bg-[#e24d8b]", "bg-[#008a17] dark:bg-[#0aac23]"]

# The y axis's labels sit in a column this wide, left of the plot.
_CHART_GUTTER = 52

# A bar across is this many pixels thick, or each of a group's, with 2 pixels between.
_CHART_ACROSS = 20

_CHART_ACROSS_GROUPED = 12

_CHART_RINGS = ["stroke-[#257de0] dark:stroke-[#338ced]", "stroke-[#f47230] dark:stroke-[#e76624]", "stroke-[#00b894] dark:stroke-[#00a888]", "stroke-[#f2a600] dark:stroke-[#d28e05]"]

# A waterfall's bars: its totals in the accent, a rise in blue and a fall in red, the tested pair.
_CHART_STEPS = {"total": "bg-accent", "up": "bg-[#257de0] dark:bg-[#338ced]", "down": "bg-[#ec4647] dark:bg-[#eb6263]"}

# A funnel's steps, light to dark through one blue: a validated ordinal ramp, its light end still
# clearing 2:1 against white. Past five steps, neighbours may share a blue.
_CHART_FUNNEL = ["bg-[#84b9f3] dark:bg-[#9dc8f7]", "bg-[#519ced] dark:bg-[#6aabf1]", "bg-[#257de0] dark:bg-[#338ced]", "bg-[#1b64be] dark:bg-[#2370cd]", "bg-[#0f4a96] dark:bg-[#1757ac]"]

# A scatter's groups: the first three of the parts' order, the most that stay apart for every pair;
# a fourth group and later ones are grey.
_CHART_GROUPS = ["bg-[#257de0] dark:bg-[#338ced]", "bg-[#f47230] dark:bg-[#e76624]", "bg-[#00b894] dark:bg-[#00a888]"]

# A heatmap's cells, light to dark through one blue as their values rise: the sequential ramp.
_CHART_HEAT = ["bg-[#cce3fd] dark:bg-[#0e3d7e]", "bg-[#9dc8f7] dark:bg-[#1757ac]", "bg-[#6aabf1] dark:bg-[#2370cd]", "bg-[#338ced]", "bg-[#2370cd] dark:bg-[#6aabf1]", "bg-[#1757ac] dark:bg-[#9dc8f7]", "bg-[#0e3d7e] dark:bg-[#cce3fd]"]

_CHART_WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]

_CHART_MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]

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
    eye-off, menu, bell, sun, moon. `size` is "sm", "md" or "lg"."""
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
            "inline-flex items-center gap-2.5 text-sm text-zinc-500 dark:text-zinc-400", className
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
        "var(--color-zinc-100)_100%)] dark:bg-[linear-gradient(90deg,var(--color-zinc-800)_0%,var(--color-zinc-700)_50%,"
        "var(--color-zinc-800)_100%)] bg-size-[200%_100%] animate-spidder-shimmer motion-reduce:animate-none "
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
                    span(label, className="font-medium text-zinc-800 dark:text-zinc-200"),
                    span(f"{round(shown)}%", className="text-zinc-500 dark:text-zinc-400 tabular-nums"),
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
                className="relative h-2 w-full overflow-hidden rounded-full bg-zinc-950/[0.06] dark:bg-white/[0.07] "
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
            "bg-white dark:bg-zinc-900 text-zinc-800 dark:text-zinc-200 ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-[0_1px_2px_rgb(24_24_27/0.06)] "
            "hover:bg-zinc-50 dark:hover:bg-zinc-800/50 hover:text-zinc-950 dark:hover:text-zinc-50 hover:ring-zinc-950/15 dark:hover:ring-white/[0.21] forced-colors:border"
            if variant == "secondary"
            else "bg-accent-soft text-accent-ink ring-1 ring-inset ring-accent/10 hover:bg-accent/10 forced-colors:border"
            if variant == "soft"
            else "text-zinc-600 dark:text-zinc-400 hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] hover:text-zinc-950 dark:hover:text-zinc-50"
            if variant == "ghost"
            else "border border-transparent font-semibold text-zinc-900 dark:text-zinc-100 animate-spidder-beam "
            "[background:linear-gradient(white,white)_padding-box,conic-gradient(from_var(--spidder-angle),"
            "var(--color-zinc-200)_0%,var(--color-zinc-200)_55%,var(--color-accent-light)_75%,"
            "var(--color-accent)_88%,var(--color-zinc-200)_100%)_border-box] "
            "dark:[background:linear-gradient(var(--color-zinc-900),var(--color-zinc-900))_padding-box,conic-gradient(from_var(--spidder-angle),"
            "var(--color-zinc-700)_0%,var(--color-zinc-700)_55%,var(--color-accent-light)_75%,"
            "var(--color-accent)_88%,var(--color-zinc-700)_100%)_border-box] "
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
            "bg-emerald-50 dark:bg-emerald-500/10 text-emerald-700 dark:text-emerald-300 ring-emerald-600/20 dark:ring-emerald-400/30"
            if tone == "green"
            else "bg-amber-50 dark:bg-amber-500/10 text-amber-800 dark:text-amber-200 ring-amber-600/25 dark:ring-amber-400/35"
            if tone == "amber"
            else "bg-red-50 dark:bg-red-500/10 text-red-700 dark:text-red-300 ring-red-600/20 dark:ring-red-400/30"
            if tone == "red"
            else "bg-sky-50 dark:bg-sky-500/10 text-sky-700 dark:text-sky-300 ring-sky-600/20 dark:ring-sky-400/30"
            if tone == "blue"
            else "bg-indigo-50 dark:bg-indigo-500/10 text-indigo-700 dark:text-indigo-300 ring-indigo-600/20 dark:ring-indigo-400/30"
            if tone == "indigo"
            else "bg-zinc-50 dark:bg-zinc-800/50 text-zinc-700 dark:text-zinc-300 ring-zinc-500/20"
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
                            else "bg-zinc-400 dark:bg-zinc-500"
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
        "ring-2 ring-white dark:ring-zinc-950 shadow-[0_1px_2px_rgb(24_24_27/0.15)] "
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
        className=merge_classes("relative overflow-hidden rounded-xl bg-zinc-100 dark:bg-zinc-800 forced-colors:border " + shape, className),
        children=[
            span(
                aria_hidden="true",
                className="absolute inset-0 bg-[linear-gradient(90deg,var(--color-zinc-100)_0%,var(--color-zinc-200)_50%,"
                "var(--color-zinc-100)_100%)] dark:bg-[linear-gradient(90deg,var(--color-zinc-800)_0%,var(--color-zinc-700)_50%,"
                "var(--color-zinc-800)_100%)] bg-size-[200%_100%] animate-spidder-shimmer motion-reduce:animate-none",
            )
            if waiting
            else None,
            span(
                aria_hidden="true",
                className="absolute inset-0 flex flex-col items-center justify-center gap-2 p-3 text-center text-sm text-zinc-600 dark:text-zinc-400",
                children=[Icon("image", className="text-zinc-400 dark:text-zinc-500"), span(fallback)],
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
                figcaption(caption, className="text-sm text-zinc-500 dark:text-zinc-400"),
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
            "dark:[background:linear-gradient(var(--color-zinc-900),var(--color-zinc-900))_padding-box,conic-gradient(from_var(--spidder-angle),"
            "var(--color-zinc-700)_0%,var(--color-zinc-700)_50%,var(--color-accent-light)_72%,"
            "var(--color-accent)_86%,var(--color-zinc-700)_100%)_border-box] "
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
                            h3(title, className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                            p(description, className="text-sm text-zinc-500 dark:text-zinc-400") if description else None,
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
            span(label, className="text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    span(
                        className="pointer-events-none absolute left-3 transition-colors duration-150 "
                        + ("text-red-400" if error else "text-zinc-400 dark:text-zinc-500 group-focus-within/field:text-accent-ink"),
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
            "h-10 w-full rounded-lg bg-white dark:bg-zinc-900 px-3 text-sm text-zinc-950 dark:text-zinc-50 "
                        "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset transition duration-150 forced-colors:border "
                        "placeholder:text-zinc-500 dark:placeholder:text-zinc-400 focus:outline-4 focus:outline-offset-0 "
                        + ("pl-9.5 " if icon else "")
                        + (
                            "ring-red-300 dark:ring-red-500/50 focus:ring-red-500 focus:outline-red-500/15"
                            if error
                            else "ring-zinc-950/12 dark:ring-white/[0.17] hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] focus:ring-accent focus:outline-accent/10"
                        ), className
        ),
                    ),
                ],
            ),
            span(
                id=f"{field}-error",
                className="flex items-center gap-1.5 text-xs font-medium text-red-600 dark:text-red-400",
                children=[Icon("error", size="sm"), span(error)],
            )
            if error
            else span(hint, id=f"{field}-hint", className="text-xs text-zinc-500 dark:text-zinc-400")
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
            span(label, className="text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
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
                    "block w-full rounded-xl px-3.5 py-2.5 text-sm/6 text-zinc-950 dark:text-zinc-50 transition duration-150 "
                    "placeholder:text-zinc-500 dark:placeholder:text-zinc-400 focus:outline-4 focus:outline-offset-0 disabled:cursor-not-allowed "
                    "disabled:opacity-50 motion-reduce:transition-none forced-colors:border "
                    + ("field-sizing-content max-h-72 resize-none " if autogrow else "resize-y ")
                    + (
                        "bg-white dark:bg-zinc-900 shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset "
                        if variant == "outline"
                        else "bg-zinc-950/[0.04] dark:bg-white/5 ring-1 ring-inset hover:bg-zinc-950/[0.06] dark:hover:bg-white/[0.07] focus:bg-white dark:focus:bg-zinc-900 "
                    )
                    + (
                        "ring-red-300 dark:ring-red-500/50 focus:ring-red-500 focus:outline-red-500/15"
                        if error
                        else "ring-zinc-950/12 dark:ring-white/[0.17] hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] focus:ring-accent focus:outline-accent/10"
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
                        className="flex items-center gap-1.5 text-xs font-medium text-red-600 dark:text-red-400",
                        children=[Icon("error", size="sm"), span(error)],
                    )
                    if error
                    else span(hint, id=f"{box}-hint", className="text-xs text-zinc-500 dark:text-zinc-400")
                    if hint
                    else span(),
                    span(
                        f"{count}/{max_length}",
                        id=f"{box}-count",
                        className="shrink-0 text-xs tabular-nums transition-colors "
                        + (
                            "font-medium text-red-600 dark:text-red-400"
                            if count >= max_length
                            else "font-medium text-amber-700 dark:text-amber-300"
                            if count >= max_length * 0.9
                            else "text-zinc-500 dark:text-zinc-400"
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
                    BOX_ON
                    if checked
                    else BOX_OFF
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
                    span(label, className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                    span(description, id=f"{box}-description", className="text-sm text-zinc-500 dark:text-zinc-400") if description else None,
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
            legend(label, className="mb-3 text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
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
                else "bg-white dark:bg-zinc-900 ring-zinc-950/10 dark:ring-white/[0.14] shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                + ("" if off else "hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] hover:shadow-sm ")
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
                    else "bg-white dark:bg-zinc-900 ring-1 ring-zinc-950/15 dark:ring-white/[0.21] shadow-[0_1px_2px_rgb(24_24_27/0.05)] "
                    + ("" if off else "group-hover:ring-accent/40")
                ),
                children=[
                    span(
                        className="size-1.5 rounded-full bg-white dark:bg-zinc-900 transition duration-200 "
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
                        className="text-sm font-medium " + ("text-accent-ink" if cards and picked else "text-zinc-900 dark:text-zinc-100"),
                    ),
                    span(
                        description,
                        id=f"{group}-{i}-description",
                        className="text-sm " + ("text-zinc-600 dark:text-zinc-400" if cards and picked else "text-zinc-500 dark:text-zinc-400"),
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
                    else "bg-zinc-200 dark:bg-zinc-700 inset-shadow-[0_1px_2px_rgb(0_0_0/0.1)] justify-start"
                    + ("" if disabled else " hover:bg-zinc-300 dark:hover:bg-zinc-600")
                ),
                children=[
                    span(
                        className="h-5 w-5 rounded-full bg-white dark:bg-zinc-900 shadow-[0_1px_3px_rgb(0_0_0/0.25),0_1px_1px_rgb(0_0_0/0.06)] "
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
                    span(label, className="text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                    span(description, id=f"{switch}-description", className="text-sm text-zinc-500 dark:text-zinc-400") if description else None,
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
                    span(label, className="font-medium text-zinc-800 dark:text-zinc-200"),
                    span(f"{value}{suffix}", aria_hidden="true", className="text-zinc-500 dark:text-zinc-400 tabular-nums"),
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
                            "h-6 bg-zinc-950/[0.06] dark:bg-white/[0.07] inset-shadow-[0_1px_2px_rgb(24_24_27/0.1)]"
                            if thick
                            else "h-1.5 bg-zinc-950/[0.08] dark:bg-white/10 inset-shadow-[0_1px_1px_rgb(24_24_27/0.08)]"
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
            span(label, className="text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
            div(
                className="relative flex items-center",
                children=[
                    select(
                        value=value,
                        aria_label=label if label else None,
                        on_change=on_change,
                        className=merge_classes(
            "h-10 w-full cursor-pointer appearance-none rounded-lg bg-white dark:bg-zinc-900 pr-9 pl-3 text-sm "
                        + ("text-zinc-500 dark:text-zinc-400 " if placeholder and value == "" else "text-zinc-950 dark:text-zinc-50 ") +
                        "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset ring-zinc-950/12 dark:ring-white/[0.17] "
                        "transition duration-150 hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] focus:outline-4 focus:outline-offset-0 "
                        "focus:outline-accent/10 focus:ring-accent forced-colors:border", className
        ),
                        # The placeholder is its own option, with a fixed value="": one
                        # made in the comprehension below lost its empty value, so the
                        # select matched nothing and showed a blank box (#95).
                        children=[option(placeholder, value="", disabled=True) if placeholder else None]
                        + [option(choice, value=choice, key=choice) for choice in options],
                    ),
                    span(
                        className="pointer-events-none absolute right-2.5 text-zinc-400 dark:text-zinc-500 transition-colors "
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
            span(label, id=f"{combo}-label", className="text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
            button(
                id=f"{combo}-trigger",
                type="button",
                aria_haspopup="listbox",
                aria_expanded="true" if open else "false",
                aria_labelledby=f"{combo}-label {combo}-trigger" if label else None,
                on_click=lambda: (set_query(""), set_active(0), set_open(not open), focus(f"{combo}-input")),
                className="flex h-10 w-full items-center justify-between gap-2 rounded-lg bg-white dark:bg-zinc-900 px-3 text-left "
                "text-sm shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-zinc-950/12 dark:ring-white/[0.17] ring-inset transition "
                "hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] forced-colors:border " + ACCENT_RING,
                children=[
                    span(value if value else placeholder, className="truncate " + ("text-zinc-950 dark:text-zinc-50" if value else "text-zinc-500 dark:text-zinc-400")),
                    span(className="text-zinc-400 dark:text-zinc-500", children=[Icon("chevrons-up-down", size="sm")]),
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
                    else "absolute top-full left-0 z-50 mt-2 w-full min-w-60 overflow-hidden rounded-xl bg-white/95 dark:bg-zinc-900/95 "
                    "ring-1 ring-zinc-950/[0.08] dark:ring-white/[0.11] backdrop-blur-xl forced-colors:border "
                    "shadow-[0_2px_6px_rgb(24_24_27/0.05),0_16px_40px_-12px_rgb(24_24_27/0.25)] transition duration-200 "
                    "ease-[cubic-bezier(.34,1.56,.64,1)] starting:-translate-y-1 starting:scale-95 starting:opacity-0 "
                    "origin-top motion-reduce:transition-none"
                ),
                children=[
                    div(
                        className="relative flex items-center"
                        + ("" if field else " border-b border-zinc-950/[0.06] dark:border-white/10"),
                        children=[
                            span(
                                className="pointer-events-none absolute left-3 text-zinc-400 dark:text-zinc-500",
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
                                className="w-full pr-9 pl-9 text-sm text-zinc-950 dark:text-zinc-50 placeholder:text-zinc-500 dark:placeholder:text-zinc-400 "
                                + (
                                    "h-10 rounded-lg bg-white dark:bg-zinc-900 shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-inset "
                                    "ring-zinc-950/12 dark:ring-white/[0.17] transition duration-150 hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] focus:ring-accent "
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
                                className="absolute right-1.5 grid size-7 place-items-center rounded-md text-zinc-400 dark:text-zinc-500 "
                                "transition hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] hover:text-zinc-600 dark:hover:text-zinc-400",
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
                            "absolute top-full left-0 mt-2 w-full overflow-hidden rounded-xl bg-white/95 dark:bg-zinc-900/95 ring-1 "
                            "ring-zinc-950/[0.08] dark:ring-white/[0.11] backdrop-blur-xl forced-colors:border "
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
                                            "bg-zinc-100 dark:bg-zinc-800 text-zinc-950 dark:text-zinc-50 forced-colors:bg-[color:CanvasText] "
                                            "forced-colors:text-[color:Canvas]"
                                            if i == active
                                            else "text-zinc-700 dark:text-zinc-300 forced-colors:text-[color:CanvasText]"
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
                            p(empty, role="status", className="px-4 py-6 text-center text-sm text-zinc-500 dark:text-zinc-400")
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
                    "flex gap-2 border-b border-zinc-950/10 dark:border-white/[0.14]"
                    if variant == "underline"
                    else "inline-flex w-fit gap-1 rounded-xl bg-zinc-950/[0.04] dark:bg-white/5 p-1 ring-1 ring-inset ring-zinc-950/[0.04] dark:ring-white/10",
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
                                    "text-zinc-950 dark:text-zinc-50 after:bg-accent forced-colors:after:forced-color-adjust-none "
                                    "forced-colors:after:h-1 forced-colors:after:bg-[color:CanvasText]"
                                    if tab == selected
                                    else "text-zinc-600 dark:text-zinc-400 after:bg-transparent hover:text-zinc-800 dark:hover:text-zinc-200 hover:after:bg-zinc-300 dark:hover:after:bg-zinc-600"
                                )
                            )
                            if variant == "underline"
                            else (
                                "rounded-lg px-3.5 py-1.5 "
                                + (
                                    "bg-white dark:bg-zinc-900 text-zinc-950 dark:text-zinc-50 ring-1 ring-zinc-950/[0.06] dark:ring-white/10 forced-colors:forced-color-adjust-none "
                                    "forced-colors:bg-[color:CanvasText] forced-colors:text-[color:Canvas] "
                                    "shadow-[0_1px_2px_rgb(24_24_27/0.08),0_2px_6px_-2px_rgb(24_24_27/0.06)]"
                                    if tab == selected
                                    else "text-zinc-600 dark:text-zinc-400 hover:bg-white/60 dark:hover:bg-zinc-900/60 hover:text-zinc-900 dark:hover:text-zinc-100"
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
            "relative flex gap-3.5 overflow-hidden rounded-xl bg-white dark:bg-zinc-900 p-4 text-sm ring-1 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04)] forced-colors:border "
        + (
            "bg-linear-to-r from-emerald-50 dark:from-emerald-500/10 via-white dark:via-zinc-900 to-white dark:to-zinc-900 ring-emerald-600/15 dark:ring-emerald-400/25"
            if tone == "success"
            else "bg-linear-to-r from-amber-50 dark:from-amber-500/10 via-white dark:via-zinc-900 to-white dark:to-zinc-900 ring-amber-600/20 dark:ring-amber-400/30"
            if tone == "warning"
            else "bg-linear-to-r from-red-50 dark:from-red-500/10 via-white dark:via-zinc-900 to-white dark:to-zinc-900 ring-red-600/15 dark:ring-red-400/25"
            if tone == "error"
            else "bg-linear-to-r from-sky-50 dark:from-sky-500/10 via-white dark:via-zinc-900 to-white dark:to-zinc-900 ring-sky-600/15 dark:ring-sky-400/25"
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
                    "bg-emerald-100 dark:bg-emerald-500/15 text-emerald-600 dark:text-emerald-400 ring-emerald-600/15 dark:ring-emerald-400/25"
                    if tone == "success"
                    else "bg-amber-100 dark:bg-amber-500/15 text-amber-600 dark:text-amber-400 ring-amber-600/20 dark:ring-amber-400/30"
                    if tone == "warning"
                    else "bg-red-100 dark:bg-red-500/15 text-red-600 dark:text-red-400 ring-red-600/15 dark:ring-red-400/25"
                    if tone == "error"
                    else "bg-sky-100 dark:bg-sky-500/15 text-sky-600 dark:text-sky-400 ring-sky-600/15 dark:ring-sky-400/25"
                ),
                children=[Icon(tone if tone == "success" or tone == "warning" or tone == "error" else "info")],
            ),
            div(
                className="flex flex-col gap-1 pt-1" + (" pr-8" if on_close else ""),
                children=[
                    span(title, className="font-semibold text-zinc-950 dark:text-zinc-50"),
                    div(content, children, className="text-zinc-600 dark:text-zinc-400"),
                ],
            ),
            button(
                type="button",
                aria_label="Dismiss",
                on_click=on_close,
                className="absolute top-3 right-3 cursor-pointer rounded-md p-1 text-zinc-500 dark:text-zinc-400 transition hover:text-zinc-700 dark:hover:text-zinc-300 "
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
                        "bg-zinc-900 dark:bg-zinc-800 text-white shadow-lg shadow-zinc-950/20 dark:shadow-black/40"
                        if dark
                        else "bg-white dark:bg-zinc-900 text-zinc-700 dark:text-zinc-300 ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-lg shadow-zinc-950/10 dark:shadow-black/20"
                    ),
                    className,
                ),
                children=[
                    span(text),
                    kbd(
                        shortcut,
                        aria_hidden="true",
                        className="rounded-md px-1.5 font-sans text-[11px] tracking-wide "
                        + ("bg-white/10 text-zinc-300" if dark else "bg-zinc-100 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-400"),
                    )
                    if shortcut
                    else None,
                    span(
                        className="absolute size-2 rotate-45 "
                        + _ARROW[side]
                        + (" border-transparent bg-zinc-900 dark:bg-zinc-800" if dark else " border-zinc-950/10 dark:border-white/[0.14] bg-white dark:bg-zinc-900")
                    ),
                ],
            ),
        ],
    )


@component
def ThemeToggle(className: str = ""):
    """A button that turns the page dark, and light again: a moon on a
    light page, a sun on a dark one. Screen readers hear it as "Dark
    theme, toggle button", pressed or not.

    The choice is kept in the browser, so the next visit starts in it (see
    `set_theme` in spidder). Until a visitor chooses, the page shows the
    `theme` setting under `[tool.spidder]`, light by default. Every
    spidder.ui component has a dark look; give your own elements one with
    Tailwind's `dark:` classes."""
    dark = theme() == "dark"
    return button(
        Icon("sun" if dark else "moon"),
        type="button",
        aria_label="Dark theme",
        aria_pressed="true" if dark else "false",
        title="Switch to light" if dark else "Switch to dark",
        on_click=lambda: set_theme("light" if dark else "dark"),
        className=merge_classes(
            "inline-grid size-9 shrink-0 cursor-pointer place-items-center rounded-lg text-zinc-600 transition "
            "hover:bg-zinc-950/5 hover:text-zinc-950 dark:text-zinc-400 dark:hover:bg-white/[0.06] dark:hover:text-zinc-50 "
            "motion-reduce:transition-none " + ACCENT_RING,
            className,
        ),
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
                className="fixed inset-0 bg-zinc-950/40 dark:bg-black/60 backdrop-blur-sm transition-opacity duration-200 "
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
            "pointer-events-auto relative flex w-full flex-col gap-6 rounded-2xl bg-white dark:bg-zinc-900 p-6 "
                        "focus:outline-none "
                        "ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-[0_24px_64px_-16px_rgb(24_24_27/0.4)] forced-colors:border transition duration-300 "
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
                                            "bg-red-100 dark:bg-red-500/15 text-red-600 dark:text-red-400 ring-red-50 dark:ring-red-500/10"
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
                                            h2(title, id=f"{window}-title", className="text-lg font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                                            p(description, id=f"{window}-description", className="text-sm/6 text-zinc-500 dark:text-zinc-400")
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
                                className="absolute top-4 right-4 cursor-pointer rounded-lg p-1.5 text-zinc-500 dark:text-zinc-400 transition "
                                "hover:rotate-90 hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] hover:text-zinc-700 dark:hover:text-zinc-300 motion-reduce:hover:rotate-0 "
                                + ACCENT_RING,
                                children=[Icon("x")],
                            ),
                            div(content, children, className="text-sm text-zinc-700 dark:text-zinc-300"),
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
            span(label, id=f"{calendar}-label", className="text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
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
                className="flex h-10 w-64 items-center gap-2.5 rounded-lg bg-white dark:bg-zinc-900 px-3 text-left text-sm "
                "shadow-[0_1px_2px_rgb(24_24_27/0.05)] ring-1 ring-zinc-950/12 dark:ring-white/[0.17] ring-inset transition "
                "hover:ring-zinc-950/20 dark:hover:ring-white/[0.28] forced-colors:border " + ACCENT_RING,
                children=[
                    span(className="text-zinc-400 dark:text-zinc-500", children=[Icon("calendar", size="sm")]),
                    span(_calendar_short(value) if value else placeholder, className="text-zinc-950 dark:text-zinc-50" if value else "text-zinc-500 dark:text-zinc-400"),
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
                    "absolute top-full left-0 z-50 mt-2 bg-white/95 dark:bg-zinc-900/95 ring-1 ring-zinc-950/[0.08] dark:ring-white/[0.11] backdrop-blur-xl "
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
                                className="grid size-8 place-items-center rounded-lg text-zinc-500 dark:text-zinc-400 transition "
                                "hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] hover:text-zinc-900 dark:hover:text-zinc-100 " + ACCENT_RING,
                                children=[Icon("chevron-left", size="sm")],
                            ),
                            span(
                                _calendar_title(month),
                                id=f"{calendar}-title",
                                aria_live="polite",
                                className="text-sm font-semibold text-zinc-950 dark:text-zinc-50",
                            ),
                            button(
                                type="button",
                                aria_label="Next month",
                                on_click=lambda: set_month(_calendar_move_months(month, 1)),
                                className="grid size-8 place-items-center rounded-lg text-zinc-500 dark:text-zinc-400 transition "
                                "hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] hover:text-zinc-900 dark:hover:text-zinc-100 " + ACCENT_RING,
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
                                        className="grid h-8 place-items-center text-[11px] font-medium text-zinc-500 dark:text-zinc-400",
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
                                                else " cursor-pointer hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] "
                                                + ("text-zinc-950 dark:text-zinc-50" if day[:7] == month[:7] else "text-zinc-500 dark:text-zinc-400")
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
                className="fixed inset-0 bg-zinc-950/40 dark:bg-black/60 backdrop-blur-[2px] transition-opacity duration-300 "
                "starting:opacity-0 motion-reduce:transition-none",
            ),
            div(
                tabindex="-1",
                autofocus=True,
                className=merge_classes(
                    "fixed flex flex-col overflow-hidden bg-white dark:bg-zinc-900 focus:outline-none transition-transform duration-500 "
                    "ease-[cubic-bezier(.32,.72,0,1)] motion-reduce:transition-none forced-colors:border "
                    + (_FLOATING[side] if floating else _PANEL[side])
                    + " "
                    + _SLIDE_FROM[side]
                    + " "
                    + ("" if side == "bottom" and not floating else _WIDTH[size])
                    + (
                        " ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-[0_24px_64px_-16px_rgb(24_24_27/0.45)]"
                        if floating
                        else " border-zinc-950/10 dark:border-white/[0.14] shadow-[0_0_64px_-16px_rgb(24_24_27/0.4)]"
                    ),
                    className,
                ),
                children=[
                    span(
                        aria_hidden="true",
                        className="mx-auto mt-3 h-1.5 w-12 shrink-0 rounded-full bg-zinc-950/10 dark:bg-white/[0.12]",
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
                                    h2(title, id=f"{panel}-title", className="text-lg font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                                    p(description, id=f"{panel}-description", className="text-sm/6 text-zinc-500 dark:text-zinc-400")
                                    if description
                                    else None,
                                ],
                            ),
                            button(
                                type="button",
                                aria_label="Close",
                                on_click=on_close,
                                className="-mt-1 -mr-2 shrink-0 cursor-pointer rounded-lg p-1.5 text-zinc-500 dark:text-zinc-400 transition "
                                "hover:rotate-90 hover:bg-zinc-950/5 dark:hover:bg-white/[0.06] hover:text-zinc-700 dark:hover:text-zinc-300 motion-reduce:hover:rotate-0 "
                                + ACCENT_RING,
                                children=[Icon("x")],
                            ),
                        ],
                    ),
                    # The footer, if any, ends the scrolling part: no padding under it.
                    div(
                        content,
                        children,
                        className="flex min-h-0 flex-1 flex-col overflow-y-auto px-6 pb-6 text-sm text-zinc-700 dark:text-zinc-300 "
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
            "sticky bottom-0 -mx-6 mt-auto flex items-center justify-end gap-2 border-t border-zinc-950/[0.06] dark:border-white/10 "
            "bg-white/90 dark:bg-zinc-900/90 px-6 py-4 backdrop-blur-md",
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
                    else "border-b border-zinc-950/[0.08] dark:border-white/[0.11] last:border-b-0"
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
                                "font-medium text-zinc-900 dark:text-zinc-100 transition-colors " + ACCENT_RING
                                + (" rounded-2xl px-5 py-4 hover:bg-zinc-950/[0.02] dark:hover:bg-white/[0.03]" if cards else " rounded-md py-4 hover:text-zinc-600 dark:hover:text-zinc-400"),
                                children=[
                                    span(item["title"]),
                                    span(
                                        className="grid size-6 shrink-0 place-items-center rounded-full text-zinc-500 dark:text-zinc-400 "
                                        "transition duration-300 ease-[cubic-bezier(.34,1.56,.64,1)] "
                                        "motion-reduce:transition-none "
                                        + (
                                            "bg-zinc-950/[0.04] dark:bg-white/5 group-hover:bg-zinc-950/[0.07] dark:group-hover:bg-white/[0.09] "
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
                                        className="pb-4 text-sm/6 whitespace-pre-line text-zinc-600 dark:text-zinc-400 "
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
                className="absolute top-full z-50 mt-2 flex min-w-56 flex-col gap-px rounded-xl bg-white/95 dark:bg-zinc-900/95 p-1.5 "
                "ring-1 ring-zinc-950/[0.08] dark:ring-white/[0.11] backdrop-blur-xl forced-colors:border "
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
                            ("bg-red-50 dark:bg-red-500/10 text-red-700 dark:text-red-300" if i == active else "text-red-600 dark:text-red-400")
                            if item.get("danger", False)
                            else ("bg-zinc-100 dark:bg-zinc-800 text-zinc-950 dark:text-zinc-50" if i == active else "text-zinc-700 dark:text-zinc-300")
                        ),
                        children=[
                            span(
                                className="transition-colors "
                                + (
                                    "opacity-80"
                                    if item.get("danger", False)
                                    else "text-accent-ink"
                                    if i == active
                                    else "text-zinc-400 dark:text-zinc-500"
                                ),
                                children=[Icon(item.get("icon", ""))],
                            )
                            if item.get("icon", "")
                            else None,
                            span(item["label"], className="flex-1"),
                            kbd(
                                item.get("shortcut", ""),
                                aria_hidden="true",
                                className="min-w-5 rounded-md bg-white dark:bg-zinc-900 px-1.5 py-px text-center font-sans text-[11px] "
                                "font-medium text-zinc-500 dark:text-zinc-400 ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-[0_1px_0_rgb(24_24_27/0.08)]",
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
                                    " cursor-not-allowed text-zinc-400 dark:text-zinc-500"
                                    if first
                                    else " text-zinc-700 dark:text-zinc-300 hover:bg-zinc-950/[0.04] dark:hover:bg-white/5 hover:text-zinc-950 dark:hover:text-zinc-50"
                                )
                                + (" pr-3 ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-xs" if variant == "simple" else ""),
                                children=[Icon("chevron-left", size="sm"), span("Previous", className="max-sm:sr-only")],
                            )
                        ]
                    ),
                    # "Page 3 of 10": the simple look, and the numbers' stand-in on phones,
                    # where a row of them would not fit.
                    li(
                        className="px-3 text-sm whitespace-nowrap text-zinc-500 dark:text-zinc-400 tabular-nums "
                        + ("" if variant == "simple" else "sm:hidden"),
                        children=[
                            span("Page "),
                            span(str(page), className="font-medium text-zinc-900 dark:text-zinc-100"),
                            span(f" of {pages}"),
                        ],
                    ),
                    [
                        li(
                            key=str(n),
                            className="flex items-center gap-1 max-sm:hidden",
                            children=[
                                span("…", aria_hidden="true", className="grid w-6 place-items-center text-zinc-400 dark:text-zinc-500")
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
                                        else " font-medium text-zinc-600 dark:text-zinc-400 hover:bg-zinc-950/[0.04] dark:hover:bg-white/5 hover:text-zinc-950 dark:hover:text-zinc-50"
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
                                    " cursor-not-allowed text-zinc-400 dark:text-zinc-500"
                                    if last
                                    else " text-zinc-700 dark:text-zinc-300 hover:bg-zinc-950/[0.04] dark:hover:bg-white/5 hover:text-zinc-950 dark:hover:text-zinc-50"
                                )
                                + (" pl-3 ring-1 ring-zinc-950/10 dark:ring-white/[0.14] shadow-xs" if variant == "simple" else ""),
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
    - `"format": money`, a function that gives the text to show for a value:
      yours, or a lambda, `lambda value: f"{value:.0%}"`. An avatar or a
      badge shows that text;
    - `"avatar": True`, to show the value (a name) with its `Avatar`;
    - `"badge": {"Active": "green", "Away": "amber"}`, to show the value as
      a `Badge`, coloured by the tone given for it (others are grey).

    `rows` is a list of dicts, one per row. Clicking a column's header sorts
    by it; clicking again reverses the order, and a third time restores the
    original. With no rows it shows `empty`. A missing value, `None`, shows
    as "–", and sorts last either way.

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
    shown = (
        sorted([row for row in rows if row[sort_by] is not None], key=lambda row: row[sort_by], reverse=descending)
        + [row for row in rows if row[sort_by] is None]
        if sort_by
        else rows
    )

    def sort(key: str):
        # A column's first click sorts by it, the second reverses, the third stops.
        again = sort_by == key
        stop = again and descending
        set_sort_by("" if stop else key)
        set_descending(again and not stop)
        set_page(1)

    # relative: the scroll box holds the hidden header text of a column
    # without a label too, which is absolutely positioned; without it, that
    # text sits outside the box and makes a narrow page scroll sideways.
    return div(
        className=merge_classes(
            "relative overflow-x-auto rounded-2xl " + SURFACE, className
        ),
        children=[
            table(
                aria_label=label or None,
                className=TABLE,
                children=[
                    thead(
                        className=TABLE_HEAD,
                        children=[
                            tr(
                                children=[
                                    _TableHeader(
                                        column,
                                        ("descending" if descending else "ascending") if column["key"] == sort_by else "",
                                        sort,
                                        key=column["key"],
                                    )
                                    for column in columns
                                ]
                            )
                        ],
                    ),
                    tbody(
                        className=TABLE_BODY,
                        children=[
                            tr(
                                className=TABLE_ROW + (TABLE_STRIPE if striped else ""),
                                children=[_TableData(column, row, column["key"] == columns[0]["key"], cell, key=column["key"]) for column in columns],
                            )
                            for row in (shown[start:end] if page_size else shown)
                        ],
                    ),
                ],
            ),
            _TableEmpty(empty) if not shown else None,
            _TableFooter(start + 1, end, str(len(rows)), current, pages, set_page, label) if pages > 1 else None,
        ],
    )


@component
def _TableHeader(column: dict, order: str, on_sort: Callable[[str], None]):
    """A column's header, which sorts by it. `order` is "ascending",
    "descending", or "" when the rows are sorted by another."""
    return th(
        scope="col",
        aria_sort=order or None,
        className="px-5 py-3 text-[11px] font-semibold tracking-wider text-zinc-500 dark:text-zinc-400 uppercase "
        + ("text-right" if column.get("align", "left") == "right" else "text-left"),
        children=[
            button(
                type="button",
                on_click=lambda: on_sort(column["key"]),
                className="group -mx-1.5 inline-flex cursor-pointer items-center gap-1 rounded-md "
                "px-1.5 py-0.5 uppercase transition hover:text-zinc-950 dark:hover:text-zinc-50 " + ACCENT_RING + " "
                + ("text-zinc-950 dark:text-zinc-50" if order else ""),
                children=[
                    span(column["label"]),
                    span(
                        className="transition " + ("opacity-100" if order else "opacity-0 group-hover:opacity-50"),
                        children=[Icon("chevron-up" if order == "ascending" else "chevron-down", size="sm")],
                    ),
                ],
            )
            if column.get("sortable", True)
            else span(column["label"] or column["key"], className="" if column["label"] else "sr-only"),
        ],
    )


@component
def _TableData(column: dict, row: dict, first: bool, cell: Callable[[dict, str], Element]):
    """A row's cell in a column."""
    return td(
        className="px-5 py-3.5 whitespace-nowrap "
        + (
            "text-right text-zinc-700 dark:text-zinc-300 tabular-nums"
            if column.get("align", "left") == "right"
            else "font-medium text-zinc-950 dark:text-zinc-50"
            if first
            else "text-zinc-600 dark:text-zinc-400"
        ),
        children=[
            cell(row, column["key"]) or TableCell(column, row)
            if cell
            else TableCell(column, row)
        ],
    )


@component
def _TableEmpty(text: str):
    return div(
        className="flex flex-col items-center gap-3 px-4 py-14 text-center",
        children=[
            span(
                className="flex size-12 items-center justify-center rounded-2xl bg-linear-to-b from-zinc-50 dark:from-zinc-800/50 "
                "to-zinc-100 dark:to-zinc-800 text-zinc-400 dark:text-zinc-500 ring-1 ring-inset ring-zinc-950/5 dark:ring-white/10",
                children=[Icon("search", size="lg")],
            ),
            span(text, className="text-sm font-medium text-zinc-500 dark:text-zinc-400"),
        ],
    )


@component
def _TableFooter(first: int, last: int, total: str, page: int, pages: int, on_page: Callable[[int], None], label: str = ""):
    """Which rows show, and the way to the others."""
    return div(
        className="flex flex-wrap items-center justify-between gap-3 border-t border-zinc-950/[0.06] dark:border-white/10 px-5 py-3",
        children=[
            span(
                f"{first}–{last} of {total}" if last > first else f"{last} of {total}",
                className="text-sm text-zinc-500 dark:text-zinc-400 tabular-nums",
            ),
            # The margin is on a wrapper: a className on Pagination would
            # ship class merging to every app with a Table.
            div(
                className="-my-1",
                children=[
                    Pagination(
                        page,
                        pages,
                        on_change=on_page,
                        label=f"{label} pages" if label else "Table pages",
                    ),
                ],
            ),
        ],
    )


@component
def TableCell(column: dict, row: dict, className: str = ""):
    """What `Table` shows in a cell: the row's value for the column, as text,
    through its `format`, with its `Avatar`, or as a `Badge`, as the column
    says, and "–" if it is missing. A `cell` lambda can show it beside
    elements of its own."""
    value = row[column["key"]]
    text = "–" if value is None else column["format"](value) if column.get("format", None) else str(value)
    return (
        span(text, className=className)
        if value is None or not (column.get("avatar", False) or column.get("badge", None))
        else div(
            className=merge_classes("flex items-center gap-3", className),
            children=[Avatar(text, size="sm"), span(text)],
        )
        if column.get("avatar", False)
        else Badge(text, tone=column["badge"].get(str(value), "slate"), dot=True, className=className)
    )


@component
def ChartCell(column: dict, row: dict, className: str = ""):
    """A small chart in a table's cell, beside the numbers it explains. A
    `DataTable` draws one in each column that has a `"chart"`::

        DataTable("/api/customers", columns=[
            {"key": "sales", "chart": "line", "label": "Last 12 months"},
            {"key": "stock", "chart": "progress"},
        ])

    In a `Table`, put it there with `cell`::

        SALES = {"key": "sales", "chart": "bars", "label": "Sales", "sortable": False}

        Table([NAME, SALES], rows, cell=lambda row, key: ChartCell(SALES, row) if key == "sales" else None)

    `column["chart"]` is one of:

    - `"line"`, for a trend: the row's value is a list of numbers;
    - `"bars"`, for amounts, one bar each, up from zero or down for a
      negative one: a list of numbers too, up to about 40;
    - `"progress"`, for one number out of 100, with its percentage beside it.

    The column can also have:

    - `"max"`: the value at the top of a line or bars, or at the end of the
      progress, `"max": 1` for a share. Without it, progress goes to 100, and
      each row's line or bars to its own highest: compare their shapes, and
      read the size from a number beside them;
    - `"points"`: what each value in the list is, `["Jan", "Feb", "Mar"]`, for
      the tooltip;
    - `"format"`: a function that gives the text to show for each value.

    Lines and bars start from zero, so a steady row looks steady. Hovering or
    tapping one shows the value there. `None` in a list is a gap, and a row
    with no value shows "–". Screen readers hear the first and last values,
    the highest and the lowest."""
    value = row[column["key"]]
    chart = column.get("chart", "")
    listed = isinstance(value, list)
    there = listed and any(number is not None for number in value)
    return (
        _CellProgress(value, column.get("max") or 100, column, className)
        if chart == "progress" and isinstance(value, (int, float))
        else _CellTrend(value, chart == "bars", column, className)
        if there and (chart == "line" or chart == "bars")
        # A list with nothing in it is a missing value.
        else TableCell(column, {column["key"]: None} if listed and not there else row, className=className)
    )


def _cell_said(column: dict, value) -> str:
    """One value as the chart's tooltip says it."""
    return "–" if value is None else column["format"](value) if column.get("format") else str(value)


@component
def _CellProgress(value: float, most: float, column: dict, className: str = ""):
    return div(
        className=merge_classes("flex items-center gap-2.5", className),
        children=[
            div(
                aria_hidden="true",
                className="h-2 w-16 shrink-0 overflow-hidden rounded-full bg-zinc-950/[0.08] dark:bg-white/[0.12] sm:w-23 "
                "forced-colors:border forced-colors:border-[color:CanvasText]",
                children=[
                    div(
                        style=f"width: {round(min(max(value / most, 0), 1) * 100, 1)}%",
                        className="h-full rounded-full bg-accent forced-colors:bg-[CanvasText]",
                    )
                ],
            ),
            span(
                column["format"](value) if column.get("format") else f"{round(value / most * 100)}%",
                className="tabular-nums",
            ),
        ],
    )


def _cell_path(places: list, zero: float, filled: bool) -> str:
    """The line through `places`, each `[x, y]` or `None` for a gap, or the
    area between that line and `zero`."""
    parts = []
    for i, place in enumerate(places):
        if place:
            x, y = place
            starts = i == 0 or not places[i - 1]
            ends = i == len(places) - 1 or not places[i + 1]
            # h0: a value between two gaps is a dot.
            parts.append((f"M{x},{zero} L{x},{y}" if filled else f"M{x},{y} h0") if starts else f"L{x},{y}")
            if filled and ends:
                parts.append(f"L{x},{zero} Z")
    return " ".join(parts)


@component
def _CellTrend(values: list, bars: bool, column: dict, className: str = ""):
    active, set_active = state(-1)
    count = len(values)
    there = [value for value in values if value is not None]
    names = column.get("points") or []
    low = min(0, min(there))
    # Nothing but zeros is a flat line at the bottom.
    high = max(0, max(there), column.get("max") or 0) or (0 if low else 1)
    # Room for the line's own thickness and its dots.
    edge = 0 if bars else 4
    room = (_CELL_CHART_HEIGHT - 2 * edge) / (high - low)
    zero = round(edge + high * room, 1)
    places = [None if value is None else [round((i + 0.5) / count * 100, 2), round(edge + (high - value) * room, 1)] for i, value in enumerate(values)]
    last = max([i for i, value in enumerate(values) if value is not None])
    first_said, last_said = _cell_said(column, there[0]), _cell_said(column, there[-1])
    return div(
        role="img",
        aria_label=f"From {first_said} to {last_said}, highest {_cell_said(column, max(there))}, lowest {_cell_said(column, min(there))}"
        if len(there) > 1
        else first_said,
        style=f"height: {_CELL_CHART_HEIGHT}px",
        # Out of the text's line height, so the row stays as tall as one with an Avatar.
        className=merge_classes("relative -my-1 flex w-20 outline-none sm:w-33", className),
        # Not on_mouseleave: phones send one right after a tap, and the value
        # would only flash. A tap gives the chart focus, and one elsewhere takes it.
        tabindex="-1",
        on_pointerleave=lambda: set_active(-1),
        on_focusout=lambda: set_active(-1),
        children=[
            svg(
                aria_hidden="true",
                view_box=f"0 0 100 {_CELL_CHART_HEIGHT}",
                preserve_aspect_ratio="none",
                className="absolute inset-0 size-full overflow-visible",
                children=[
                    path(d=_cell_path(places, zero, True), className="fill-accent opacity-10 forced-colors:hidden"),
                    path(
                        d=_cell_path(places, zero, False),
                        fill="none",
                        stroke_width="2",
                        stroke_linejoin="round",
                        stroke_linecap="round",
                        vector_effect="non-scaling-stroke",
                        className="stroke-accent forced-colors:stroke-[CanvasText]",
                    ),
                ],
            )
            if not bars
            else None,
            [
                div(
                    key=str(i),
                    className="relative flex-1",
                    on_mouseenter=lambda: set_active(i),
                    on_click=lambda: set_active(i),
                    children=[
                        div(
                            # A pixel at least, so zero isn't a gap.
                            style=f"top: {round(zero - max(value * room, 1) if value >= 0 else zero, 1)}px; height: {round(max(abs(value) * room, 1), 1)}px",
                            className="absolute inset-x-0 forced-colors:bg-[CanvasText] "
                            + ("mr-px " if count > 24 else "mr-[2px] ")
                            + ("rounded-t-[2px] bg-accent " if value >= 0 else "rounded-b-[2px] bg-[#e5484d] ")
                            + ("opacity-60" if active == i else ""),
                        )
                        if bars and value is not None
                        else None
                    ],
                )
                for i, value in enumerate(values)
            ],
            [
                _CellDot(places[i], key=f"dot {i}")
                for i in ([last] if active == -1 or active == last or not places[active] else [last, active])
            ]
            if not bars
            else None,
            span(
                (f"{names[active]}: " if active < len(names) else "") + _cell_said(column, values[active]),
                aria_hidden="true",
                style=f"left: {(active + 0.5) / count * 100}%; transform: translateX({_cell_shift((active + 0.5) / count)})",
                className="pointer-events-none absolute bottom-full z-10 mb-1 rounded-md bg-zinc-900 px-2 py-1 text-xs font-medium "
                "whitespace-nowrap text-white tabular-nums shadow-md dark:bg-zinc-100 dark:text-zinc-900 forced-colors:border",
            )
            if active >= 0 and active < count
            else None,
        ],
    )


def _cell_shift(at: float) -> str:
    """How far a tooltip moves back from its point, so it stays by the chart:
    a first column's would be cut off at the table's edge."""
    return "-12px" if at < 0.2 else "calc(-100% + 12px)" if at > 0.8 else "-50%"


@component
def _CellDot(place: list):
    return span(
        aria_hidden="true",
        style=f"left: {place[0]}%; top: {place[1]}px",
        className="pointer-events-none absolute size-[7px] -translate-x-1/2 -translate-y-1/2 rounded-full bg-accent "
        "ring-2 ring-white dark:ring-zinc-900 forced-colors:bg-[CanvasText]",
    )


@component
def DataTable(
    url: str,
    columns: list = None,
    label: str = "",
    empty: str = "Nothing here yet",
    striped: bool = False,
    cell: Callable[[dict, str], Element] = None,
    search: bool = False,
    download: bool = False,
    page_size: int = 50,
    headers: dict = None,
    link: bool | str = False,
    hide_columns: bool = False,
    pick: str = "",
    actions: dict = None,
    on_pick: Callable[[list], None] = None,
    on_act: Callable[[list], None] = None,
    className: str = "",
):
    """A table of rows that stay on your server, however many there are: it
    asks for one page at a time, and again when someone sorts or turns the
    page. `url` is a route made with `table_route`::

        # On your server
        from spidder.server import table_route
        table_route(app, "/api/sales", df, columns=["order", "date", "total"])

        # In your app
        DataTable("/api/sales", label="Sales")

    The server says which columns there are, with their labels and types:
    numbers go to the right, a date shows as "24 Dec 2026", a time as it was
    sent ("24 Dec 2026, 18:00", with its offset if it has one), and a
    missing value as "–".

    `columns` changes how some of them look, as a list of `Table`'s column
    dicts. Name only those you change, by their `key`::

        DataTable("/api/sales", columns=[
            {"key": "total", "label": "Total (USD)", "format": lambda value: f"${value:,.2f}"},
            {"key": "status", "badge": {"Paid": "green"}},
        ])

    One the server doesn't send comes last, for `cell` to fill:
    `{"key": "actions", "label": "", "sortable": False}`. `cell`, `label`,
    `empty` and `striped` are as in `Table`.

    `search=True` puts a search box above the rows. It looks in the text
    columns, for the letters in any case, and asks a quarter of a second
    after the last key rather than at every one.

    A column's `"filter"` puts a Filters button there, which opens a panel to
    narrow the rows by it::

        DataTable("/api/sales", columns=[
            {"key": "status", "filter": ["Open", "Paid", None]},
            {"key": "total", "filter": True},
            {"key": "date", "filter": True},
        ])

    A list is the choices to turn on and off: `None` is a missing value, and
    each reads as it does in the table. `True` gives "from" and "to" for
    numbers and dates, both included, and Yes and No for true or false.
    `"chart"` is for a text column with too many values to list, such as a
    customer: only a `DataChart` narrows the rows by it, when someone presses
    a bar.

    A column's `"chart"` draws a small chart in each row, from a list of
    numbers the row holds, such as a customer's sales month by month, or from
    one number out of 100::

        DataTable("/api/customers", columns=[
            {"key": "sales", "chart": "line", "label": "Last 12 months"},
            {"key": "profit", "chart": "bars"},
            {"key": "stock", "chart": "progress"},
        ])

    `ChartCell` says what else such a column can have. A column of lists
    can't be sorted: put a number beside it to sort by.

    A route with `totals=["price"]` has a row of totals under the others: the
    sums over every row that matches the search and the filters, not only the
    page, each with its column's `format`.

    `hide_columns=True` puts a Columns button there, for people to show only
    the columns they need. A column's `"hidden"` starts it hidden::

        DataTable("/api/sales", hide_columns=True, columns=[
            {"key": "email", "hidden": True},
        ])

    Without the button such a column never shows, but `cell` still has its
    value. The search skips hidden columns, and the downloaded file leaves
    them out. A filter on one goes on. The rows still have the values, so for
    what someone must not see, leave the column out of `table_route`.

    `link=True` keeps what is showing in the page's link: the sorting, the
    search, the filters, the hidden columns and the page. A refresh and the
    Back button return to it, and someone who opens a copied link sees the
    same::

        DataTable("/api/orders", search=True, link=True)
        # /orders?search=kite&status=Open,Late&total=500..&sort=total&dir=desc&page=2

    Anything else in the link stays. When the page has two such tables, or
    keeps a word of its own there that is also a column's, give the table a
    name to write in front of its words: `link="orders"` gives
    `orders.sort=total`. The link has the words someone searches for, and the
    browser's history keeps them. It doesn't have the rows: the server
    decides who sees those, as before.

    With `link=True`, a `DataChart` of the same `url` goes with the table:
    pressing a bar shows its rows, and the bars follow the search and the
    filters.

    `pick` puts a box to tick in each row, and `actions` the buttons for the
    picked rows, each with the address it calls::

        DataTable("/api/orders", pick="order", actions={
            "Mark as paid": "/api/orders/paid",
            "Delete": {"url": "/api/orders/delete", "confirm": "Delete these orders?"},
        })

        # On your server
        @app.post("/api/orders/paid")
        def paid(picked: list[str]): ...

    `pick` is the column that tells the rows apart, and the button sends its
    values as a list. Then the rows load again, so give `table_route` a
    function for data that changes. The table says what was done, or what
    your route answers, if that is a text: "2 sent, 1 has no email". If it
    goes wrong it says why, and the rows stay picked. `confirm` asks before
    it sends. Picked rows stay picked on the other pages and through a search
    or a filter, and the table says how many aren't on the page. Another
    `url` starts with none. `on_pick` is given the list each time someone
    picks, to use it yourself, and `on_act` the rows a button was for, once it
    has worked, to load whatever else on the page shows them.

    `download=True` puts a Download button there: every row that matches the
    search and the filters, in the order showing, as a CSV that opens in
    Excel. The server says how many rows that is at most (`table_route`'s
    `download=`), and when there are more, so does the button, before anyone
    clicks it.

    The rows stay while the next ones load. If they can't, it says why, with
    a button to try again; without sign-in (401) or access (403), it says
    that instead. `headers` are sent with each request, such as a sign-in
    token's: `headers={"Authorization": f"Bearer {token}"}`."""
    # What is showing, when it isn't in the link: see _TableShown.
    kept, set_kept = state({})
    return (
        _TableInLink(
            "" if link is True else f"{link}.",
            url=url,
            columns=columns,
            label=label,
            empty=empty,
            striped=striped,
            cell=cell,
            search=search,
            download=download,
            page_size=page_size,
            headers=headers,
            hide_columns=hide_columns,
            pick=pick,
            actions=actions,
            on_pick=on_pick,
            on_act=on_act,
            className=className,
        )
        if link
        else _TableShown(
            kept,
            lambda changes, again: set_kept({**kept, **changes}),
            linked=False,
            url=url,
            columns=columns,
            label=label,
            empty=empty,
            striped=striped,
            cell=cell,
            search=search,
            download=download,
            page_size=page_size,
            headers=headers,
            hide_columns=hide_columns,
            pick=pick,
            actions=actions,
            on_pick=on_pick,
            on_act=on_act,
            className=className,
        )
    )


@component
def _TableInLink(
    prefix: str,
    url: str,
    columns: list,
    label: str,
    empty: str,
    striped: bool,
    cell: Callable[[dict, str], Element],
    search: bool,
    download: bool,
    page_size: int,
    headers: dict,
    hide_columns: bool,
    pick: str,
    actions: dict,
    on_pick: Callable[[list], None],
    on_act: Callable[[list], None],
    className: str = "",
):
    """The table with what is showing in the page's address. On its own,
    since an app that reads its address handles its own links: a table that
    doesn't need that leaves them to the browser."""
    _, query = location()

    def show(changes: dict, again: bool):
        to = _link_with(query, {prefix + name: changes[name] for name in changes})
        if again:
            navigate(to, replace=True, scroll=False)
        else:
            navigate(to, scroll=False)

    return _TableShown(
        {name[len(prefix) :]: query[name] for name in query if name.startswith(prefix)},
        show,
        linked=True,
        url=url,
        columns=columns,
        label=label,
        empty=empty,
        striped=striped,
        cell=cell,
        search=search,
        download=download,
        page_size=page_size,
        headers=headers,
        hide_columns=hide_columns,
        pick=pick,
        actions=actions,
        on_pick=on_pick,
        on_act=on_act,
        className=className,
    )


@component
def _TableShown(
    showing: dict,
    on_show: Callable[[dict, bool], None],
    linked: bool,
    url: str,
    columns: list,
    label: str,
    empty: str,
    striped: bool,
    cell: Callable[[dict, str], Element],
    search: bool,
    download: bool,
    page_size: int,
    headers: dict,
    hide_columns: bool,
    pick: str,
    actions: dict,
    on_pick: Callable[[list], None],
    on_act: Callable[[list], None],
    className: str = "",
):
    """The table itself. `showing` is what it shows, as a link has it:
    `{"sort": "total", "dir": "desc", "status": "Open,Late", "total": "500..",
    "page": "2"}`. `on_show` is given what changes, with "" for what goes, and
    whether that goes on with the change before it, as more typing does: then
    it is one step for the Back button."""
    sort_by = showing.get("sort", "")
    descending = showing.get("dir", "") == "desc"
    sought = showing.get("search", "")
    filters = _shown_filters(showing, columns or [])
    filtering, set_filtering = state(False)
    opener = unique_id("table-filters")
    # The page is of one address: another starts at its first. In a link, the
    # link says, so that Back returns to the page it left.
    source = f"{url} {page_size}"
    turned_in, set_turned_in = state(source)
    turned = showing.get("page", "")
    page = max(1, int(turned)) if turned.isdecimal() and (linked or turned_in == source) else 1
    route = url + ("&" if "?" in url else "?")
    # Names as a link has them: what it says, or else what starts hidden.
    starts = [_choice_text(column["key"]) for column in columns or [] if column.get("hidden")]
    said = showing.get("hide", "") if hide_columns else ""
    hidden = [] if said == "none" else said.split(",") if said else starts
    without = f"&hide={quote(','.join(hidden), safe='')}" if hidden else ""
    choosing, set_choosing = state(False)
    chooser = unique_id("table-columns")
    view = (f"&sort={quote(sort_by, safe='')}&dir={'desc' if descending else 'asc'}" if sort_by else "") + (
        f"&search={quote(sought, safe='')}{without}" if sought else ""
    ) + (f"&filters={quote(dumps(filters, ensure_ascii=False), safe='')}" if filters else "")
    by = f"&pick={quote(pick, safe='')}" if pick else ""
    answer, loading, error, reload = fetch(f"{route}size={page_size}{view}&page={page}{by}", headers=headers)

    own = {column["key"]: column for column in columns or []}
    # One that a chart picks has nothing to choose here.
    narrows = any(column.get("filter") and column["filter"] != "chart" for column in columns or [])
    sent = [column["key"] for column in answer["columns"]] if answer else []
    every = [
        {**column, **_sent_as(column["type"]), **({"align": "left"} if own.get(column["key"], {}).get("chart") else {}), **own.get(column["key"], {})}
        for column in answer["columns"]
    ] + [column for column in columns or [] if column["key"] not in sent] if answer else []
    by_key = {column["key"]: column for column in every}
    # A link can say to hide them all: then none is.
    shown = [column for column in every if _choice_text(column["key"]) not in hidden] or every
    # A column of buttons has no name to count, or to press.
    named = len([column for column in every if column["label"]])
    seen = len([column for column in shown if column["label"]])
    filterable = [column for column in every if column.get("filter") and column["filter"] != "chart" and column["key"] in sent]
    # The first row's number; the server's page, which past the end is the last.
    first = (answer["page"] - 1) * answer["size"] + 1 if answer else 1
    total = answer["total"] if answer else 0
    nothing = f"No matches for “{sought}”" if sought else "No matches" if filters else empty
    refused = _table_refused(error)
    # A route with no download doesn't say how many rows one gives.
    most = answer.get("download", 0) if answer and download else 0

    # The picked rows, by their value in the `pick` column, in the order they
    # were picked. Like the page, they are of one address. `all` is the search
    # and filters whose every row was picked.
    picks, set_picks = state({"url": url, "keys": [], "all": None})
    picked = picks["keys"] if picks["url"] == url else []
    is_picked = set(picked)
    here = [row[pick] for row in answer["rows"]] if answer and pick else []
    picked_here = len([key for key in here if key in is_picked])
    whole = picked_here > 0 and picked_here == len(here)
    narrowed = f"{sought}{without if sought else ''} {dumps(filters)}" if sought or filters else ""
    # The first few that match, when there are more than the server gives.
    at_once = min(total, answer.get("pick_all", 0)) if answer else 0

    unfiltered = {_link_name(column["key"]): "" for column in columns or [] if column.get("filter")}

    def show(changes: dict, typing: bool):
        # Any other change starts at the first page again.
        set_turned_in(source)
        on_show({"page": "", **changes}, typing and all(changes[name] and showing.get(name) for name in changes))

    def sort(key: str):
        again = sort_by == key
        stop = again and descending
        show({"sort": "" if stop else key, "dir": "desc" if again and not stop else ""}, False)

    def told(names: list, text: str) -> str:
        """What the link says is hidden: nothing, for what starts hidden. But
        a search skips those columns, so with one it says them too, for a
        DataChart that reads it."""
        return "" if set(names) == set(starts) and not (text and starts) else ",".join(names) or "none"

    def seek(text: str):
        show({"search": text, **({"hide": told(hidden, text)} if starts else {})}, True)

    def hide(keys: list):
        names = [_choice_text(key) for key in keys]
        again = set(names) != set(starts) and set(hidden) != set(starts)
        if sought:
            # Other rows can match now.
            show({"hide": told(names, sought)}, again)
        else:
            on_show({"hide": told(names, "")}, again)

    def show_all():
        hide([])
        # The button that did this goes, as nothing is hidden.
        focus(chooser)

    def clear():
        show(unfiltered, False)
        # The button that did this goes, with the filters.
        focus(opener)

    def start_over():
        show({"sort": "", "dir": "", "search": "", **({"hide": told(hidden, "")} if starts else {}), **unfiltered}, False)

    def choose(keys: list, every: str = None):
        set_picks({"url": url, "keys": keys, "all": every})
        if on_pick:
            on_pick(keys)

    def choose_page():
        if whole:
            gone = set(here)
            choose([key for key in picked if key not in gone])
        else:
            choose(picked + [key for key in here if key not in is_picked])

    def choose_all(keys: list):
        choose(picked + [key for key in keys if key not in is_picked], narrowed)

    def acted(sent: list):
        # What was picked since stays.
        gone = set(sent)
        choose([key for key in picked if key not in gone])
        reload()
        if on_act:
            on_act(sent)

    return div(
        aria_busy="true" if loading else "false",
        # clip, not hidden: the bar for the picked rows stays in sight.
        className=merge_classes("relative overflow-clip rounded-2xl " + SURFACE, className),
        children=[
            # What a screen reader hears as rows come and go.
            p(
                "Loading"
                if loading
                else ""
                if error or not answer
                else f"Showing {first:,}–{first + len(answer['rows']) - 1:,} of {total:,}"
                if total
                else nothing,
                role="status",
                className="sr-only",
            ),
            div(
                className="flex flex-wrap items-center gap-3 border-b border-zinc-950/[0.06] dark:border-white/10 p-3",
                children=[
                    _TableSearch(f"Search {label}" if label else "Search", sought, seek) if search else None,
                    Button(
                        f"Filters ({len(filters)})" if filters else "Filters",
                        on_click=lambda: set_filtering(not filtering),
                        variant="secondary",
                        end_icon="chevron-up" if filtering else "chevron-down",
                        expanded=filtering,
                        disabled=not filterable,
                        id=opener,
                    )
                    if narrows
                    else None,
                    Button(
                        f"Columns ({seen} of {named})" if seen < named else "Columns",
                        on_click=lambda: set_choosing(not choosing),
                        variant="secondary",
                        end_icon="chevron-up" if choosing else "chevron-down",
                        expanded=choosing,
                        disabled=not answer,
                        id=chooser,
                    )
                    if hide_columns
                    else None,
                    _TableDownload(f"{route}format=csv{view}{'' if sought else without}", headers, most, total, loading) if most else None,
                ],
            )
            if (search or narrows or hide_columns or most) and not refused
            else None,
            div(
                # Hidden, not gone: what is typed in its boxes stays.
                hidden=not filtering,
                className="border-b border-zinc-950/[0.06] dark:border-white/10 bg-zinc-50/70 dark:bg-white/[0.02] p-4",
                children=[
                    div(
                        className="flex flex-wrap items-end gap-x-8 gap-y-5",
                        children=[
                            _TableFilter(
                                column,
                                filters.get(column["key"]),
                                showing.get(_link_name(column["key"]), ""),
                                lambda text, typing: show({_link_name(column["key"]): text}, typing),
                                key=column["key"],
                            )
                            for column in filterable
                        ],
                    ),
                    div(className="-ml-3 mt-4", children=[Button("Clear filters", on_click=clear, variant="ghost", size="sm")])
                    if filters
                    else None,
                ],
            )
            if filterable and not refused
            else None,
            _TableColumns(every, [column["key"] for column in shown], hide, show_all) if choosing and answer and not refused else None,
            div(
                className="p-4",
                children=[
                    Alert(refused, tone="warning")
                    if refused
                    else Alert(
                        "The rows didn't load",
                        tone="error",
                        children=div(
                            className="flex flex-col items-start gap-3",
                            children=[
                                p(error),
                                div(
                                    className="flex flex-wrap gap-2",
                                    children=[
                                        Button("Try again", on_click=reload, variant="secondary", size="sm"),
                                        # A link that someone changed can ask for a column that isn't there.
                                        Button("Start over", on_click=start_over, variant="ghost", size="sm") if linked and (view or page > 1) else None,
                                    ],
                                ),
                            ],
                        ),
                    )
                ],
            )
            if error
            else None,
            div(
                # relative: see Table. The dimming waits, so a quick answer doesn't flicker.
                className="relative overflow-x-auto transition-opacity motion-reduce:transition-none "
                + ("opacity-50 delay-200" if loading else ""),
                children=[
                    table(
                        aria_label=label or None,
                        className=TABLE,
                        children=[
                            thead(
                                className=TABLE_HEAD,
                                children=[
                                    tr(
                                        children=[
                                            th(
                                                _PickBox("Pick every row on this page", whole, picked_here > 0 and not whole, choose_page, not here),
                                                scope="col",
                                                className=_PICK_CELL,
                                            )
                                            if pick
                                            else None,
                                            [
                                                _TableHeader(
                                                    column,
                                                    ("descending" if descending else "ascending") if column["key"] == sort_by else "",
                                                    sort,
                                                    key=column["key"],
                                                )
                                                for column in shown
                                            ],
                                        ]
                                    )
                                ],
                            ),
                            tbody(
                                className=TABLE_BODY,
                                children=[
                                    tr(
                                        className="bg-accent/[0.07] transition-colors hover:bg-accent/[0.11] dark:bg-accent/[0.16] dark:hover:bg-accent/[0.22] "
                                        if pick and row[pick] in is_picked
                                        else TABLE_ROW + (TABLE_STRIPE if striped else ""),
                                        children=[
                                            td(
                                                _PickBox(
                                                    f"Pick {row[pick]}",
                                                    row[pick] in is_picked,
                                                    False,
                                                    lambda: choose(
                                                        [key for key in picked if key != row[pick]]
                                                        if row[pick] in is_picked
                                                        else picked + [row[pick]]
                                                    ),
                                                ),
                                                className=_PICK_CELL,
                                            )
                                            if pick
                                            else None,
                                            [
                                                _TableData(
                                                    column,
                                                    row,
                                                    column["key"] == shown[0]["key"],
                                                    # A column with no chart gets the table's own cell from ChartCell.
                                                    lambda row, key: cell(row, key) or ChartCell(by_key[key], row) if cell else ChartCell(by_key[key], row),
                                                    key=column["key"],
                                                )
                                                for column in shown
                                            ],
                                        ],
                                    )
                                    for row in answer["rows"]
                                ],
                            ),
                            _TableTotals(shown, answer["totals"], 2 if pick else 1)
                            if total and any(column["key"] in answer.get("totals", {}) for column in shown)
                            else None,
                        ],
                    ),
                    _TableEmpty(nothing) if not total else None,
                ],
            )
            if answer and not refused
            else div(
                className="flex justify-center py-14",
                aria_hidden="true",
                children=[Spinner("Loading")],
            )
            if loading
            else None,
            _TableFooter(
                first,
                first + len(answer["rows"]) - 1,
                f"{total:,}",
                page if loading else answer["page"],
                (total + answer["size"] - 1) // answer["size"],
                lambda number: show({"page": str(number) if number > 1 else ""}, False),
                label,
            )
            if answer and not refused and total > answer["size"]
            else None,
            _PickBar(
                picked,
                len(picked) - picked_here,
                # Offered once the page is picked, if there are more.
                at_once if whole and not loading and at_once > len(here) and picks["all"] != narrowed else 0,
                (f"Pick the first {at_once:,}" if at_once < total else f"Pick all {total:,}") + (" that match" if narrowed else ""),
                f"{route}format=keys{view}{by}",
                headers,
                actions or {},
                choose_all,
                lambda: choose([]),
                acted,
            )
            if pick and not refused
            else None,
        ],
    )


@component
def _PickBox(name: str, on: bool, some: bool, on_click: Callable[[], None], disabled: bool = False):
    """A row's box, or the one above them: ticked, empty, or with a dash when
    some of the page's rows are picked."""
    return button(
        type="button",
        role="checkbox",
        aria_checked="mixed" if some else "true" if on else "false",
        aria_label=name,
        disabled=disabled,
        on_click=on_click,
        className="group -my-2.5 flex size-11 cursor-pointer items-center justify-center rounded-xl disabled:cursor-default disabled:opacity-50 " + ACCENT_RING,
        children=[
            span(
                className="flex size-[18px] items-center justify-center rounded-[6px] transition duration-150 motion-reduce:transition-none "
                "forced-colors:border forced-colors:border-[color:CanvasText] " + (BOX_ON if on or some else BOX_OFF + "group-hover:ring-accent/40"),
                children=[Icon("check", size="sm") if on else span(className="h-0.5 w-2.5 rounded-full bg-current") if some else None],
            )
        ],
    )


@component
def _PickBar(
    picked: list,
    away: int,
    more: int,
    more_text: str,
    url: str,
    headers: dict,
    actions: dict,
    on_all: Callable[[list], None],
    on_clear: Callable[[], None],
    on_done: Callable[[list], None],
):
    """How many rows are picked, and what to do with them. It comes in under
    the rows, so that none of them moves away from the pointer, and stays in
    sight in a table longer than the screen."""
    said, set_said = state("")
    # The button that is asking "Are you sure?", and of which rows: picking
    # others takes the question back.
    question, set_question = state({"name": "", "of": []})
    asking = question["name"] if question["of"] == picked else ""
    spot = unique_id("table-picked")
    count = f"{len(picked):,} picked"

    def clear():
        on_clear()
        # This button goes, with the bar.
        focus(spot)

    def ask(name: str):
        set_question({"name": name, "of": picked})
        set_said("")

    def done(sent: list, text: str):
        on_done(sent)
        set_said(text)

    return div(
        className="sticky bottom-0",
        children=[
            # What a screen reader hears, always there to be heard.
            p(said or (count if picked else ""), id=spot, role="status", tabindex="-1", className="sr-only"),
            div(
                # Hidden, not gone: a request that is on its way goes on.
                hidden=not picked and not said,
                className="border-t border-zinc-950/[0.06] bg-white dark:border-white/10 dark:bg-zinc-900",
                children=[
                    div(
                        className="flex min-h-14 flex-wrap items-center gap-x-1 gap-y-2 bg-accent/[0.07] py-2.5 pr-3 pl-5 dark:bg-accent/[0.16]",
                        children=[
                            _PickSaid(said, lambda: set_said("")) if said else None,
                            p(
                                className="mr-2 text-sm text-zinc-600 tabular-nums dark:text-zinc-300",
                                aria_hidden="true",
                                children=[
                                    span(count, className="font-semibold text-zinc-950 dark:text-zinc-50"),
                                    f", {away:,} not on this page" if away else "",
                                ],
                            )
                            if picked
                            else None,
                            _PickAll(more_text, url, headers, spot, on_all) if more else None,
                            Button("Clear", on_click=clear, variant="ghost", size="sm") if picked else None,
                            div(
                                hidden=not picked,
                                className="ml-auto flex flex-wrap items-center justify-end gap-2",
                                children=[
                                    _PickAction(
                                        name,
                                        actions[name],
                                        name == list(actions)[0],
                                        picked,
                                        headers,
                                        asking,
                                        ask,
                                        spot,
                                        done,
                                        key=name,
                                    )
                                    for name in actions
                                ],
                            ),
                        ],
                    )
                ],
            ),
        ],
    )


@component
def _PickSaid(text: str, on_over: Callable[[], None]):
    """What a button did, for as long as it takes to read."""
    after(8, lambda: on_over())
    return p(text, aria_hidden="true", className="mr-3 text-sm font-medium text-zinc-950 dark:text-zinc-50")


@component
def _PickAll(text: str, url: str, headers: dict, spot: str, on_keys: Callable[[list], None]):
    """Picks every row that matches. The server says which they are."""
    asked, set_asked = state(False)
    answer, loading, error, reload = fetch(url if asked else None, headers=headers)

    def go():
        if error:
            reload()
        set_asked(True)
        # This button can't keep the focus: it waits for the answer, and goes.
        focus(spot)

    return div(
        className="contents",
        children=[
            Button(text, on_click=go, variant="ghost", size="sm", loading=loading),
            _PickWrong(error) if error else None,
            div(hidden=True, children=[_PickAnswer(lambda: on_keys(answer["keys"]))]) if answer else None,
        ],
    )


@component
def _PickAnswer(on_answer: Callable[[], None]):
    after(0, lambda: on_answer())
    return span()


@component
def _PickWrong(error: str):
    """Why a button didn't work, on a line of its own: in the server's words,
    without the "409 Conflict: " that `post` puts before them."""
    why = error.split(": ", 1)[-1] if error[:1].isdigit() else error
    return p(
        _table_refused(error) or f"That didn't work: {why}",
        role="alert",
        className="order-first basis-full text-right text-sm text-red-700 dark:text-red-400",
    )


@component
def _PickAction(
    name: str,
    action,
    first: bool,
    picked: list,
    headers: dict,
    asking: str,
    on_ask: Callable[[str], None],
    spot: str,
    on_done: Callable[[list, str], None],
):
    """A button that sends the picked rows to one of the app's addresses,
    after a question, if it has one."""
    url = action["url"] if isinstance(action, dict) else action
    question = action.get("confirm", "") if isinstance(action, dict) else ""
    sent, set_sent = state([])
    send, sending, error = post(
        url,
        headers=headers,
        then=lambda answer: on_done(
            sent, answer if isinstance(answer, str) and answer else f"{name}: done for {len(sent):,} {'row' if len(sent) == 1 else 'rows'}"
        ),
    )
    opener = unique_id("table-action")

    def go():
        on_ask("")
        set_sent(picked)
        send(picked)
        # As in "Pick all", this button can't keep the focus.
        focus(spot)

    def ask():
        on_ask(name)
        focus(f"{opener}-no")

    def leave():
        on_ask("")
        focus(opener)

    return div(
        # One question at a time, with nothing beside it to press by mistake.
        hidden=asking != "" and asking != name,
        className="contents",
        children=[
            # Until other rows are picked.
            _PickWrong(error) if error and asking != name and sent == picked else None,
            div(
                role="group",
                aria_labelledby=f"{opener}-question",
                on_keydown=lambda key: leave() if key == "Escape" else None,
                className="flex flex-wrap items-center justify-end gap-2",
                children=[
                    span(question, id=f"{opener}-question", className="mr-1 text-sm font-medium text-zinc-950 dark:text-zinc-50"),
                    Button("Cancel", on_click=leave, variant="secondary", size="sm", id=f"{opener}-no"),
                    Button(name, on_click=go, variant="danger", size="sm"),
                ],
            )
            if asking == name
            else Button(
                name,
                on_click=lambda: ask() if question else go(),
                variant="primary" if first and not question else "secondary",
                size="sm",
                loading=sending,
                id=opener,
            ),
        ],
    )


@component
def _TableTotals(columns: list, totals: dict, across: int):
    """The sums the server sent, each under its column."""

    def text(column: dict) -> str:
        value = totals.get(column["key"])
        return "–" if value is None else column["format"](value) if column.get("format") else str(value)

    first = columns[0]
    return tfoot(
        className="border-t border-zinc-950/[0.06] dark:border-white/10 bg-zinc-50/80 dark:bg-zinc-800/40 "
        "font-semibold text-zinc-950 dark:text-zinc-50",
        children=[
            tr(
                children=[
                    th(
                        f"Total {text(first)}" if first["key"] in totals else "Total",
                        scope="row",
                        colspan=across,
                        className="px-5 py-3.5 text-left font-semibold whitespace-nowrap tabular-nums",
                    ),
                    [
                        td(
                            text(column) if column["key"] in totals else "",
                            key=column["key"],
                            className="px-5 py-3.5 whitespace-nowrap tabular-nums "
                            + ("text-right" if column.get("align", "left") == "right" else ""),
                        )
                        for column in columns[1:]
                    ],
                ]
            )
        ],
    )


@component
def _TableSearch(name: str, sought: str, on_search: Callable[[str], None]):
    """The search box, which waits for a pause in the typing: a request that
    is cancelled still costs the server its work."""
    # What is typed and not searched for yet, or None.
    typed, set_typed = state(None)
    now = sought if typed is None else typed

    def search():
        on_search(now)
        set_typed(None)

    return div(
        # It gives way to the buttons beside it, down to 12rem.
        className="min-w-48 max-w-xs flex-1 basis-48",
        children=[
            TextField(now, set_typed, placeholder=name, type="search", icon="search", autocomplete="off"),
            # Each new text starts its own wait, and ends the one before it.
            div(hidden=True, children=[_TableSearchWait(search, key=text) for text in [now] if text != sought]),
        ],
    )


@component
def _TableSearchWait(on_pause: Callable[[], None]):
    after(0.25, lambda: on_pause())
    return span()


@component
def _TableColumns(columns: list, showing: list, on_hide: Callable[[list], None], on_all: Callable[[], None]):
    """A button for each column, on while it shows. `on_hide` is given the
    keys of those that don't. The last one can't be hidden, nor can one
    with no label, such as a column of buttons."""
    named = [column for column in columns if column["label"]]
    last = len([column for column in named if column["key"] in showing]) == 1
    return div(
        role="group",
        aria_label="Columns that show",
        className="flex flex-wrap items-center gap-2 border-b border-zinc-950/[0.06] dark:border-white/10 bg-zinc-50/70 dark:bg-white/[0.02] p-4",
        children=[
            [
                button(
                    Icon("check", size="sm") if column["key"] in showing else None,
                    column["label"],
                    key=column["key"],
                    type="button",
                    aria_pressed="true" if column["key"] in showing else "false",
                    disabled=last and column["key"] in showing,
                    on_click=lambda: on_hide([one["key"] for one in columns if (one["key"] in showing) == (one["key"] == column["key"])]),
                    className="inline-flex items-center gap-1.5 disabled:cursor-default disabled:opacity-60 "
                    + _CHOICE
                    + (_CHOICE_ON if column["key"] in showing else _CHOICE_OFF),
                )
                for column in named
            ],
            Button("Show all", on_click=on_all, variant="ghost", size="sm") if len(showing) < len(columns) else None,
        ],
    )


def _link_name(key: str) -> str:
    """What a column's filter is called in a link, where these five words are
    the table's own."""
    return f"filter.{key}" if key in ["sort", "dir", "search", "page", "hide"] else key


def _link_with(query: dict, written: dict) -> str:
    """The page's link with these words in it. One with "" goes, but a word
    of the page's own stays, even with nothing after its "="."""
    after_it = {**query, **written}
    words = [f"{quote_plus(name)}={quote_plus(after_it[name], safe=',')}" for name in after_it if after_it[name] or name not in written]
    return "?" + "&".join(words)


def _choice_text(choice) -> str:
    """A choice, or a column's name, as a link has it. Commas go between them."""
    return "none" if choice is None else "yes" if choice is True else "no" if choice is False else str(choice).replace(",", "%2C")


def _range_end(text: str):
    """One end of a range: a date as it is written, a number, or None for
    anything else. The server says which its column takes."""
    if len(text) == 10 and text[4] == "-" and text[7] == "-":
        return text
    try:
        value = float(text)
    except ValueError:
        return None
    return value if abs(value) < 1e300 else None


def _shown_filter(choices, text: str):
    """A column's filter, as the server takes it: ["Open"], or {"min": 500.0}.
    What makes no sense is left out, since anyone can change a link."""
    if choices == "chart":
        names = [None if name == "none" else name.replace("%2C", ",") for name in text.split(",") if name]
        # The link has the same word for a missing value and for the text "none".
        return names + ["none"] if None in names else names
    low, high = text.split("..")[:2] if ".." in text else ["", ""]
    if choices is True and ".." in text:
        ends = {"min": _range_end(low), "max": _range_end(high)}
        return {name: ends[name] for name in ends if ends[name] is not None}
    # A chart's bar can be of the missing values, or of one number: from it to it.
    names = text.split(",") + ([low] if low == high else [])
    return [choice for choice in ([True, False, None] if choices is True else choices) if text and _choice_text(choice) in names]


def _shown_filters(showing: dict, columns: list) -> dict:
    found = {
        column["key"]: _shown_filter(column["filter"], showing.get(_link_name(column["key"]), "")) for column in columns if column.get("filter")
    }
    return {key: found[key] for key in found if found[key]}


@component
def _TableFilter(column: dict, value, text: str, on_change: Callable[[str, bool], None]):
    """What narrows the rows by one column: its choices, or a from and a to.
    `text` is the filter as a link has it, and `on_change` is given the new
    one, and whether it was typed."""
    name = column["label"] or column["key"]
    kind = column["type"]
    choices = column["filter"] if column["filter"] is not True else [True, False] if kind == "bool" else []
    ranged = not choices and (kind == "number" or kind == "date" or kind == "datetime")
    group = unique_id("table-filter")
    chosen = value or []
    return div(
        className="min-w-0",
        children=[
            _TableRange(name, kind == "number", text, lambda now: on_change(now, True))
            if ranged
            else div(
                role="group",
                aria_labelledby=group,
                className="flex flex-col gap-1.5",
                children=[
                    span(name, id=group, className="text-sm font-medium text-zinc-800 dark:text-zinc-200"),
                    div(
                        className="flex min-h-10 flex-wrap items-center gap-2",
                        children=[
                            [
                                button(
                                    "No value" if choice is None else column["format"](choice) if column.get("format") else str(choice),
                                    type="button",
                                    aria_pressed="true" if choice in chosen else "false",
                                    on_click=lambda: on_change(",".join([_choice_text(one) for one in choices if (one in chosen) != (one == choice)]), False),
                                    className=_CHOICE + (_CHOICE_ON if choice in chosen else _CHOICE_OFF),
                                )
                                for choice in choices
                            ],
                            p('A text column needs its choices: "filter": ["Open", "Paid"]', className="text-sm text-zinc-500 dark:text-zinc-400")
                            if not choices
                            else None,
                        ],
                    ),
                ],
            )
        ],
    )


@component
def _TableRange(name: str, number: bool, text: str, on_change: Callable[[str], None]):
    """A from and a to, either of which can be empty: "500..", "..20". Both
    wait for a pause in the typing, as the search does."""
    typed, set_typed = state(None)
    now = text if typed is None else typed
    low, high = now.split("..")[:2] if ".." in now else ["", ""]
    kind = "number" if number else "date"
    width = "w-32" if number else "w-38"

    def narrow():
        on_change(now)
        set_typed(None)

    def write(start: str, end: str):
        set_typed(f"{start}..{end}" if start or end else "")

    return div(
        className="flex flex-wrap items-end gap-3",
        children=[
            div(className=width, children=[TextField(low, lambda start: write(start, high), label=f"{name} from", type=kind)]),
            div(className=width, children=[TextField(high, lambda end: write(low, end), label=f"{name} to", type=kind)]),
            div(hidden=True, children=[_TableSearchWait(narrow, key=one) for one in [now] if one != text]),
        ],
    )


@component
def _TableDownload(url: str, headers: dict, most: int, total: int, loading: bool):
    """Saves the rows as a CSV, with the headers the table's rows come with."""
    save, saving, error = download(url, headers=headers)
    return div(
        className="ml-auto flex flex-wrap items-center justify-end gap-3",
        children=[
            span(
                _table_refused(error) or f"The download didn't work: {error}",
                role="alert",
                className="text-sm text-red-700 dark:text-red-400",
            )
            if error
            else None,
            Button(
                f"Download first {most:,} rows" if total > most else "Download",
                on_click=save,
                icon="download",
                variant="secondary",
                loading=saving,
                # Until the new rows say how many there are.
                disabled=loading,
            ),
        ],
    )


def _table_refused(error: str) -> str:
    """What to say when the server won't show someone the rows. `error`
    starts with the answer's status."""
    return (
        ""
        if not error
        else "You need to sign in to see this."
        if error.startswith("401")
        else "You don't have access to this."
        if error.startswith("403")
        else ""
    )


def _sent_as(kind: str) -> dict:
    """How `DataTable` shows a column of this type, unless told otherwise."""
    return (
        {"align": "right"}
        if kind == "number"
        else {"sortable": False}
        if kind == "numbers"
        else {"format": _sent_date}
        if kind == "date" or kind == "datetime"
        else {"format": lambda value: "Yes" if value else "No"}
        if kind == "bool"
        else {}
    )


def _sent_date(value: str) -> str:
    """`"2026-12-24T18:00:31+05:30"` as "24 Dec 2026, 18:00 +05:30". Read from
    the text: JavaScript would move a date to the viewer's zone, and show the
    day before in New York."""
    day = _calendar_short(value[:10])
    if len(value) < 16:
        return day
    # The offset, after the seconds and any part of one.
    offset = value[-6:] if len(value) > 19 and value[-3] == ":" else ""
    return f"{day}, {value[11:16]}" + (" UTC" if offset == "+00:00" else f" {offset}" if offset else "")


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
                            className="flex items-center overflow-hidden border-b border-zinc-950/[0.06] dark:border-white/10 px-4 text-sm text-zinc-700 dark:text-zinc-300",
                            children=[row(entry["item"]) or span(str(entry["item"])) if row else span(str(entry["item"]))],
                        )
                        for entry in built
                    ],
                )
            ],
        )
        if count
        else div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
    )


def _chart_number(value: float, prefix: str = "", suffix: str = "", decimals: Optional[int] = None) -> str:
    """A value as the tooltip and the table show it: $1,234 or 12.5%. With
    `decimals` not given, whole numbers show none and others show two."""
    size = abs(value)
    if decimals is None:
        digits = f"{int(size):,}" if size == int(size) else f"{size:,.2f}"
    elif decimals <= 0:
        digits = f"{size:,.0f}"
    elif decimals == 1:
        digits = f"{size:,.1f}"
    elif decimals == 2:
        digits = f"{size:,.2f}"
    else:
        digits = f"{size:,.3f}"
    return ("-" if value < 0 else "") + prefix + digits + suffix


def _chart_compact(value: float, prefix: str = "", suffix: str = "") -> str:
    """A value as the y axis and a bar's label show it: $150k, 1.2M, 40%."""
    size = abs(value)
    digits = str(int(size)) if size == int(size) else str(round(size, 2))
    for unit, letter in [(1_000_000_000, "B"), (1_000_000, "M"), (1_000, "k")]:
        if size >= unit:
            count = size / unit
            digits = (f"{int(count)}" if count == int(count) else f"{count:.1f}") + letter
            break
    return ("-" if value < 0 else "") + prefix + digits + suffix


def _chart_ticks(low: float, high: float) -> list:
    """About five round values from below `low` to above `high`, a round
    step apart: 0, 50k, 100k, 150k. The first and last are the axis's ends."""
    if high <= low:
        high = low + 1 if low >= 0 else low + abs(low)
        low = min(low, 0)
    rough = (high - low) / 4
    # The step: 1, 2, 2.5 or 5 times a power of ten, the smallest that keeps
    # it to about four steps.
    scale = 1.0
    while scale * 10 <= rough:
        scale *= 10
    while scale > rough:
        scale /= 10
    step = scale * 10
    for times in [1, 2, 2.5, 5]:
        if scale * times >= rough:
            step = scale * times
            break
    first = (low // step) * step
    last = -((-high) // step) * step
    return [round(first + step * n, 9) for n in range(int(round((last - first) / step)) + 1)]


def _chart_shift(at: float) -> str:
    """How far a label is moved back from its point, `at` across the plot
    (0 to 1), so it stays inside: centred in the middle, flush with the point
    near either edge."""
    return "translateX(-6px)" if at < 0.15 else "translateX(calc(-100% + 6px))" if at > 0.85 else "translateX(-50%)"


def _chart_y(value: float, low: float, high: float, height: int) -> float:
    """Where `value` sits, in pixels from the plot's top: `high` at the top,
    `low` at the bottom."""
    return height - (value - low) / (high - low) * height


@component
def _ChartAxis(ticks: list, height: int, prefix: str = "", suffix: str = ""):
    """The y axis: a hairline and a label at each tick."""
    low, high = ticks[0], ticks[-1]
    return div(
        aria_hidden="true",
        style=f"position: absolute; left: 0; right: 0; top: 0; height: {height}px",
        children=[
            div(
                key=str(tick),
                style=f"position: absolute; left: 0; right: 0; top: {round(_chart_y(tick, low, high, height), 1)}px",
                children=[
                    div(
                        style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: 0; height: 1px",
                        className="bg-zinc-950/[0.06] dark:bg-white/[0.07] forced-colors:bg-[GrayText]",
                    ),
                    span(
                        _chart_compact(tick, prefix, suffix),
                        style=f"position: absolute; left: 0; width: {_CHART_GUTTER - 8}px; top: -0.6em; text-align: right",
                        className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400 tabular-nums",
                    ),
                ],
            )
            for tick in ticks
        ],
    )


@component
def _ChartXLabels(labels: list, height: int, every: int, fit: bool = False):
    """The x axis's labels, under the plot: every `every`-th one back from the
    last, so they don't crowd, and half of those in a narrow chart, unless
    `fit` keeps them all, wrapping a long one onto a second line. Each stays
    inside the plot, and no wider than its own place, cut short with an
    ellipsis unless it's kept."""
    count = len(labels)
    shown = (count + every - 1) // every
    return div(
        aria_hidden="true",
        style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: {height + 8}px; height: 16px",
        children=[
            span(
                labels[i],
                key=str(i),
                style=f"position: absolute; left: {(i + 0.5) * 100 / count}%; top: 0; "
                + (
                    # Kept: a name wraps onto a second line, centred under its bar, rather than being cut.
                    f"width: max-content; max-width: calc({round(every * 100 / count, 3)}% - 4px); white-space: normal; text-align: center; line-height: 1.2; "
                    + f"transform: {'translateX(-50%)' if count <= 6 else _chart_shift((i + 0.5) / count)}"
                    if fit
                    else f"white-space: nowrap; transform: {_chart_shift((i + 0.5) / count)}; "
                    + f"max-width: calc({round(every * 100 / count, 3)}% - 4px); overflow: hidden; text-overflow: ellipsis"
                ),
                # Every other label hides in a narrow chart, so they don't run into each other: under
                # 28rem when there are more than four, and under 20rem when there are more than two.
                className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400"
                + (
                    (" @max-md:hidden" if shown > 4 else " @max-xs:hidden" if shown > 2 else "")
                    if ((count - 1 - i) // every) % 2 == 1 and not fit
                    else ""
                ),
            )
            for i in range(count)
            # Counted back from the last point, so the latest one is always named.
            if (count - 1 - i) % every == 0
        ],
    )


@component
def _ChartHeader(names: list, showing_table: bool, on_toggle: Callable[[], None], fills: list = None, toggle: str = "", clearable: bool = False, on_clear: Callable[[], None] = None, title: str = ""):
    """A legend, for two series or more, and the button that swaps the chart
    for a table of its numbers. `toggle` is that button's id. A chart with
    something picked is `clearable`: it gets a Clear button too."""
    return div(
        # Under a title, the highest bar's value needs some room.
        className="flex min-h-7 items-center justify-between gap-3" + (" mb-2" if title else ""),
        children=[
            span(title, className="min-w-0 text-sm font-semibold text-zinc-900 dark:text-zinc-100") if title else None,
            div(
                className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-zinc-600 dark:text-zinc-400",
                children=[
                    span(
                        key=name,
                        className="inline-flex items-center gap-1.5",
                        children=[
                            span(aria_hidden="true", className="size-2.5 rounded-[3px] " + (fills[i] if fills else _CHART_FILLS[i])),
                            span(name),
                        ],
                    )
                    for i, name in enumerate(names)
                    if len(names) > 1
                ],
            ),
            # In a div of its own: a className for the button would bring merge_classes to every app with a chart.
            div(className="ml-auto", children=[Button("Clear", variant="ghost", size="sm", on_click=on_clear)]) if clearable else None,
            # Its label says what it shows next, so it needs no pressed state.
            Button("Chart" if showing_table else "Table", variant="ghost", size="sm", on_click=on_toggle, id=toggle),
        ],
    )


@component
def _ChartTable(rows: list, x: str, keys: list, names: list, label: str, prefix: str = "", suffix: str = "", decimals: Optional[int] = None):
    """The chart's numbers as a table: one row per point, one column per series."""
    return Table(
        [{"key": "_x", "label": x.replace("_", " ").capitalize(), "sortable": False}]
        + [{"key": f"_{i}", "label": name, "align": "right", "sortable": False} for i, name in enumerate(names)],
        [
            {
                name: value
                for name, value in [("_x", str(row[x]))]
                + [(f"_{i}", _chart_number(row[key], prefix, suffix, decimals)) for i, key in enumerate(keys)]
            }
            for row in rows
        ],
        label=label,
    )


def _chart_said(row: dict, x: str, keys: list, names: list, prefix: str = "", suffix: str = "", decimals: Optional[int] = None) -> str:
    """One point in words, for the tooltip's screen-reader twin: "Dec 5: This
    period $5,120, The 30 days before $3,730"."""
    values = [_chart_number(row[key], prefix, suffix, decimals) for key in keys]
    if len(keys) == 1:
        return f"{row[x]}: {values[0]}"
    return f"{row[x]}: " + ", ".join([f"{name} {value}" for name, value in zip(names, values)])


def _chart_move(key: str, active: int, count: int) -> int:
    """Where the arrow keys, Home and End take the active point."""
    if key == "ArrowRight" or key == "ArrowDown":
        return min(active + 1, count - 1)
    if key == "ArrowLeft" or key == "ArrowUp":
        return max(active - 1, 0) if active >= 0 else count - 1
    if key == "Home":
        return 0
    if key == "End":
        return count - 1
    return active


@component
def _ChartTooltip(
    row: dict,
    x: str,
    keys: list,
    names: list,
    at: float,
    top: float,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    fills: list = None,
    total: str = "",
):
    """The values of the point under the pointer or the focus, beside it: on
    its right, or on its left in the plot's right half. A stack adds its
    `total`."""
    side = f"left: calc({at}% + 14px)" if at < 60 else f"right: calc({100 - at}% + 14px)"
    return div(
        aria_hidden="true",
        style=f"position: absolute; {side}; top: {max(top, 0)}px; z-index: 10; pointer-events: none",
        className="min-w-36 rounded-xl px-3 py-2 text-xs " + SURFACE,
        children=[
            div(str(row[x]), className="mb-1 font-semibold text-zinc-900 dark:text-zinc-100"),
        ]
        + [
            div(
                key=key,
                className="flex items-center gap-2 text-zinc-600 dark:text-zinc-400",
                children=[
                    span(aria_hidden="true", className="size-2 shrink-0 rounded-[2px] " + (fills[i] if fills else _CHART_FILLS[i])),
                    span(names[i], className="mr-3") if len(keys) > 1 else None,
                    # A value already in words (a share, "45%") shows as it is.
                    span(
                        row[key] if isinstance(row[key], str) else _chart_number(row[key], prefix, suffix, decimals),
                        className="ml-auto font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums",
                    ),
                ],
            )
            for i, key in enumerate(keys)
        ]
        + [
            div(
                className="mt-1 flex items-center gap-2 border-t border-zinc-950/[0.06] dark:border-white/10 pt-1 text-zinc-600 dark:text-zinc-400",
                children=[span("Total", className="mr-3"), span(total, className="ml-auto font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums")],
            )
            if total
            else None
        ],
    )


def _chart_total(row: dict, keys: list, stacked: bool) -> float:
    """What a row's bar measures: its parts added up, in a stack, or else
    its first series."""
    return sum([max(row[key], 0) for key in keys]) if stacked else row[keys[0]]


def _chart_bar(i: int, j: int, row: dict, keys: list, stacked: bool, horizontal: bool, count: int, low: float, high: float, height: int) -> dict:
    """Where the `j`th series of row `i` is drawn, as a style: from zero to
    its value, or in a stack, from the parts under it to its own end, a gap
    of 2 pixels after them. Its end away from zero is rounded."""
    value = max(row[keys[j]], 0) if stacked else row[keys[j]]
    start = sum([max(row[key], 0) for key in keys[:j]]) if stacked else 0
    end = start + value
    near = (min(start, end) - low) / (high - low)
    far = (max(start, end) - low) / (high - low)
    covered = stacked and sum([max(row[key], 0) for key in keys[j + 1 :]]) > 0
    gap = 2 if stacked and start > 0 else 0
    group = 1 if stacked else len(keys)
    if horizontal:
        thick = _CHART_ACROSS if group == 1 else _CHART_ACROSS_GROUPED
        radius = "0" if covered else ("0 4px 4px 0" if value >= 0 else "4px 0 0 4px")
        return {
            "key": f"{i}-{j}",
            "row": i,
            "series": j,
            "style": f"position: absolute; left: calc({round(near * 100, 3)}% + {gap}px); width: max(calc({round((far - near) * 100, 3)}% - {gap}px), {0 if value == 0 else 1}px); "
            + f"top: {0 if group == 1 else j * (thick + 2)}px; height: {thick}px; border-radius: {radius}",
        }
    width = f"min(24px, {round(60 / (count * group), 3)}%)"
    place = (
        f"left: {round((i + 0.5) * 100 / count, 3)}%; width: {width}; transform: translateX(-50%)"
        if group == 1
        else f"left: calc({round((i + 0.5) * 100 / count, 3)}% + {j - group / 2} * ({width} + 2px)); width: {width}"
    )
    radius = "0" if covered else ("4px 4px 0 0" if value >= 0 else "0 0 4px 4px")
    size = (far - near) * height - gap
    return {
        "key": f"{i}-{j}",
        "row": i,
        "series": j,
        "style": f"position: absolute; {place}; top: {round(height - far * height, 2)}px; "
        + f"height: {round(max(size, 0) if stacked else max(size, 1), 2)}px; border-radius: {radius}",
    }


@component
def _ChartPicks(ids: str, said: list, chosen: list, active: int, line: int, on_point: Callable[[int], None], on_press: Callable[[int], None]):
    """A button over each bar, as wide as its column, or over each row of
    `line` pixels when the bars go across. Tab comes to one of them, and the
    arrow keys go on from there."""
    stop = active if active >= 0 else chosen[0] if chosen else 0
    return div(
        children=[
            button(
                key=str(i),
                id=f"{ids}-{i}",
                type="button",
                aria_label=words,
                aria_pressed="true" if i in chosen else "false",
                tabindex="0" if i == stop else "-1",
                on_mouseenter=lambda: on_point(i),
                on_focus=lambda: on_point(i),
                on_click=lambda: on_press(i),
                style="position: absolute; "
                + (f"left: 0; right: 0; top: {i * line}px; height: {line}px" if line else f"left: {i * 100 / len(said)}%; width: {100 / len(said)}%; top: 0; bottom: 0"),
                className="cursor-pointer rounded-sm outline-none focus-visible:outline-2 focus-visible:outline-accent/50",
            )
            for i, words in enumerate(said)
        ],
    )


@component
def BarChart(
    rows: list,
    x: str,
    y,
    names: list = None,
    stacked: bool = False,
    horizontal: bool = False,
    sort: bool = False,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    height: int = 240,
    empty: str = "No data yet",
    className: str = "",
    picked: list = None,
    on_pick: Callable[[list], None] = None,
    title: str = "",
):
    """A bar chart: a bar per row, from zero to `row[y]`, named by `row[x]`::

        BarChart(months, x="month", y="revenue", label="Revenue per month", prefix="$")

    `rows` is a list of dicts, as `Table` takes them. Bars grow from zero, so
    their sizes compare honestly; a negative value goes the other way. The
    highest one shows its value.

    `y` can be a list of keys, for several series:

    - side by side, up to four: the first in the accent, the second in grey
      beside it, as a period before is, then orange and aqua;
    - `stacked=True`, up to six, one on another in each bar, from zero, as
      parts of its whole: blue, orange, aqua, yellow, magenta and green, a
      colour-blind-safe order, with a 2-pixel gap between parts. Values are
      zero or more; a negative one counts as zero. The highest total shows.

    `names` are the series' names, for the legend, the tooltip and the table
    (the keys, if not given); two series or more get a legend.

    `horizontal=True` draws the bars across, a row each, with `row[x]` on its
    left and its value at its right (a stack's total), for ranking items with
    long names. `height` doesn't apply to it: each row is as tall as its bar.
    `sort=True` puts the largest first, by value or by total.

    `prefix` and `suffix` go round every value: `prefix="$"` reads $128,500
    in the tooltip and the table, and $150k on the axis; `suffix="%"` reads
    40%. `decimals` is how many places a value shows; not given, whole
    numbers show none and others two.

    `label` names the chart for screen readers and the table, e.g. "Revenue
    per month". `height` is the plot's height in pixels; the width is the
    container's. With no rows it shows `empty`. `title` is shown above the
    bars, in line with the buttons, and names the chart if `label` doesn't.

    `on_pick` lets people press a bar, to show what is behind it. It is given
    the list of what is picked, by `row[x]`, and `picked` is that list::

        cities, set_cities = state([])

        BarChart(rows, x="city", y="sales", picked=cities, on_pick=set_cities)
        Table(columns, [one for one in orders if one["city"] in cities or not cities])

    The other bars fade. Pressing the picked bar again, or Clear, gives an
    empty list. The bars are then buttons: the arrow keys go from one to the
    next, and Enter or Space presses it.

    Hovering or tapping a bar shows its values. The plot takes the focus,
    and the arrow keys, Home and End move from bar to bar, each said by
    screen readers. The Table button shows the same numbers as a table."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    keys = (y if isinstance(y, list) else [y])[: 6 if stacked else 4]
    titles = names if names else [key.replace("_", " ").capitalize() for key in keys]
    ordered = sorted(rows, key=lambda row: _chart_total(row, keys, stacked), reverse=True) if sort else rows
    count = len(ordered)
    fills = _CHART_PARTS if stacked else _CHART_FILLS
    totals = [_chart_total(row, keys, stacked) for row in ordered]
    values = totals if stacked else [row[key] for row in ordered for key in keys]
    ticks = _chart_ticks(min(0, min(values, default=0)), max(0, max(values, default=0)))
    low, high = ticks[0], ticks[-1]
    pressable = True if on_pick else False
    # The picked bars, by their place. The value on show is the highest one's, of these if there are any.
    chosen = [i for i, row in enumerate(ordered) if row[x] in (picked or [])]
    highest = max(chosen or range(count), key=lambda i: totals[i]) if count else 0
    ids = unique_id("bars")

    def faded(i: int) -> bool:
        return active != i and (i not in chosen if chosen else active >= 0)

    def move(key: str):
        to = _chart_move(key, active, count)
        if to != active:
            set_active(to)
            if pressable:
                focus(f"{ids}-{to}")

    def press(i: int):
        # Where a tap doesn't focus the bar, it still shows its values.
        set_active(i)
        on_pick([] if chosen == [i] else [ordered[i][x]])

    def clear():
        on_pick([])
        # The button that did this goes.
        focus(f"{ids}-table")

    every = 1 if count <= 8 else (count + 5) // 6
    group = 1 if stacked else len(keys)
    marks = [
        _chart_bar(i, j, row, keys, stacked, horizontal, count, low, high, height)
        for i, row in enumerate(ordered)
        for j in range(len(keys))
    ]
    # A bar across: its row's height, and the track its bars sit in.
    track = _CHART_ACROSS if group == 1 else group * _CHART_ACROSS_GROUPED + (group - 1) * 2
    line = track + 14
    noun = "bars" if group == 1 else "groups of bars"
    keys_do = "The arrow keys go from one to the next, and Enter picks it." if pressable else "The arrow keys read each one."
    name = label or title
    named = f"{name}: {count} {noun}. {keys_do}" if name else f"{count} {noun}. {keys_do}"
    summed = stacked and len(keys) > 1
    shown_total = _chart_number(totals[active], prefix, suffix, decimals) if summed and active >= 0 else ""
    # Each bar in words, for screen readers.
    said = [
        _chart_said(row, x, keys, titles, prefix, suffix, decimals) + (f", total {_chart_number(totals[i], prefix, suffix, decimals)}" if summed else "")
        for i, row in enumerate(ordered)
    ]
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader(
                    titles,
                    showing_table,
                    lambda: set_showing_table(not showing_table),
                    fills,
                    f"{ids}-table" if pressable else "",
                    pressable and bool(picked),
                    clear,
                    title,
                ),
                _ChartTable(ordered, x, keys, titles, name, prefix, suffix, decimals)
                if showing_table
                # Bars across: a row each, its name, its bars and its value.
                else div(
                    role="group",
                    aria_label=named,
                    tabindex="-1" if pressable else "0",
                    on_keydown=move,
                    on_focus=lambda: set_active(0) if active < 0 else None,
                    # Not on_mouseleave, here and in the charts below: phones send one right after a
                    # tap, and the value would only flash. A tap gives the plot focus, and one
                    # elsewhere takes it.
                    on_pointerleave=lambda: set_active(-1),
                    on_focusout=lambda: set_active(-1),
                    style="position: relative",
                    className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                    children=[
                        div(
                            key=str(i),
                            aria_hidden="true",
                            on_mouseenter=lambda: set_active(i),
                            on_click=lambda: set_active(i),
                            style=f"display: grid; grid-template-columns: minmax(3rem, min(9rem, 30%)) minmax(0, 1fr) auto; align-items: center; column-gap: 12px; height: {line}px",
                            className="transition-opacity " + ("opacity-45" if not chosen and faded(i) else ""),
                            children=[
                                span(str(row[x]), className="truncate text-sm " + ("text-zinc-500 dark:text-zinc-400" if chosen and faded(i) else "text-zinc-700 dark:text-zinc-300")),
                                div(
                                    style=f"position: relative; height: {track}px",
                                    # What isn't picked stays easy to read: only its bar fades.
                                    className="transition-opacity " + ("opacity-45" if chosen and faded(i) else ""),
                                    children=[
                                        div(key=mark["key"], style=mark["style"], className="forced-colors:bg-[CanvasText] " + fills[mark["series"]])
                                        for mark in marks
                                        if mark["row"] == i
                                    ],
                                ),
                                span(
                                    _chart_number(totals[i], prefix, suffix, decimals),
                                    className="text-right text-sm font-semibold tabular-nums " + ("text-zinc-500 dark:text-zinc-400" if chosen and faded(i) else "text-zinc-900 dark:text-zinc-100"),
                                ),
                            ],
                        )
                        for i, row in enumerate(ordered)
                    ]
                    + [_ChartPicks(ids, said, chosen, active, line, set_active, press) if pressable else None]
                    + [
                        _ChartTooltip(ordered[active], x, keys, titles, 99, active * line + line - 4, prefix, suffix, decimals, fills, shown_total)
                        if active >= 0
                        else None
                    ],
                )
                if horizontal
                # Bars upright: an axis, the bars, and the names under them.
                else div(
                    style=f"position: relative; height: {height + 28}px",
                    children=[
                        _ChartAxis(ticks, height, prefix, suffix),
                        div(
                            role="group",
                            aria_label=named,
                            tabindex="-1" if pressable else "0",
                            on_keydown=move,
                            on_focus=lambda: set_active(0) if active < 0 else None,
                            on_pointerleave=lambda: set_active(-1),
                            on_focusout=lambda: set_active(-1),
                            style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: 0; height: {height}px",
                            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                            children=[
                                div(
                                    key=mark["key"],
                                    aria_hidden="true",
                                    style=mark["style"],
                                    className="transition-opacity forced-colors:bg-[CanvasText] "
                                    + fills[mark["series"]]
                                    + (" opacity-45" if faded(mark["row"]) else ""),
                                )
                                for mark in marks
                            ]
                            + [
                                span(
                                    _chart_compact(totals[highest], prefix, suffix),
                                    aria_hidden="true",
                                    style=(
                                        f"position: absolute; top: {round(_chart_y(totals[highest], low, high, height), 1) - 18}px; white-space: nowrap; "
                                        + (
                                            f"left: {(highest + 0.5) * 100 / count}%; transform: {_chart_shift((highest + 0.5) / count)}"
                                            if group == 1
                                            else f"left: calc({(highest + 0.5) * 100 / count}% - {group / 2} * (min(24px, {round(60 / (count * group), 3)}%) + 2px) + min(12px, {round(30 / (count * group), 3)}%)); transform: {_chart_shift((highest + 0.5) / count)}"
                                        )
                                    ),
                                    className="text-xs font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums",
                                )
                                if totals[highest] > 0 and active < 0
                                else None
                            ]
                            # Where the pointer finds each bar: its whole column, not only the bar.
                            + [
                                div(
                                    key=f"hit-{i}",
                                    aria_hidden="true",
                                    on_mouseenter=lambda: set_active(i),
                                    on_click=lambda: set_active(i),
                                    style=f"position: absolute; left: {i * 100 / count}%; width: {100 / count}%; top: 0; bottom: 0",
                                )
                                for i in range(count)
                                if not pressable
                            ]
                            + [_ChartPicks(ids, said, chosen, active, 0, set_active, press) if pressable else None]
                            + [
                                _ChartTooltip(
                                    ordered[active],
                                    x,
                                    keys,
                                    titles,
                                    (active + 0.5) * 100 / count,
                                    round(_chart_y(max([totals[active]] + [ordered[active][key] for key in keys], default=0), low, high, height), 1) - 12,
                                    prefix,
                                    suffix,
                                    decimals,
                                    fills,
                                    shown_total,
                                )
                                if active >= 0
                                else None
                            ],
                        ),
                        _ChartXLabels([str(row[x]) for row in ordered], height, every),
                    ],
                ),
                # What the tooltip shows, said by screen readers as the arrow keys move. A bar
                # that can be pressed says it itself.
                div(
                    said[active] if active >= 0 and not showing_table and not pressable else "",
                    aria_live="polite",
                    className="sr-only",
                ),
            ],
        )
    )


@component
def _LineView(
    rows: list,
    x: str,
    keys: list,
    titles: list,
    zero: bool,
    area: bool,
    prefix: str,
    suffix: str,
    decimals: Optional[int],
    label: str,
    height: int,
    empty: str,
    className: str,
):
    """What LineChart and AreaChart draw: a line per key, and for an area,
    the accent under its one line down to zero and its latest value."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    count = len(rows)
    values = [row[key] for row in rows for key in keys]
    ticks = _chart_ticks(min(0, min(values, default=0)) if zero else min(values, default=0), max(values, default=0))
    low, high = ticks[0], ticks[-1]
    every = 1 if count <= 8 else (count + 5) // 6
    # Each point's place across the plot, as a share of its width: the
    # middle of its column, so the lines and the hover columns line up.
    across = [(i + 0.5) / count for i in range(count)]
    # Each line as an SVG path, 1000 wide and `height` tall.
    lines = [
        "M" + " L".join([f"{round(across[i] * 1000, 2)},{round(_chart_y(row[key], low, high, height), 2)}" for i, row in enumerate(rows)])
        for key in keys
    ]
    base = round(min(max(_chart_y(0, low, high, height), 0), height), 2)
    last = rows[count - 1][keys[0]] if count else 0
    # An area's latest value goes below its dot when the line comes down to it, so the two don't cross.
    under = count > 1 and rows[count - 2][keys[0]] > last
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader(titles, showing_table, lambda: set_showing_table(not showing_table)),
                _ChartTable(rows, x, keys, titles, label, prefix, suffix, decimals)
                if showing_table
                else div(
                    style=f"position: relative; height: {height + 28}px",
                    children=[
                        _ChartAxis(ticks, height, prefix, suffix),
                        div(
                            role="group",
                            aria_label=f"{label}: {count} points. The arrow keys read each one." if label else f"{count} points. The arrow keys read each one.",
                            tabindex="0",
                            on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                            on_focus=lambda: set_active(0) if active < 0 else None,
                            on_pointerleave=lambda: set_active(-1),
                            on_focusout=lambda: set_active(-1),
                            style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: 0; height: {height}px",
                            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                            children=[
                                # The line down through the active point.
                                div(
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {across[active] * 100}%; top: 0; bottom: 0; width: 1px",
                                    className="bg-zinc-300 dark:bg-zinc-600 forced-colors:bg-[GrayText]",
                                )
                                if active >= 0
                                else None,
                                # The lines, stretched to the plot's width: their
                                # strokes stay 2 pixels however wide it is.
                                svg(
                                    aria_hidden="true",
                                    view_box=f"0 0 1000 {height}",
                                    preserve_aspect_ratio="none",
                                    style="position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible",
                                    children=[
                                        # The area: the accent at a tenth of its strength, under the line to zero.
                                        path(
                                            d=f"{lines[0]} L{round(across[count - 1] * 1000, 2)},{base} L{round(across[0] * 1000, 2)},{base} Z",
                                            fill="currentColor",
                                            fill_opacity="0.1",
                                            className="fill-accent forced-colors:hidden",
                                        )
                                        if area
                                        else None
                                    ]
                                    + [
                                        path(
                                            key=str(s),
                                            d=lines[s],
                                            fill="none",
                                            stroke="currentColor",
                                            stroke_width="2",
                                            stroke_linejoin="round",
                                            stroke_linecap="round",
                                            vector_effect="non-scaling-stroke",
                                            className=_CHART_STROKES[s] + " forced-colors:stroke-[CanvasText]",
                                        )
                                        # The first line last, so it's drawn on top.
                                        for s in reversed(range(len(keys)))
                                    ],
                                ),
                            ]
                            # An area's latest value: a dot at the end of its line, and the value above it.
                            + [
                                div(
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {across[count - 1] * 100}%; top: {round(_chart_y(last, low, high, height), 1)}px; width: 8px; height: 8px; transform: translate(-50%, -50%); border-radius: 9999px",
                                    className="bg-accent ring-2 ring-white dark:ring-zinc-900 forced-colors:bg-[CanvasText]",
                                )
                                if area and active < 0
                                else None,
                                span(
                                    _chart_number(last, prefix, suffix, decimals),
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {across[count - 1] * 100}%; top: {round(_chart_y(last, low, high, height), 1) + (10 if under else -24)}px; transform: {_chart_shift(across[count - 1])}; white-space: nowrap",
                                    className="text-xs font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums",
                                )
                                if area and active < 0
                                else None,
                            ]
                            # A dot on each line at the active point, ringed in white.
                            + [
                                div(
                                    key=f"dot-{key}",
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {across[active] * 100}%; top: {round(_chart_y(rows[active][key], low, high, height), 1)}px; width: 10px; height: 10px; transform: translate(-50%, -50%); border-radius: 9999px",
                                    className=_CHART_FILLS[s] + " ring-2 ring-white dark:ring-zinc-900 forced-colors:bg-[CanvasText]",
                                )
                                for s, key in enumerate(keys)
                                if active >= 0
                            ]
                            # Where the pointer finds each point: its whole column.
                            + [
                                div(
                                    key=f"hit-{i}",
                                    aria_hidden="true",
                                    on_mouseenter=lambda: set_active(i),
                                    on_click=lambda: set_active(i),
                                    style=f"position: absolute; left: {i * 100 / count}%; width: {100 / count}%; top: 0; bottom: 0",
                                )
                                for i in range(count)
                            ]
                            + [
                                _ChartTooltip(rows[active], x, keys, titles, across[active] * 100, 0, prefix, suffix, decimals)
                                if active >= 0
                                else None
                            ],
                        ),
                        _ChartXLabels([str(row[x]) for row in rows], height, every),
                    ],
                ),
                div(
                    _chart_said(rows[active], x, keys, titles, prefix, suffix, decimals) if active >= 0 and not showing_table else "",
                    aria_live="polite",
                    className="sr-only",
                ),
            ],
        )
    )


@component
def LineChart(
    rows: list,
    x: str,
    y,
    names: list = None,
    zero: bool = False,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    height: int = 240,
    empty: str = "No data yet",
    className: str = "",
):
    """A line chart: a point per row at `row[y]`, with `row[x]` along the
    bottom. `y` is a key, or a list of up to four, one line each::

        LineChart(days, x="day", y=["revenue", "before"],
                  names=["This period", "The 30 days before"],
                  label="Revenue per day", prefix="$")

    `rows` is a list of dicts, as `Table` takes them. The first line is drawn
    in the accent, the second in grey behind it, as a period before is, then
    orange and aqua. A line keeps its colour when others come or go. `names`
    are the lines' names, for the legend and the tooltip (the keys, if not
    given); two lines or more get a legend.

    The y axis spans the values, from a round number under the lowest to one
    over the highest; `zero=True` starts it at zero.

    `prefix` and `suffix` go round every value: `prefix="$"` reads $5,120 in
    the tooltip and the table, and $5k on the axis; `suffix="%"` reads 40%.
    `decimals` is how many places a value shows; not given, whole numbers
    show none and others two.

    `label` names the chart for screen readers and the table, e.g. "Revenue
    per day". `height` is the plot's height in pixels; the width is the
    container's. With no rows it shows `empty`.

    Hovering or tapping shows the nearest point's values, with a line down
    through them. The plot takes the focus, and the arrow keys, Home and End
    move from point to point, each said by screen readers. The Table button
    shows the same numbers as a table."""
    keys = (y if isinstance(y, list) else [y])[:4]
    return _LineView(
        rows,
        x,
        keys,
        names if names else [key.replace("_", " ").capitalize() for key in keys],
        zero,
        False,
        prefix,
        suffix,
        decimals,
        label,
        height,
        empty,
        className,
    )


@component
def AreaChart(
    rows: list,
    x: str,
    y: str,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    height: int = 240,
    empty: str = "No data yet",
    className: str = "",
):
    """An area chart: a line through `row[y]` for each row, with `row[x]`
    along the bottom, and the area under it filled down to zero::

        AreaChart(days, x="day", y="revenue", label="Revenue per day", prefix="$")

    `rows` is a list of dicts, as `Table` takes them. The line is in the
    accent, the area under it in the accent at a tenth of its strength, and
    the latest value is labelled at the line's end. The axis starts at zero,
    since the area's size is what it shows: for a trend that shouldn't start
    at zero, or for several series, use `LineChart`.

    `prefix` and `suffix` go round every value: `prefix="$"` reads $4,260 in
    the tooltip and the table, and $4k on the axis; `suffix="%"` reads 40%.
    `decimals` is how many places a value shows; not given, whole numbers
    show none and others two.

    `label` names the chart for screen readers and the table, e.g. "Revenue
    per day". `height` is the plot's height in pixels; the width is the
    container's. With no rows it shows `empty`.

    Hovering or tapping shows the nearest point's value, with a line down
    through it. The plot takes the focus, and the arrow keys, Home and End
    move from point to point, each said by screen readers. The Table button
    shows the same numbers as a table."""
    return _LineView(
        rows,
        x,
        [y],
        [y.replace("_", " ").capitalize()],
        True,
        True,
        prefix,
        suffix,
        decimals,
        label,
        height,
        empty,
        className,
    )


def _chart_percent(change: float) -> str:
    """A change as `Stat` shows it: 3.4%, 20%."""
    size = round(abs(change), 1)
    return (f"{int(size)}" if size == int(size) else f"{size:.1f}") + "%"


@component
def Sparkline(values: list, label: str = "", height: int = 40, className: str = ""):
    """A trend at a glance: a line through `values`, with no axes, and a dot
    at the latest one::

        Sparkline([4400, 4590, 4520, 4670, 5070, 5160, 4260])

    The line is 2 pixels in the accent. It's as wide as its container and
    `height` pixels tall, and stays crisp at any width.

    It's an image to screen readers, named by `label`, e.g. "Revenue this
    week", or by its first and last values if not given: "From 4,400 to
    4,260". A trend whose exact numbers matter belongs in a `LineChart`,
    which has a table of them."""
    count = len(values)
    low, high = min(values, default=0), max(values, default=0)
    if high == low:
        high = low + 1
    # A pixel of room above and below, so the stroke and the dot aren't cut.
    points = [
        (round((i + 0.5) / count * 1000, 2), round(4 + (high - value) / (high - low) * (height - 8), 2))
        for i, value in enumerate(values)
    ]
    return div(
        role="img",
        aria_label=label if label else (f"From {_chart_number(values[0])} to {_chart_number(values[count - 1])}" if count else "No data"),
        style=f"position: relative; width: 100%; height: {height}px",
        className=className,
        children=[
            svg(
                aria_hidden="true",
                view_box=f"0 0 1000 {height}",
                preserve_aspect_ratio="none",
                style="position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible",
                children=[
                    path(
                        d="M" + " L".join([f"{px},{py}" for px, py in points]) if count > 1 else "",
                        fill="none",
                        stroke="currentColor",
                        stroke_width="2",
                        stroke_linejoin="round",
                        stroke_linecap="round",
                        vector_effect="non-scaling-stroke",
                        className="stroke-accent forced-colors:stroke-[CanvasText]",
                    )
                ],
            ),
            div(
                aria_hidden="true",
                style=f"position: absolute; left: {points[count - 1][0] / 10}%; top: {points[count - 1][1]}px; width: 8px; height: 8px; transform: translate(-50%, -50%); border-radius: 9999px",
                className="bg-accent ring-2 ring-white dark:ring-zinc-900 forced-colors:bg-[CanvasText]",
            )
            if count
            else None,
        ],
    )


@component
def Stat(
    label: str,
    value: str,
    change: Optional[float] = None,
    since: str = "",
    trend: list = None,
    good: str = "up",
    className: str = "",
):
    """A number a dashboard leads with: its label, its value, how it changed,
    and its trend::

        Stat("Revenue, last 7 days", "$32,670", change=3.4,
             since="vs the week before", trend=[4400, 4590, 4520, 4670, 5070, 5160, 4260])

    `value` is a string, formatted as you like (`f"${total:,}"`). `change`
    is a percentage: 3.4 shows ▲ 3.4%, -2 shows ▼ 2%, with `since` after it
    ("vs the week before"). Without a change, `since` is a note under the
    value on its own ("Nov 27"). A rise is
    green and a fall red, with `good="up"`; `good="down"` swaps them, for
    costs, errors or waiting times. The arrow and the words say which way it
    went, so the colour is never the only sign. Screen readers hear "Up 3.4%
    vs the week before".

    `trend` is a list of numbers, drawn as a `Sparkline` under them, as wide
    as the card.

    It's a card, with the same surface as `Card`."""
    rising = change is not None and change > 0
    falling = change is not None and change < 0
    pleased = (rising and good == "up") or (falling and good == "down")
    return div(
        className=merge_classes("flex flex-col gap-1 rounded-2xl p-5 " + SURFACE, className),
        children=[
            span(label, className="text-sm text-zinc-500 dark:text-zinc-400"),
            span(value, className="mt-1 text-3xl font-semibold tracking-tight text-zinc-900 dark:text-zinc-100"),
            div(
                className="text-sm text-zinc-500 dark:text-zinc-400",
                children=[
                    span(
                        className=(
                            "font-medium whitespace-nowrap text-emerald-700 dark:text-emerald-300"
                            if pleased
                            else "font-medium whitespace-nowrap text-red-700 dark:text-red-300"
                            if rising or falling
                            else "font-medium whitespace-nowrap text-zinc-600 dark:text-zinc-400"
                        ),
                        children=[
                            span("▲ " if rising else "▼ " if falling else "– ", aria_hidden="true"),
                            span("Up " if rising else "Down " if falling else "No change, ", className="sr-only"),
                            _chart_percent(change),
                        ],
                    )
                    if change is not None
                    else None,
                    (f" {since}" if change is not None else since) if since else "",
                ],
            )
            if change is not None or since
            else None,
            # The trend under the numbers, as wide as the card, so a narrow card still fits.
            Sparkline(trend, height=36, className="mt-3") if trend else None,
        ],
    )


def _chart_parts(rows: list, name: str, value: str, most: int) -> list:
    """Each row as a part of the whole: its name, amount (zero or more),
    share and colours. Past `most` parts, the rest fold into "Other"."""
    parts = [{"name": str(row[name]), "value": max(row[value], 0)} for row in rows]
    if len(parts) > most:
        parts = parts[: most - 1] + [{"name": "Other", "value": sum([part["value"] for part in parts[most - 1 :]])}]
    total = sum([part["value"] for part in parts])
    return [
        {
            "name": part["name"],
            "value": part["value"],
            "share": part["value"] / total if total else 0,
            "fill": "bg-zinc-400 dark:bg-zinc-500" if part["name"] == "Other" and i == len(parts) - 1 and len(rows) > most else _CHART_PARTS[i],
            "ring": "stroke-zinc-400 dark:stroke-zinc-500" if part["name"] == "Other" and i == len(parts) - 1 and len(rows) > most else _CHART_RINGS[min(i, 3)],
        }
        for i, part in enumerate(parts)
    ]


def _chart_share(share: float) -> str:
    """A part's share, as its legend shows it: 58%, or <1% for a sliver."""
    return "<1%" if 0 < share < 0.005 else f"{round(share * 100)}%"


@component
def _ChartLegend(parts: list, prefix: str = "", suffix: str = "", decimals: Optional[int] = None):
    """Every part's name, share and amount: what makes the drawing readable,
    to screen readers and to anyone who can't tell its colours apart."""
    return div(
        role="list",
        className="flex flex-col gap-1.5 text-sm",
        children=[
            div(
                key=part["name"],
                role="listitem",
                className="flex items-center gap-2 text-zinc-600 dark:text-zinc-400",
                children=[
                    span(aria_hidden="true", className="size-2.5 shrink-0 rounded-[3px] forced-colors:bg-[CanvasText] " + part["fill"]),
                    span(part["name"], className="min-w-0 flex-1 truncate"),
                    span(_chart_share(part["share"]), className="w-10 text-right font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums"),
                    span(_chart_number(part["value"], prefix, suffix, decimals), className="text-right text-zinc-500 dark:text-zinc-400 tabular-nums"),
                ],
            )
            for part in parts
        ],
    )


@component
def SegmentedBar(
    rows: list,
    name: str,
    value: str,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    empty: str = "No data yet",
    className: str = "",
):
    """How a whole splits, in one line: a bar of parts, each as wide as its
    share, over a legend of every part's name, share and amount::

        SegmentedBar(channels, name="channel", value="revenue",
                     label="Revenue by channel", prefix="$")

    `rows` is a list of dicts, as `Table` takes them; `name` is the key that
    names each part and `value` the key of its amount, zero or more. Parts
    are blue, orange, aqua, yellow, magenta and green, in that order, a
    colour-blind-safe one, with a 2-pixel gap between them. Past six, the
    rest fold into "Other", in grey. The bar is as wide as its container.

    The default for parts of a whole: side by side in one line, they're easy
    to compare, and the bar fits a card or a table row. `Donut` shows two to
    four parts round a ring.

    `prefix` and `suffix` go round every amount (`prefix="$"` reads
    $18,949), and `decimals` sets its places. `label` names the figure for
    screen readers, e.g. "Revenue by channel". The legend is a list they
    read, and the bar is hidden from them, since the legend says what it
    shows. With no rows, or a total of zero, it shows `empty`."""
    parts = _chart_parts(rows, name, value, 6)
    total = sum([part["value"] for part in parts])
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if total <= 0
        else div(
            role="figure",
            aria_label=label if label else None,
            className=merge_classes("flex w-full flex-col gap-4", className),
            children=[
                # The parts in a row, with a 2-pixel gap between them; the bar's own
                # rounded corners round the two ends.
                div(
                    aria_hidden="true",
                    style="display: flex; gap: 2px; height: 28px; width: 100%; overflow: hidden; border-radius: 6px",
                    children=[
                        div(
                            key=part["name"],
                            style=f"flex: {part['share']} 1 0%; min-width: 2px",
                            className="forced-colors:bg-[CanvasText] " + part["fill"],
                        )
                        for part in parts
                        if part["value"] > 0
                    ],
                ),
                _ChartLegend(parts, prefix, suffix, decimals),
            ],
        )
    )


@component
def Donut(
    rows: list,
    name: str,
    value: str,
    center: str = "",
    caption: str = "",
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    empty: str = "No data yet",
    className: str = "",
):
    """How a whole splits, round a ring, for two to four parts read at a
    glance, beside a legend of every part's name, share and amount::

        Donut(channels, name="channel", value="revenue", caption="7 days",
              label="Revenue by channel", prefix="$")

    `rows` is a list of dicts, as `Table` takes them; `name` is the key that
    names each part and `value` the key of its amount, zero or more. Parts
    are blue, orange, aqua and yellow, in that order, a colour-blind-safe
    one, with a gap between them. Past four, the rest fold into "Other", in
    grey. Parts of similar size are hard to compare round a ring: for more
    parts, or to compare them, use `SegmentedBar`.

    `center` is the big text in the middle (the total, if not given), and
    `caption` the small text under it, e.g. "7 days". `prefix` and `suffix`
    go round every amount (`prefix="$"` reads $18,949), and `decimals` sets
    its places.

    The ring is 168 pixels across, with the legend beside it, or under it
    where there's no room. `label` names the figure for screen readers, e.g.
    "Revenue by channel"; the legend is a list they read, and the ring is
    hidden from them. With no rows, or a total of zero, it shows `empty`."""
    parts = _chart_parts(rows, name, value, 4)
    total = sum([part["value"] for part in parts])
    size = 168
    ring = 22
    radius = size / 2 - ring / 2 - 2
    around = 2 * 3.141592653589793 * radius
    # Where each part starts round the ring, from the top: the shares before it.
    starts = [sum([part["share"] for part in parts[:i]]) * around for i in range(len(parts))]
    shown = len([part for part in parts if part["value"] > 0])
    # The gap between parts, along the ring; none when one part is the whole.
    gap = 2.5 if shown > 1 else 0
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if total <= 0
        else div(
            role="figure",
            aria_label=label if label else None,
            className=merge_classes("flex w-full flex-wrap items-center gap-x-8 gap-y-4", className),
            children=[
                div(
                    style=f"position: relative; width: {size}px; height: {size}px; flex-shrink: 0",
                    children=[
                        svg(
                            aria_hidden="true",
                            view_box=f"0 0 {size} {size}",
                            style=f"width: {size}px; height: {size}px; display: block",
                            children=[
                                circle(
                                    key=part["name"],
                                    cx=str(size / 2),
                                    cy=str(size / 2),
                                    r=str(round(radius, 2)),
                                    fill="none",
                                    stroke="currentColor",
                                    stroke_width=str(ring),
                                    stroke_dasharray=f"{round(max(part['share'] * around - gap, 0), 2)} {round(around, 2)}",
                                    stroke_dashoffset=str(round(-starts[i], 2)),
                                    transform=f"rotate(-90 {size / 2} {size / 2})",
                                    className="forced-colors:stroke-[CanvasText] " + part["ring"],
                                )
                                for i, part in enumerate(parts)
                                if part["value"] > 0
                            ],
                        ),
                        # The total, or `center`, in the middle of the ring.
                        div(
                            aria_hidden="true",
                            style="position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center",
                            children=[
                                span(center if center else _chart_number(total, prefix, suffix, decimals), className="text-lg font-semibold text-zinc-900 dark:text-zinc-100"),
                                span(caption, className="text-xs text-zinc-500 dark:text-zinc-400") if caption else None,
                            ],
                        ),
                    ],
                ),
                div(className="min-w-48 flex-1", children=[_ChartLegend(parts, prefix, suffix, decimals)]),
            ],
        )
    )


def _chart_bin(low: float, high: float, prefix: str, suffix: str, decimals: Optional[int]) -> str:
    """A histogram bar's range, as its tooltip and table show it: $4,000 – $4,250."""
    return f"{_chart_number(low, prefix, suffix, decimals)} – {_chart_number(high, prefix, suffix, decimals)}"


@component
def _ChartEdgeLabels(labels: list, height: int, every: int):
    """The labels under a histogram: one at each edge between its bars,
    every `every`-th one, and half of those in a narrow chart."""
    count = len(labels) - 1
    shown = (len(labels) + every - 1) // every
    return div(
        aria_hidden="true",
        style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: {height + 8}px; height: 16px",
        children=[
            span(
                labels[i],
                key=str(i),
                style=f"position: absolute; left: {i * 100 / count}%; top: 0; white-space: nowrap; transform: {_chart_shift(i / count)}",
                className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400"
                + (
                    (" @max-md:hidden" if shown > 4 else " @max-xs:hidden" if shown > 2 else "")
                    if (i // every) % 2 == 1
                    else ""
                ),
            )
            for i in range(len(labels))
            if i % every == 0
        ],
    )


@component
def Histogram(
    rows: list,
    value: str,
    step: float,
    start: Optional[float] = None,
    items: str = "",
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    height: int = 240,
    empty: str = "No data yet",
    className: str = "",
):
    """How values spread: the rows counted into bars `step` wide by
    `row[value]`, side by side::

        Histogram(days, value="revenue", step=250, items="days",
                  label="How revenue is spread", prefix="$")

    `rows` is a list of dicts, as `Table` takes them. The first bar starts at
    `start`, or at the lowest value rounded down to a step; a value below
    `start` isn't counted. Each bar holds the values from its left edge up
    to, not including, its right one. The bars are in the accent, 2 pixels
    apart, and the axis counts from zero. The edges are named under them,
    and the tallest bar is labelled.

    `items` is what's counted, e.g. "days": its bars read "7 days" (just the
    count, if not given). `prefix`, `suffix` and `decimals` are for the
    values at the edges: `prefix="$"` reads $4,000.

    `label` names the chart for screen readers and the table. `height` is
    the plot's height in pixels; the width is the container's. With no rows
    it shows `empty`.

    Hovering or tapping a bar shows its range and count. The plot takes the
    focus, and the arrow keys, Home and End move from bar to bar, each said
    by screen readers ("$4,000 – $4,250: 7 days"). The Table button shows the
    same numbers as a table."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    values = [row[value] for row in rows]
    first = start if start is not None else (min(values, default=0) // step) * step
    count = int((max(values, default=0) - first) // step) + 1 if values else 0
    edges = [first + step * i for i in range(count + 1)]
    bins = [
        {
            "range": _chart_bin(edges[i], edges[i + 1], prefix, suffix, decimals),
            "count": len([v for v in values if edges[i] <= v < edges[i + 1]]),
        }
        for i in range(count)
    ]
    counts = [b["count"] for b in bins]
    ticks = _chart_ticks(0, max(counts, default=0))
    low, high = ticks[0], ticks[-1]
    tallest = counts.index(max(counts)) if count else 0
    every = 1 if count + 1 <= 8 else (count + 6) // 6
    noun = f" {items}" if items else ""
    titles = [items.capitalize() if items else "Count"]
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader(titles, showing_table, lambda: set_showing_table(not showing_table)),
                _ChartTable(bins, "range", ["count"], titles, label, "", noun, None)
                if showing_table
                else div(
                    style=f"position: relative; height: {height + 28}px",
                    children=[
                        _ChartAxis(ticks, height),
                        div(
                            role="group",
                            aria_label=f"{label}: {count} bars. The arrow keys read each one." if label else f"{count} bars. The arrow keys read each one.",
                            tabindex="0",
                            on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                            on_focus=lambda: set_active(0) if active < 0 else None,
                            on_pointerleave=lambda: set_active(-1),
                            on_focusout=lambda: set_active(-1),
                            style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: 0; height: {height}px",
                            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                            children=[
                                # The bars side by side, with a 2-pixel gap between them.
                                div(
                                    key=str(i),
                                    aria_hidden="true",
                                    style=f"position: absolute; left: calc({round(i * 100 / count, 3)}% + 1px); width: calc({round(100 / count, 3)}% - 2px); "
                                    + f"top: {round(_chart_y(c, low, high, height), 2)}px; height: {round(height - _chart_y(c, low, high, height), 2)}px; border-radius: 4px 4px 0 0",
                                    className="bg-accent transition-opacity forced-colors:bg-[CanvasText]" + (" opacity-45" if active >= 0 and active != i else ""),
                                )
                                for i, c in enumerate(counts)
                                if c > 0
                            ]
                            + [
                                span(
                                    f"{counts[tallest]}{noun}",
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {(tallest + 0.5) * 100 / count}%; top: {round(_chart_y(counts[tallest], low, high, height), 1) - 18}px; transform: {_chart_shift((tallest + 0.5) / count)}; white-space: nowrap",
                                    className="text-xs font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums",
                                )
                                if counts[tallest] > 0 and active < 0
                                else None
                            ]
                            + [
                                div(
                                    key=f"hit-{i}",
                                    aria_hidden="true",
                                    on_mouseenter=lambda: set_active(i),
                                    on_click=lambda: set_active(i),
                                    style=f"position: absolute; left: {i * 100 / count}%; width: {100 / count}%; top: 0; bottom: 0",
                                )
                                for i in range(count)
                            ]
                            + [
                                _ChartTooltip(
                                    bins[active],
                                    "range",
                                    ["count"],
                                    titles,
                                    (active + 0.5) * 100 / count,
                                    round(_chart_y(counts[active], low, high, height), 1) - 12,
                                    "",
                                    noun,
                                )
                                if active >= 0
                                else None
                            ],
                        ),
                        _ChartEdgeLabels([_chart_compact(edge, prefix, suffix) for edge in edges], height, every),
                    ],
                ),
                div(
                    _chart_said(bins[active], "range", ["count"], titles, "", noun) if active >= 0 and not showing_table else "",
                    aria_live="polite",
                    className="sr-only",
                ),
            ],
        )
    )


def _chart_short(value: float, prefix: str = "", suffix: str = "") -> str:
    """A value as short as it reads, for labels over narrow bars: $198k,
    $1.2M, $8.5k. The tooltip and the table give it exactly."""
    size = abs(value)
    digits = str(int(size)) if size == int(size) else str(round(size, 1))
    for unit, letter in [(1_000_000_000, "B"), (1_000_000, "M"), (1_000, "k")]:
        if size >= unit:
            count = size / unit
            digits = (str(int(count + 0.5)) if count >= 10 else (f"{count:.1f}".removesuffix(".0"))) + letter
            break
    return ("-" if value < 0 else "") + prefix + digits + suffix


def _chart_signed(value: float, prefix: str, suffix: str, decimals: Optional[int]) -> str:
    """A change with its sign: +$198,400, -$18,500."""
    return ("+" if value > 0 else "") + _chart_number(value, prefix, suffix, decimals)


@component
def Waterfall(
    rows: list,
    name: str,
    value: str,
    start: float,
    start_label: str = "Start",
    end_label: str = "End",
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    height: int = 240,
    empty: str = "No data yet",
    className: str = "",
):
    """How one total became another: `start`, then each row's change, to the
    end, each bar starting where the last one ended::

        Waterfall(changes, name="channel", value="change", start=935100,
                  start_label="Last year", end_label="This year", prefix="$")

    `rows` is a list of dicts, as `Table` takes them: `row[name]` names each
    change and `row[value]` is how much it adds, or takes away when it's
    negative. The first and last bars are the totals, `start` and `start`
    plus every change, from zero, in the accent, named `start_label` and
    `end_label`. Each change floats from the running total, blue when it
    adds and red when it takes away, and a hairline carries the total from
    one bar to the next. Every bar is labelled, a change with its sign
    (+$198k, -$19k), so the colour is never the only sign, and every bar is
    named under it. The axis starts
    at zero, so the totals compare honestly.

    `prefix`, `suffix` and `decimals` go round every value: `prefix="$"`
    reads $198,400 in the tooltip and the table, and $198k on the bars.
    `label` names the chart for screen readers and the table. `height` is
    the plot's height in pixels; the width is the container's. With no rows
    it shows `empty`.

    Hovering or tapping a bar shows its change and the running total. The
    plot takes the focus, and the arrow keys, Home and End move from bar to
    bar, each said by screen readers ("Online: +$198,400, total $1,133,500").
    The Table button shows the same numbers as a table."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    changes = [row[value] for row in rows]
    end = start + sum(changes)
    steps = (
        [{"step": start_label, "kind": "total", "from": 0, "to": start, "change": start, "total": start}]
        + [
            {"step": str(row[name]), "kind": "up" if change >= 0 else "down", "from": before, "to": before + change, "change": change, "total": before + change}
            for i, row in enumerate(rows)
            for before in [start + sum(changes[:i])]
            for change in [row[value]]
        ]
        + [{"step": end_label, "kind": "total", "from": 0, "to": end, "change": end, "total": end}]
    )
    count = len(steps)
    ticks = _chart_ticks(min([0] + [min(s["from"], s["to"]) for s in steps]), max([0] + [max(s["from"], s["to"]) for s in steps]))
    low, high = ticks[0], ticks[-1]
    every = 1 if count <= 8 else (count + 5) // 6
    width = f"min(28px, {round(60 / count, 3)}%)"
    # Each step's numbers, as its tooltip, the table and screen readers show them.
    shown = [
        {
            "step": s["step"],
            "change": _chart_signed(s["change"], prefix, suffix, decimals) if s["kind"] != "total" else "",
            "total": _chart_number(s["total"], prefix, suffix, decimals),
        }
        for s in steps
    ]
    said = [f"{s['step']}: {s['change']}, total {s['total']}" if s["change"] else f"{s['step']}: {s['total']}" for s in shown]
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not rows
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader(
                    ["Total", "Rise", "Fall"],
                    showing_table,
                    lambda: set_showing_table(not showing_table),
                    [_CHART_STEPS["total"], _CHART_STEPS["up"], _CHART_STEPS["down"]],
                ),
                Table(
                    [
                        {"key": "step", "label": name.replace("_", " ").capitalize(), "sortable": False},
                        {"key": "change", "label": "Change", "align": "right", "sortable": False},
                        {"key": "total", "label": "Total", "align": "right", "sortable": False},
                    ],
                    shown,
                    label=label,
                )
                if showing_table
                else div(
                    style=f"position: relative; height: {height + 40}px",
                    children=[
                        _ChartAxis(ticks, height, prefix, suffix),
                        div(
                            role="group",
                            aria_label=f"{label}: {count} bars. The arrow keys read each one." if label else f"{count} bars. The arrow keys read each one.",
                            tabindex="0",
                            on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                            on_focus=lambda: set_active(0) if active < 0 else None,
                            on_pointerleave=lambda: set_active(-1),
                            on_focusout=lambda: set_active(-1),
                            style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: 0; height: {height}px",
                            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                            children=[
                                # The running total, carried from each bar to the next.
                                div(
                                    key=f"line-{i}",
                                    aria_hidden="true",
                                    style=f"position: absolute; left: calc({round((i + 0.5) * 100 / count, 3)}% + {width} / 2); width: calc({round(100 / count, 3)}% - {width}); "
                                    + f"top: {round(_chart_y(s['total'], low, high, height), 2)}px; height: 1px",
                                    className="bg-zinc-300 dark:bg-zinc-600 forced-colors:bg-[GrayText]",
                                )
                                for i, s in enumerate(steps)
                                if i < count - 1
                            ]
                            + [
                                div(
                                    key=str(i),
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {round((i + 0.5) * 100 / count, 3)}%; width: {width}; transform: translateX(-50%); "
                                    + f"top: {round(_chart_y(max(s['from'], s['to']), low, high, height), 2)}px; "
                                    + f"height: {round(max(abs(_chart_y(s['from'], low, high, height) - _chart_y(s['to'], low, high, height)), 2), 2)}px; "
                                    + ("border-radius: 4px 4px 0 0" if s["kind"] == "total" else "border-radius: 4px"),
                                    className="transition-opacity forced-colors:bg-[CanvasText] "
                                    + _CHART_STEPS[s["kind"]]
                                    + (" opacity-45" if active >= 0 and active != i else ""),
                                )
                                for i, s in enumerate(steps)
                            ]
                            # Every bar's value over it: a change with its sign.
                            + [
                                span(
                                    _chart_short(s["total"], prefix, suffix) if s["kind"] == "total" else ("+" if s["change"] > 0 else "") + _chart_short(s["change"], prefix, suffix),
                                    key=f"value-{i}",
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {(i + 0.5) * 100 / count}%; top: {round(_chart_y(max(s['from'], s['to']), low, high, height), 1) - 18}px; "
                                    + f"transform: {'translateX(-50%)' if count <= 6 else _chart_shift((i + 0.5) / count)}; white-space: nowrap",
                                    className="text-xs font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums",
                                )
                                for i, s in enumerate(steps)
                                if active < 0
                            ]
                            + [
                                div(
                                    key=f"hit-{i}",
                                    aria_hidden="true",
                                    on_mouseenter=lambda: set_active(i),
                                    on_click=lambda: set_active(i),
                                    style=f"position: absolute; left: {i * 100 / count}%; width: {100 / count}%; top: 0; bottom: 0",
                                )
                                for i in range(count)
                            ]
                            + [
                                _ChartTooltip(
                                    steps[active],
                                    "step",
                                    ["total"] if steps[active]["kind"] == "total" else ["change", "total"],
                                    ["Total"] if steps[active]["kind"] == "total" else ["Change", "Total"],
                                    (active + 0.5) * 100 / count,
                                    round(_chart_y(max(steps[active]["from"], steps[active]["to"]), low, high, height), 1) - 12,
                                    prefix,
                                    suffix,
                                    decimals,
                                    [_CHART_STEPS["total"]] if steps[active]["kind"] == "total" else [_CHART_STEPS[steps[active]["kind"]], _CHART_STEPS["total"]],
                                )
                                if active >= 0
                                else None
                            ],
                        ),
                        _ChartXLabels([s["step"] for s in steps], height, every, True),
                    ],
                ),
                div(said[active] if active >= 0 and not showing_table else "", aria_live="polite", className="sr-only"),
            ],
        )
    )


def _chart_percent_of(part: float, whole: float) -> str:
    """`part` as a share of `whole`, as a funnel or a goal reads it: 45%."""
    return f"{round(part / whole * 100)}%" if whole else "–"


@component
def FunnelChart(
    rows: list,
    name: str,
    value: str,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    empty: str = "No data yet",
    className: str = "",
):
    """Where people drop out of a sequence of steps: a row per step, in
    order, each bar as wide as its share of the first::

        FunnelChart(steps, name="step", value="people", label="From visit to order")

    `rows` is a list of dicts, as `Table` takes them, in the funnel's order:
    `row[name]` names each step and `row[value]` is how many reached it. The
    bars are centred, in one blue from light to dark, and each step's name,
    count and share of the first sit on its left ("21,700 · 45%").

    `prefix`, `suffix` and `decimals` go round every count. `label` names the
    chart for screen readers and the table. With no rows it shows `empty`.

    Hovering or tapping a step shows its count, its share of the first and
    of the step before. The plot takes the focus, and the arrow keys, Home
    and End move from step to step, each said by screen readers ("Added to
    cart: 6,900, 14% of Visited, 32% of the step before"). The Table button
    shows the same numbers as a table."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    count = len(rows)
    first = rows[0][value] if count else 0
    top = max([row[value] for row in rows], default=0)
    steps = [
        {
            "step": str(row[name]),
            "count": _chart_number(row[value], prefix, suffix, decimals),
            "first": _chart_percent_of(row[value], first),
            "before": _chart_percent_of(row[value], rows[i - 1][value]) if i else "",
            "width": round(max(row[value], 0) / top * 100, 3) if top > 0 else 0,
            "fill": _CHART_FUNNEL[round(i * 4 / (count - 1)) if count > 1 else 2],
        }
        for i, row in enumerate(rows)
    ]
    first_name = steps[0]["step"] if count else ""
    said = [
        f"{s['step']}: {s['count']}" + (f", {s['first']} of {first_name}, {s['before']} of the step before" if s["before"] else "")
        for s in steps
    ]
    line = 46
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader([], showing_table, lambda: set_showing_table(not showing_table)),
                Table(
                    [
                        {"key": "step", "label": name.replace("_", " ").capitalize(), "sortable": False},
                        {"key": "count", "label": value.replace("_", " ").capitalize(), "align": "right", "sortable": False},
                        {"key": "first", "label": f"Of {first_name}", "align": "right", "sortable": False},
                        {"key": "before", "label": "Of the step before", "align": "right", "sortable": False},
                    ],
                    steps,
                    label=label,
                )
                if showing_table
                else div(
                    role="group",
                    aria_label=f"{label}: {count} steps. The arrow keys read each one." if label else f"{count} steps. The arrow keys read each one.",
                    tabindex="0",
                    on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                    on_focus=lambda: set_active(0) if active < 0 else None,
                    on_pointerleave=lambda: set_active(-1),
                    on_focusout=lambda: set_active(-1),
                    style="position: relative",
                    className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                    children=[
                        div(
                            key=str(i),
                            aria_hidden="true",
                            on_mouseenter=lambda: set_active(i),
                            on_click=lambda: set_active(i),
                            style=f"display: grid; grid-template-columns: minmax(5rem, min(11rem, 36%)) minmax(0, 1fr); align-items: center; column-gap: 12px; height: {line}px",
                            className="transition-opacity " + ("opacity-45" if active >= 0 and active != i else ""),
                            children=[
                                div(
                                    className="flex min-w-0 flex-col",
                                    children=[
                                        span(s["step"], className="truncate text-sm text-zinc-700 dark:text-zinc-300"),
                                        span(f"{s['count']} · {s['first']}", className="text-xs text-zinc-500 dark:text-zinc-400 tabular-nums"),
                                    ],
                                ),
                                div(
                                    style="display: flex; justify-content: center; height: 26px",
                                    children=[
                                        div(
                                            style=f"width: {s['width']}%; min-width: 4px; height: 26px; border-radius: 5px",
                                            className="forced-colors:bg-[CanvasText] " + s["fill"],
                                        )
                                    ],
                                ),
                            ],
                        )
                        for i, s in enumerate(steps)
                    ]
                    + [
                        _ChartTooltip(
                            steps[active],
                            "step",
                            ["count"] if active == 0 else ["count", "first", "before"],
                            [value.replace("_", " ").capitalize()] if active == 0 else [value.replace("_", " ").capitalize(), f"Of {first_name}", "Of the step before"],
                            99,
                            active * line + line - 2,
                            "",
                            "",
                            None,
                            [steps[active]["fill"], "bg-transparent", "bg-transparent"],
                        )
                        if active >= 0
                        else None
                    ],
                ),
                div(said[active] if active >= 0 and not showing_table else "", aria_live="polite", className="sr-only"),
            ],
        )
    )


@component
def GoalBars(
    rows: list,
    name: str,
    value: str,
    goal: str,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    empty: str = "No data yet",
    className: str = "",
):
    """Each value against its goal: a row per item, its value as a bar in
    the accent over a light track, and its goal as a line across it::

        GoalBars(channels, name="channel", value="revenue", goal="goal",
                 label="Revenue against goal", prefix="$")

    `rows` is a list of dicts, as `Table` takes them: `row[name]` names each
    item, `row[value]` is where it is and `row[goal]` where it should get
    to. Each row has its own scale, to a fifth past the larger of the two,
    so a small goal reads as clearly as a large one. The share of the goal
    sits at the right ("95%", "110%"), and the goal under its line ("goal
    $20k").

    `prefix`, `suffix` and `decimals` go round every value. `label` names
    the chart for screen readers and the table. With no rows it shows
    `empty`.

    Hovering or tapping a row shows its value and goal. The plot takes the
    focus, and the arrow keys, Home and End move from row to row, each said
    by screen readers ("Online: $18,949 of a $20,000 goal, 95%"). The Table
    button shows the same numbers as a table."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    count = len(rows)
    items = [
        {
            "item": str(row[name]),
            "value": _chart_number(row[value], prefix, suffix, decimals),
            "goal": _chart_number(row[goal], prefix, suffix, decimals),
            "share": _chart_percent_of(row[value], row[goal]),
            "short": _chart_compact(row[goal], prefix, suffix),
            # The row's scale: a fifth past the larger of value and goal.
            "bar": round(max(row[value], 0) / (max(row[value], row[goal], 0) * 1.2) * 100, 3) if max(row[value], row[goal]) > 0 else 0,
            "line": round(max(row[goal], 0) / (max(row[value], row[goal], 0) * 1.2) * 100, 3) if max(row[value], row[goal]) > 0 else 0,
        }
        for row in rows
    ]
    said = [f"{it['item']}: {it['value']} of a {it['goal']} goal, {it['share']}" for it in items]
    line = 50
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader([], showing_table, lambda: set_showing_table(not showing_table)),
                Table(
                    [
                        {"key": "item", "label": name.replace("_", " ").capitalize(), "sortable": False},
                        {"key": "value", "label": value.replace("_", " ").capitalize(), "align": "right", "sortable": False},
                        {"key": "goal", "label": goal.replace("_", " ").capitalize(), "align": "right", "sortable": False},
                        {"key": "share", "label": "Of the goal", "align": "right", "sortable": False},
                    ],
                    items,
                    label=label,
                )
                if showing_table
                else div(
                    role="group",
                    aria_label=f"{label}: {count} goals. The arrow keys read each one." if label else f"{count} goals. The arrow keys read each one.",
                    tabindex="0",
                    on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                    on_focus=lambda: set_active(0) if active < 0 else None,
                    on_pointerleave=lambda: set_active(-1),
                    on_focusout=lambda: set_active(-1),
                    style="position: relative",
                    className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                    children=[
                        div(
                            key=str(i),
                            aria_hidden="true",
                            on_mouseenter=lambda: set_active(i),
                            on_click=lambda: set_active(i),
                            style=f"display: grid; grid-template-columns: minmax(3rem, min(9rem, 30%)) minmax(0, 1fr) auto; align-items: center; column-gap: 12px; height: {line}px",
                            className="transition-opacity " + ("opacity-45" if active >= 0 and active != i else ""),
                            children=[
                                span(it["item"], className="truncate text-sm text-zinc-700 dark:text-zinc-300"),
                                div(
                                    style="position: relative; height: 34px",
                                    children=[
                                        # The track, the value on it, and the goal across both.
                                        div(style="position: absolute; left: 0; right: 0; top: 0; height: 16px; border-radius: 4px", className="bg-zinc-100 dark:bg-zinc-800 forced-colors:border"),
                                        div(
                                            style=f"position: absolute; left: 0; top: 3px; height: 10px; width: {it['bar']}%; border-radius: 0 4px 4px 0",
                                            className="bg-accent forced-colors:bg-[CanvasText]",
                                        ),
                                        div(
                                            style=f"position: absolute; left: {it['line']}%; top: -3px; height: 22px; width: 2px; transform: translateX(-50%)",
                                            className="bg-zinc-500 dark:bg-zinc-400 forced-colors:bg-[CanvasText]",
                                        ),
                                        span(
                                            f"goal {it['short']}",
                                            style=f"position: absolute; left: {it['line']}%; top: 22px; transform: {_chart_shift(it['line'] / 100)}; white-space: nowrap",
                                            className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400",
                                        ),
                                    ],
                                ),
                                span(it["share"], className="text-right text-sm font-semibold text-zinc-900 dark:text-zinc-100 tabular-nums"),
                            ],
                        )
                        for i, it in enumerate(items)
                    ]
                    + [
                        _ChartTooltip(
                            items[active],
                            "item",
                            ["value", "goal", "share"],
                            [value.replace("_", " ").capitalize(), goal.replace("_", " ").capitalize(), "Of the goal"],
                            99,
                            active * line + line - 6,
                            "",
                            "",
                            None,
                            ["bg-accent", "bg-zinc-500 dark:bg-zinc-400", "bg-transparent"],
                        )
                        if active >= 0
                        else None
                    ],
                ),
                div(said[active] if active >= 0 and not showing_table else "", aria_live="polite", className="sr-only"),
            ],
        )
    )


@component
def ScatterChart(
    rows: list,
    x: str,
    y: str,
    name: str = "",
    group: str = "",
    x_prefix: str = "",
    x_suffix: str = "",
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    height: int = 240,
    empty: str = "No data yet",
    className: str = "",
):
    """How two measures move together: a dot per row, `row[x]` across and
    `row[y]` up::

        ScatterChart(days, x="orders", y="revenue", name="day",
                     label="Orders against revenue", prefix="$")

    `rows` is a list of dicts, as `Table` takes them. The dots are ringed in
    white, so they stay apart where they overlap, and drawn in the accent.
    `group` is a key to colour them by: up to three groups, in blue, orange
    and aqua, the most that stay apart for every pair, with a legend; a
    fourth and later ones are grey. Both axes span the values, from a round
    number under the lowest to one over the highest, since a scatter shows
    how two values move together, not how big they are.

    `name` is a key that names each dot ("day"): it leads the dot's tooltip,
    and the highest dot is labelled with it ("Nov 27 · $5,410").
    `x_prefix` and `x_suffix` go round the values across; `prefix`, `suffix`
    and `decimals` round the values up, as in the other charts.

    `label` names the chart for screen readers and the table. `height` is
    the plot's height in pixels; the width is the container's. With no rows
    it shows `empty`.

    Hovering or tapping a dot shows its values. The plot takes the focus,
    and the arrow keys, Home and End move from dot to dot, left to right,
    each said by screen readers ("Nov 27: orders 160, revenue $5,410"). The
    Table button lists every dot."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    ordered = sorted(rows, key=lambda row: row[x] * 1.0 + row[y] / 1e15)
    count = len(ordered)
    seen = [str(row[group]) for row in ordered] if group else []
    # The groups, each once, in the order they first appear.
    groups = [g for i, g in enumerate(seen) if g not in seen[:i]]
    across = _chart_ticks(min([row[x] for row in ordered], default=0), max([row[x] for row in ordered], default=0))
    ticks = _chart_ticks(min([row[y] for row in ordered], default=0), max([row[y] for row in ordered], default=0))
    left, right = across[0], across[-1]
    low, high = ticks[0], ticks[-1]
    x_title = x.replace("_", " ").capitalize()
    y_title = y.replace("_", " ").capitalize()
    dots = [
        {
            "dot": str(row[name]) if name else f"{x_title} {_chart_number(row[x], x_prefix, x_suffix)}",
            "x": _chart_number(row[x], x_prefix, x_suffix),
            "y": _chart_number(row[y], prefix, suffix, decimals),
            "group": str(row[group]) if group else "",
            "at": round((row[x] - left) / (right - left) * 100, 3),
            "top": round(_chart_y(row[y], low, high, height), 2),
            "fill": (_CHART_GROUPS[groups.index(str(row[group]))] if groups.index(str(row[group])) < 3 else "bg-zinc-400 dark:bg-zinc-500") if group else "bg-accent",
        }
        for row in ordered
    ]
    highest = [row[y] for row in ordered].index(max([row[y] for row in ordered])) if count else 0
    # Each dot as said: led by its name, when it has one ("Nov 27: orders 160, revenue $5,410").
    said = [
        (f"{d['dot']}: " if name else "") + f"{x.replace('_', ' ')} {d['x']}, {y.replace('_', ' ')} {d['y']}" + (f", {d['group']}" if d["group"] else "")
        for d in dots
    ]
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader(
                    groups[:3] + (["Other"] if len(groups) > 3 else []),
                    showing_table,
                    lambda: set_showing_table(not showing_table),
                    _CHART_GROUPS[: min(len(groups), 3)] + (["bg-zinc-400 dark:bg-zinc-500"] if len(groups) > 3 else []),
                ),
                Table(
                    ([{"key": "dot", "label": name.replace("_", " ").capitalize(), "sortable": False}] if name else [])
                    + [
                        {"key": "x", "label": x_title, "align": "right", "sortable": False},
                        {"key": "y", "label": y_title, "align": "right", "sortable": False},
                    ]
                    + ([{"key": "group", "label": group.replace("_", " ").capitalize(), "sortable": False}] if group else []),
                    dots,
                    label=label,
                )
                if showing_table
                else div(
                    style=f"position: relative; height: {height + 44}px",
                    children=[
                        _ChartAxis(ticks, height, prefix, suffix),
                        # The values across, under the plot, and what they are.
                        div(
                            aria_hidden="true",
                            style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: {height + 8}px; height: 32px",
                            children=[
                                span(
                                    _chart_compact(tick, x_prefix, x_suffix),
                                    key=str(tick),
                                    style=f"position: absolute; left: {round((tick - left) / (right - left) * 100, 3)}%; top: 0; white-space: nowrap; transform: {_chart_shift((tick - left) / (right - left))}",
                                    className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400",
                                )
                                for tick in across
                            ]
                            + [span(x_title, style="position: absolute; right: 0; top: 18px; white-space: nowrap", className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400")],
                        ),
                        div(
                            role="group",
                            aria_label=f"{label}: {count} dots. The arrow keys read each one." if label else f"{count} dots. The arrow keys read each one.",
                            tabindex="0",
                            on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                            on_focus=lambda: set_active(0) if active < 0 else None,
                            on_pointerleave=lambda: set_active(-1),
                            on_focusout=lambda: set_active(-1),
                            style=f"position: absolute; left: {_CHART_GUTTER}px; right: 0; top: 0; height: {height}px",
                            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                            children=[
                                # Each dot, ringed in the page's colour, and a wider ring round it for the pointer to find.
                                div(
                                    key=str(i),
                                    aria_hidden="true",
                                    on_mouseenter=lambda: set_active(i),
                                    on_click=lambda: set_active(i),
                                    style=f"position: absolute; left: {d['at']}%; top: {d['top']}px; width: 20px; height: 20px; transform: translate(-50%, -50%); display: flex; align-items: center; justify-content: center",
                                    children=[
                                        div(
                                            style="width: 9px; height: 9px; border-radius: 9999px",
                                            className="ring-2 ring-white dark:ring-zinc-900 forced-colors:bg-[CanvasText] "
                                            + d["fill"]
                                            + (" opacity-35" if active >= 0 and active != i else "")
                                            + (" outline-2 outline-offset-2 outline-zinc-900 dark:outline-zinc-100" if active == i else ""),
                                        )
                                    ],
                                )
                                for i, d in enumerate(dots)
                            ]
                            + [
                                span(
                                    f"{dots[highest]['dot']} · {dots[highest]['y']}",
                                    aria_hidden="true",
                                    style=f"position: absolute; left: {dots[highest]['at']}%; top: {dots[highest]['top'] - 22}px; transform: {_chart_shift(dots[highest]['at'] / 100)}; white-space: nowrap",
                                    className="text-xs font-semibold text-zinc-900 dark:text-zinc-100",
                                )
                                if name and active < 0
                                else None
                            ]
                            + [
                                _ChartTooltip(
                                    dots[active],
                                    "dot",
                                    ["x", "y"] + (["group"] if group else []),
                                    [x_title, y_title] + ([group.replace("_", " ").capitalize()] if group else []),
                                    dots[active]["at"],
                                    max(dots[active]["top"] - 40, 0),
                                    "",
                                    "",
                                    None,
                                    [dots[active]["fill"], "bg-transparent", "bg-transparent"],
                                )
                                if active >= 0
                                else None
                            ],
                        ),
                    ],
                ),
                div(said[active] if active >= 0 and not showing_table else "", aria_live="polite", className="sr-only"),
            ],
        )
    )


def _chart_heat(value: float, low: float, high: float) -> str:
    """A cell's blue: the lowest value nearest the page, the highest
    farthest from it (lightest to darkest in light, the other way in dark)."""
    return _CHART_HEAT[0 if high <= low else min(int((value - low) / (high - low) * 7), 6)]


def _chart_calendar(rows: list, day: str, value: str) -> list:
    """Each row as a calendar cell, by date: its week (a column, from the
    first row's Monday), its weekday (a row, Monday first) and its name."""
    ordered = sorted(rows, key=lambda row: row[day])
    first = date.fromisoformat(ordered[0][day]) if ordered else date(2000, 1, 3)
    monday = first - timedelta(days=first.weekday())
    return [
        {
            "col": (when - monday).days // 7,
            "row": when.weekday(),
            "name": f"{_CHART_WEEKDAYS[when.weekday()]}, {_CHART_MONTHS[when.month - 1]} {when.day}",
            # Each month is named over the week that holds its first day.
            "month": _CHART_MONTHS[when.month - 1] if when.day == 1 or i == 0 else "",
            "value": row[value],
        }
        for i, row in enumerate(ordered)
        for when in [date.fromisoformat(row[day])]
    ]


def _chart_firsts(values: list) -> list:
    """`values` without repeats, in the order they first appear."""
    return [v for i, v in enumerate(values) if v not in values[:i]]


@component
def Heatmap(
    rows: list,
    value: str,
    date: str = "",
    x: str = "",
    y: str = "",
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    label: str = "",
    empty: str = "No data yet",
    className: str = "",
):
    """Values on a grid, each cell coloured by its value, from light to dark
    in one blue. A calendar, by `date`::

        Heatmap(days, date="day", value="revenue", label="Revenue per day", prefix="$")

    or any grid of two categories, by `x` and `y`::

        Heatmap(orders, x="hour", y="weekday", value="orders", label="Orders by hour")

    `rows` is a list of dicts, as `Table` takes them. With `date`, the key of
    ISO dates ("2026-11-22"), it's a calendar: a column per week and a row
    per weekday, Monday first, each month named over the week that holds its
    first day, and a day without a row left blank. With `x` and `y`, the columns and rows are
    those keys' values, in the order they first appear.

    The cells are square, up to 34 pixels, and seven blues span the lowest
    value to the highest; the legend under them shows the two, so the
    colour isn't read alone. `prefix`, `suffix` and `decimals` go round
    every value. `label` names the grid for screen readers and the table.
    With no rows it shows `empty`.

    Hovering or tapping a cell shows its value under the grid. The grid
    takes the focus, and the arrow keys, Home and End move from cell to cell
    through the ones with values, by date or along the rows, each said by
    screen readers ("Mon, Nov 23: $3,790"). The Table button lists every
    value."""
    active, set_active = state(-1)
    showing_table, set_showing_table = state(False)
    calendar = date != ""
    columns = [] if calendar else _chart_firsts([row[x] for row in rows])
    lines = [] if calendar else _chart_firsts([row[y] for row in rows])
    placed = (
        _chart_calendar(rows, date, value)
        if calendar
        else sorted(
            [
                {"col": columns.index(row[x]), "row": lines.index(row[y]), "name": f"{row[y]}, {row[x]}", "month": "", "value": row[value]}
                for row in rows
            ],
            key=lambda cell: cell["row"] * 100000 + cell["col"],
        )
    )
    count = len(placed)
    values = [cell["value"] for cell in placed]
    low, high = min(values, default=0), max(values, default=0)
    cells = [
        {
            "name": cell["name"],
            "shown": _chart_number(cell["value"], prefix, suffix, decimals),
            "fill": _chart_heat(cell["value"], low, high),
            "place": f"grid-column: {cell['col'] + 2}; grid-row: {cell['row'] + 2}",
            "month": cell["month"],
            "col": cell["col"],
        }
        for cell in placed
    ]
    wide = (max([cell["col"] for cell in placed], default=0) + 1) if calendar else len(columns)
    tall = 7 if calendar else len(lines)
    every = 1 if wide <= 12 else (wide + 7) // 8
    said = [f"{cell['name']}: {cell['shown']}" for cell in cells]
    return (
        div(
            className=merge_classes("rounded-2xl px-5 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400 " + SURFACE, className),
            children=[span(empty)],
        )
        if not count
        else div(
            className=merge_classes("@container flex w-full flex-col gap-2", className),
            children=[
                _ChartHeader([], showing_table, lambda: set_showing_table(not showing_table)),
                Table(
                    ([{"key": "name", "label": "Date", "sortable": False}] if calendar else [{"key": "name", "label": f"{y.replace('_', ' ').capitalize()}, {x.replace('_', ' ')}", "sortable": False}])
                    + [{"key": "shown", "label": value.replace("_", " ").capitalize(), "align": "right", "sortable": False}],
                    cells,
                    label=label,
                )
                if showing_table
                else div(
                    className="flex flex-col gap-3",
                    children=[
                        div(
                            role="group",
                            aria_label=f"{label}: {count} values. The arrow keys read each one." if label else f"{count} values. The arrow keys read each one.",
                            tabindex="0",
                            on_keydown=lambda key: set_active(_chart_move(key, active, count)),
                            on_focus=lambda: set_active(0) if active < 0 else None,
                            on_pointerleave=lambda: set_active(-1),
                            on_focusout=lambda: set_active(-1),
                            style=f"display: grid; grid-template-columns: auto repeat({wide}, minmax(0, 1fr)); gap: 3px; max-width: calc({wide} * 37px + 3rem)",
                            className="rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent/50",
                            children=[
                                # The weekdays, or the rows' names, down the side.
                                span(
                                    _CHART_WEEKDAYS[r] if calendar else str(lines[r]),
                                    key=f"row-{r}",
                                    aria_hidden="true",
                                    style=f"grid-column: 1; grid-row: {r + 2}; align-self: center; padding-right: 6px; white-space: nowrap",
                                    className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400",
                                )
                                for r in range(tall)
                                if not calendar or r % 2 == 0
                            ]
                            # The months, or the columns' names, along the top.
                            + [
                                span(
                                    cell["month"],
                                    key=f"month-{cell['col']}",
                                    aria_hidden="true",
                                    style=f"grid-column: {cell['col'] + 2} / span 3; grid-row: 1; white-space: nowrap",
                                    className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400",
                                )
                                for cell in cells
                                if cell["month"]
                            ]
                            + [
                                span(
                                    str(columns[c]),
                                    key=f"col-{c}",
                                    aria_hidden="true",
                                    style=f"grid-column: {c + 2}; grid-row: 1; text-align: center; white-space: nowrap",
                                    className="text-[11px] leading-none text-zinc-500 dark:text-zinc-400",
                                )
                                for c in range(wide)
                                if not calendar and c % every == 0
                            ]
                            + [
                                div(
                                    key=f"cell-{i}",
                                    aria_hidden="true",
                                    on_mouseenter=lambda: set_active(i),
                                    on_click=lambda: set_active(i),
                                    style=cell["place"] + "; aspect-ratio: 1; border-radius: 4px; max-width: 34px",
                                    className="forced-colors:border "
                                    + cell["fill"]
                                    + (" outline-2 outline-offset-1 outline-zinc-900 dark:outline-zinc-100" if active == i else ""),
                                )
                                for i, cell in enumerate(cells)
                            ],
                        ),
                        # The active cell's value, and the legend of the blues.
                        div(
                            className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 text-xs text-zinc-500 dark:text-zinc-400",
                            children=[
                                span(said[active] if active >= 0 else "", aria_hidden="true", className="min-h-4 font-medium text-zinc-900 dark:text-zinc-100"),
                                # In a very narrow chart the words go; the two values still say which end is which.
                                div(
                                    aria_hidden="true",
                                    className="flex flex-wrap items-center gap-1",
                                    children=[span("Less", className="@max-xs:hidden"), span(_chart_number(low, prefix, suffix, decimals), className="tabular-nums")]
                                    + [span(key=fill, className="size-2.5 rounded-[3px] forced-colors:border " + fill) for fill in _CHART_HEAT]
                                    + [span(_chart_number(high, prefix, suffix, decimals), className="tabular-nums"), span("More", className="@max-xs:hidden")],
                                ),
                            ],
                        ),
                    ],
                ),
                div(said[active] if active >= 0 and not showing_table else "", aria_live="polite", className="sr-only"),
            ],
        )
    )


@component
def DataChart(
    url: str,
    x: str,
    y: str = "",
    by: str = "",
    label: str = "",
    horizontal: bool = False,
    most: int = 0,
    prefix: str = "",
    suffix: str = "",
    decimals: Optional[int] = None,
    link: str = "",
    height: int = 240,
    empty: str = "No data yet",
    headers: dict = None,
    className: str = "",
):
    """A bar chart of the rows a `DataTable` shows, added up on your server.
    Pressing a bar shows its rows in the table, and the bars follow the
    table's search and filters. Give both the same `url`, and the table
    `link=True`::

        DataChart("/api/orders", x="status", y="total", label="Sales by status", prefix="$")
        DataChart("/api/orders", x="date", by="month", y="total", label="Sales by month", prefix="$")
        DataTable("/api/orders", link=True, columns=[
            {"key": "status", "filter": ["Open", "Paid", "Late"]},
            {"key": "date", "filter": True},
        ])

    There is nothing to add on the server: the route made with `table_route`
    adds up the bars, from spidder 0.23.8.

    `x` is the column whose values are the bars, and `y` the column of numbers
    to add up. Without `y` it counts the rows. The largest bar comes first,
    but numbers and dates go in order. Dates go together by month, or as `by`
    says: "day", "week" (named by its Monday), "month" or "year". One without
    rows is a zero.

    The table narrows its rows by `x`, so that column needs its `"filter"`
    there: the choices, with `None` if some rows have no value, or `True` for
    dates and numbers. For a text column with too many values to list, such
    as a customer, it is `"filter": "chart"`, and `most=10` draws the ten
    largest only.

    What is picked is a filter in the page's link, so the Back button, a
    refresh and a copied link keep it. The picked bar's own chart keeps the
    other bars in sight, and any other chart of that `url` on the page follows
    too. A table with a name in the link, `link="orders"`, needs the same name
    here.

    The bars load again when the `url` changes. So when a button of the table's
    changes the rows, count that in it; the server passes over the word::

        changes, set_changes = state(0)

        DataChart(f"/api/orders?changes={changes}", x="status")
        DataTable("/api/orders", link=True, pick="order", on_act=lambda rows: set_changes(changes + 1), actions={
            "Mark as paid": "/api/orders/paid",
        })

    `label` is shown above the bars; without one it says what they are, such
    as "Total by month". `horizontal`, `prefix`, `suffix`, `decimals`,
    `height` and `empty` are as in `BarChart`, and `headers` are sent with
    each request, as in `DataTable`."""
    _, query = location()
    before = f"{link}." if link else ""
    words = {name[len(before) :]: query[name] for name in query if name.startswith(before)}
    own = _link_name(x)
    said = words.get(own, "")
    # What narrows the rows. Not the picked bars, so that the others stay in sight, and hidden
    # columns only with a search, which skips them.
    view = "&".join(
        [
            f"{quote_plus(name)}={quote_plus(words[name], safe=',')}"
            for name in sorted(words)
            if words[name] and name not in [own, "sort", "dir", "page"] and (name != "hide" or words.get("search"))
        ]
    )
    asked = (
        f"{url}{'&' if '?' in url else '?'}format=chart&x={quote(x, safe='')}"
        + (f"&y={quote(y, safe='')}" if y else "")
        + (f"&by={by}" if by else "")
        + (f"&size={most}" if most else "")
        + (f"&view={quote(view, safe='')}" if view else "")
    )
    answer, loading, error, reload = fetch(asked, headers=headers)
    refused = _table_refused(error)
    rows = answer["rows"] if answer else []
    step = answer.get("by", "") if answer else ""
    number = answer["columns"][0]["type"] == "number" if answer else False
    years = len(set([row["x"][:4] for row in rows])) > 1 if step else False
    # Each bar: its name, its amount, and what the link says when it is picked.
    bars = [
        {
            x: _bar_name(row["x"], step, years),
            "_y": row["y"] or 0,
            "_word": f"{row['x']}..{row['to'] if step else row['x']}" if step or (number and row["x"] is not None) else _choice_text(row["x"]),
        }
        for row in rows
    ]
    low, high = said.split("..")[:2] if ".." in said else [said, said]
    chosen = said.split(",")
    # Days are picked when all of them are in the range.
    picked = [
        bar[x]
        for bar, row in zip(bars, rows)
        if said and ((not low or row["x"] >= low) and (not high or row["to"] <= high) if step else bar["_word"] in chosen)
    ]
    heads = [column["label"] for column in answer["columns"]] if answer else ["", ""]
    amount = heads[1] if y else "Count"
    total = answer["total"] if answer else 0

    def pick(names: list):
        now = ",".join([bar["_word"] for bar in bars if bar[x] in names])
        navigate(_link_with(query, {before + own: now, before + "page": ""}), scroll=False)

    return div(
        aria_busy="true" if loading else "false",
        className=className,
        children=[
            Alert(refused, tone="warning")
            if refused
            else Alert(
                "The chart didn't load",
                tone="error",
                children=div(
                    className="flex flex-col items-start gap-3",
                    children=[p(error), Button("Try again", on_click=reload, variant="secondary", size="sm")],
                ),
            )
            if error
            else None,
            div(
                # The dimming waits, so a quick answer doesn't flicker.
                className="transition-opacity motion-reduce:transition-none " + ("opacity-50 delay-200" if loading else ""),
                children=[
                    BarChart(
                        bars,
                        x=x,
                        y="_y",
                        names=[amount],
                        horizontal=horizontal,
                        prefix=prefix,
                        suffix=suffix,
                        decimals=decimals,
                        height=height,
                        empty=empty,
                        # A filter on part of a bar picks none, and can still be cleared here.
                        picked=picked or ([said] if said else []),
                        on_pick=pick,
                        title=label or f"{amount} by {step or heads[0].lower()}",
                    ),
                    p(
                        f"The latest {len(rows):,} of {total:,}" if step else f"The {len(rows):,} largest of {total:,}",
                        className="mt-1 text-xs text-zinc-500 dark:text-zinc-400",
                    )
                    if total > len(rows)
                    else None,
                ],
            )
            if answer and not refused
            else div(
                className="flex items-center justify-center",
                # As tall as the chart, so that what is below stays where it is.
                style=f"height: {140 if horizontal else height + 64}px",
                aria_hidden="true",
                children=[Spinner("Loading")],
            )
            if loading
            else None,
        ],
    )


def _bar_name(value, step: str, years: bool) -> str:
    """What a bar is called: "Open", "May", or "May 2026" when the bars are of
    several years."""
    if value is None:
        return "No value"
    if not step:
        return "Yes" if value is True else "No" if value is False else str(value)
    if step == "year":
        return value[:4]
    day, month, year = _calendar_short(value).split(" ")
    name = month if step == "month" else f"{day} {month}"
    return f"{name} {year}" if years else name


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
                "bg-zinc-100 dark:bg-zinc-800 after:ring-zinc-950/5 dark:after:ring-white/10"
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
                "cursor-not-allowed border-zinc-950/10 dark:border-white/[0.14] bg-zinc-50 dark:bg-zinc-800/50 opacity-60"
                if disabled
                else "border-accent bg-accent-soft shadow-[0_0_0_4px] shadow-accent/10"
                if over
                else "border-red-300 dark:border-red-500/50 bg-red-50/40 dark:bg-red-500/5 hover:border-red-400"
                if invalid
                else "border-zinc-950/15 dark:border-white/[0.21] bg-zinc-50/60 dark:bg-zinc-800/30 hover:border-accent/50 hover:bg-accent-soft/60"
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
                    else "bg-white dark:bg-zinc-900 text-accent-ink shadow-[0_1px_2px_rgb(24_24_27/0.06)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10 "
                    + ("" if disabled else "group-hover/drop:-translate-y-0.5")
                ),
                children=[Icon("upload", size="lg")],
            ),
            span(
                className="pointer-events-none flex flex-col gap-1",
                children=[
                    span(
                        className="text-sm text-zinc-600 dark:text-zinc-400",
                        children=[
                            span("Drop to add", className="font-semibold text-accent-ink") if over else span(
                                children=[
                                    span(action, className="font-semibold text-accent-ink") if action else None,
                                    (" " + rest) if action else rest,
                                ]
                            ),
                        ],
                    ),
                    span(hint, className="text-xs text-zinc-500 dark:text-zinc-400") if hint else None,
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
        className=merge_classes("flex items-start gap-1.5 text-xs font-medium text-red-600 dark:text-red-400", className),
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
            span(label, className="text-sm font-medium text-zinc-800 dark:text-zinc-200") if label else None,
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
                            span(file["name"], title=file["name"], className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                            span(
                                className="flex flex-col gap-1.5 pt-0.5",
                                children=[
                                    span(f"Uploading… {round(min(max(progress, 0), 100))}%", className="text-xs tabular-nums text-zinc-500 dark:text-zinc-400"),
                                    # The thin bar is set from a wrapper: a className on Progress
                                    # would ship class merging to every app with a picker.
                                    span(className="block [&_[role=progressbar]]:h-1", children=[Progress(progress)]),
                                ],
                            )
                            if uploading
                            else span(
                                className="flex items-center gap-1.5 text-xs text-zinc-500 dark:text-zinc-400",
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
                        "text-zinc-700 dark:text-zinc-300 ring-1 ring-zinc-950/10 dark:ring-white/[0.14] transition duration-150 has-[:focus-visible]:outline-3 "
                        "has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-accent/50 "
                        + ("pointer-events-none opacity-40" if locked else "cursor-pointer hover:bg-zinc-50 dark:hover:bg-zinc-800/50 hover:text-zinc-950 dark:hover:text-zinc-50"),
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
                        className="flex size-8 shrink-0 items-center justify-center rounded-lg text-zinc-500 dark:text-zinc-400 transition "
                        "duration-150 hover:bg-red-50 dark:hover:bg-red-500/10 hover:text-red-600 dark:hover:text-red-400 disabled:pointer-events-none disabled:opacity-40 "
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
                    span(label, className="text-sm font-medium text-zinc-800 dark:text-zinc-200"),
                    span(
                        className="flex items-center gap-3 text-xs text-zinc-500 dark:text-zinc-400",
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
                                className="rounded font-medium text-zinc-600 dark:text-zinc-400 underline-offset-2 transition "
                                "hover:text-red-600 dark:hover:text-red-400 hover:underline disabled:pointer-events-none disabled:opacity-40 "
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
                            "group/tile relative aspect-square overflow-hidden rounded-xl ring-1 ring-zinc-950/[0.07] dark:ring-white/10 "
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
                                    span(f["name"], title=f["name"], className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100"),
                                    span(
                                        f"{file_size_label(f['size'])} · {file_extension(f) if file_extension(f) != 'FILE' else 'File'}",
                                        className="text-xs tabular-nums text-zinc-500 dark:text-zinc-400",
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
                                    "bg-zinc-950/55 dark:bg-black/75 text-white backdrop-blur-sm transition duration-150 hover:bg-red-600 "
                                    "sm:opacity-0 sm:group-hover/tile:opacity-100 focus-visible:opacity-100 disabled:invisible "
                                    if view == "grid"
                                    else "flex size-8 shrink-0 items-center justify-center rounded-lg text-zinc-500 dark:text-zinc-400 "
                                    "transition duration-150 hover:bg-red-50 dark:hover:bg-red-500/10 hover:text-red-600 dark:hover:text-red-400 disabled:pointer-events-none "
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
                            span(title, className="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100") if title else None,
                            span(subtitle, className="truncate text-xs text-zinc-500 dark:text-zinc-400") if subtitle else None,
                        ],
                    )
                    if title or subtitle
                    else None,
                    div(
                        className="relative flex h-[18px] items-center",
                        children=[
                            div(
                                className="absolute inset-x-0 h-1.5 overflow-hidden rounded-full bg-zinc-950/[0.08] dark:bg-white/10 "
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
                        className="flex justify-between font-mono text-[11px] tabular-nums text-zinc-500 dark:text-zinc-400",
                        children=[span(_media_clock(at)), span(_media_clock(length) if length > 0 else "–:––")],
                    ),
                    p(problem, role="alert", className="text-xs text-red-700 dark:text-red-300") if problem else None,
                ],
            ),
            button(
                Icon("volume-off" if muted else "volume"),
                type="button",
                aria_label="Mute",
                aria_pressed="true" if muted else "false",
                on_click=lambda: set_muted(not muted),
                className="grid size-9 shrink-0 cursor-pointer place-items-center rounded-full text-zinc-500 dark:text-zinc-400 transition "
                "hover:bg-zinc-950/[0.05] dark:hover:bg-white/[0.06] hover:text-zinc-900 dark:hover:text-zinc-100 " + ACCENT_RING,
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
            "@container group/player relative w-full overflow-hidden rounded-2xl bg-black text-white shadow-xl ring-1 ring-zinc-950/10 dark:ring-white/[0.14] "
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
