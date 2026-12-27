"""A light/dark switch.

An Appearance setting with a picture of each theme to pick from, and the
sun-and-moon button in its corner that does the same. Both read theme(), so
each shows what the other picked, and the choice is kept for the next visit.
"""

from spidder import component, div, fieldset, h1, input, label, legend, p, set_theme, span, theme
from spidder.ui import Icon, ThemeToggle

# Each theme's picture is drawn in that theme's own colours, so it shows the theme whatever the page is in.
THEMES = [
    {"value": "light", "label": "Light", "window": "bg-white ring-zinc-950/10", "bar": "bg-zinc-300", "line": "bg-zinc-200"},
    {"value": "dark", "label": "Dark", "window": "bg-zinc-900 ring-white/10", "bar": "bg-zinc-600", "line": "bg-zinc-700"},
]


@component
def Picture(look: dict):
    return span(
        span(className="block h-2 w-10 rounded-full " + look["bar"]),
        span(className="mt-2.5 block h-1.5 w-20 rounded-full " + look["line"]),
        span(className="mt-1.5 block h-1.5 w-14 rounded-full " + look["line"]),
        aria_hidden="true",
        className="block rounded-lg p-3.5 ring-1 " + look["window"],
    )


@component
def Tile(look: dict):
    picked = theme() == look["value"]
    return label(
        input(
            type="radio",
            name="theme",
            value=look["value"],
            checked=picked,
            on_change=lambda _: set_theme(look["value"]),
            className="peer sr-only",
        ),
        Picture(look),
        span(
            span(look["label"]),
            Icon("check", size="sm") if picked else None,
            className="mt-2.5 flex h-5 items-center justify-between text-sm font-medium text-zinc-950 dark:text-zinc-50",
        ),
        className="cursor-pointer rounded-xl p-2.5 transition "
        "has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-zinc-900 "
        "dark:has-focus-visible:outline-zinc-100 "
        + ("ring-2 ring-zinc-900 dark:ring-zinc-100" if picked
           else "ring-1 ring-zinc-200 hover:ring-zinc-300 dark:ring-zinc-700 dark:hover:ring-zinc-600"),
    )


@component
def Appearance():
    return div(
        div(
            div(
                h1("Appearance", className="text-base font-semibold text-zinc-950 dark:text-zinc-50"),
                p(
                    "Choose how Orbit looks to you. Your choice is kept in this browser.",
                    className="mt-1 text-sm text-zinc-500 dark:text-zinc-400",
                ),
            ),
            ThemeToggle(),
            className="flex items-start justify-between gap-4",
        ),
        fieldset(
            legend("Theme", className="sr-only"),
            div([Tile(look, key=look["value"]) for look in THEMES], className="grid grid-cols-2 gap-3"),
            className="mt-5",
        ),
        p(f"Showing the {theme()} theme.", role="status", className="mt-4 text-sm text-zinc-500 dark:text-zinc-400"),
        className="w-full max-w-md rounded-2xl bg-white p-6 ring-1 ring-zinc-950/[0.07] dark:bg-zinc-900 dark:ring-white/10 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] dark:shadow-black/60",
    )
