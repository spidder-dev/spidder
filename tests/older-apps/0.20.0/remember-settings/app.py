"""Remember settings across visits.

Preferences that are still there when you come back: every change is saved
in the browser's local storage at once, through a little JavaScript, and
read back when the page opens. What comes back is checked before it is used,
since it may be from an older version of the app, or not there at all.
"""

import json
from typing import Optional

from spidder import component, js, state, div, h1, h2, li, p, span, ul
from spidder.ui import Button, Icon, RadioGroup, Select, Slider, Switch

# storage.js is the few lines of JavaScript that reach localStorage. In your own app, save it beside
# app.py and write @js("./storage.js", ...). This recipe loads the same file from the cookbook's repository,
# so app.py runs on its own.


@js("https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@eafa55e54820e2bc18e3065742016f71bdf5a37d/apps/web/spidder/cookbook/remember-settings/storage.js", name="loadJson")
def load_json(key: str) -> Optional[dict]: ...


@js("https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@eafa55e54820e2bc18e3065742016f71bdf5a37d/apps/web/spidder/cookbook/remember-settings/storage.js", name="saveJson")
def save_json(key: str, value: dict) -> bool: ...


@js("https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@eafa55e54820e2bc18e3065742016f71bdf5a37d/apps/web/spidder/cookbook/remember-settings/storage.js", name="forget")
def forget(key: str): ...


DEFAULTS = {
    "theme": "light",
    "density": "comfortable",
    "text_size": 14,
    "start_page": "Inbox",
    "week_start": "Monday",
    "daily_summary": True,
    "sounds": False,
}

THEMES = [
    {"value": "light", "label": "Light", "description": "Dark text on white"},
    {"value": "dark", "label": "Dark", "description": "Light text on near-black"},
]
DENSITIES = [
    {"value": "comfortable", "label": "Comfortable", "description": "Room to breathe"},
    {"value": "compact", "label": "Compact", "description": "More on screen"},
]
START_PAGES = ["Inbox", "Calendar", "Projects"]
WEEK_STARTS = ["Monday", "Sunday"]

# What each setting is called on the page, to say which one was saved.
LABELS = {
    "theme": "Theme",
    "density": "Density",
    "text_size": "Text size",
    "start_page": "Start page",
    "week_start": "Week starts on",
    "daily_summary": "Daily summary",
    "sounds": "Sounds",
}
APPEARANCE = ["theme", "density", "text_size"]

MESSAGES = [
    {"from": "Grace Hopper", "subject": "Launch checklist", "time": "9:41"},
    {"from": "Alan Turing", "subject": "Re: Q1 hiring plan", "time": "8:15"},
    {"from": "Ada Lovelace", "subject": "Board deck, final", "time": "Mon"},
]


def clean(stored: Optional[dict]) -> dict:
    """The settings to use: what was stored, where it is still valid, and the defaults for the rest.

    Storage can hold anything: nothing on a first visit, a setting this version no longer has, a value
    from an older one, or text another script wrote. Each setting is taken only if it makes sense now.
    """
    if not isinstance(stored, dict):
        return dict(DEFAULTS)
    valid = {
        "theme": stored.get("theme") in [t["value"] for t in THEMES],
        "density": stored.get("density") in [d["value"] for d in DENSITIES],
        "text_size": isinstance(stored.get("text_size"), int) and 13 <= stored.get("text_size", 0) <= 17,
        "start_page": stored.get("start_page") in START_PAGES,
        "week_start": stored.get("week_start") in WEEK_STARTS,
        "daily_summary": isinstance(stored.get("daily_summary"), bool),
        "sounds": isinstance(stored.get("sounds"), bool),
    }
    return {name: stored[name] if valid[name] else DEFAULTS[name] for name in DEFAULTS}


def shown(name: str, value) -> str:
    """A setting's value the way the page says it: "Dark", "15 px", "on"."""
    if isinstance(value, bool):
        return "on" if value else "off"
    if name == "text_size":
        return f"{value} px"
    return str(value).capitalize()


@component
def Section(title: str, children: list, saved: bool = False):
    # `saved` marks the section whose setting was saved last, next to what changed.
    return div(
        className="border-t border-zinc-100 px-5 py-5 first:border-t-0 sm:px-6",
        children=[
            div(
                className="flex items-center justify-between gap-3",
                children=[
                    h2(title, className="text-sm font-semibold text-zinc-950"),
                    span(
                        className="inline-flex items-center gap-1 text-xs font-medium text-emerald-700",
                        children=[Icon("check", size="sm"), span("Saved")],
                    )
                    if saved
                    else None,
                ],
            ),
            div(className="mt-4 flex flex-col gap-5", children=children),
        ],
    )


@component
def Preview(prefs: dict):
    """A small inbox drawn with the settings, so each change shows at once."""
    dark = prefs["theme"] == "dark"
    compact = prefs["density"] == "compact"
    return div(
        aria_label="Preview",
        role="img",
        className="overflow-hidden rounded-xl ring-1 transition-colors "
        + ("bg-zinc-950 text-zinc-100 ring-white/10" if dark else "bg-white text-zinc-900 ring-zinc-950/10"),
        style=f"font-size: {prefs['text_size']}px",
        children=[
            div(
                className="flex items-center justify-between border-b px-4 py-2.5 "
                + ("border-white/10" if dark else "border-zinc-100"),
                children=[
                    span(prefs["start_page"], className="font-semibold"),
                    span(
                        "Week of Mon 21" if prefs["week_start"] == "Monday" else "Week of Sun 20",
                        className="text-[0.8em] " + ("text-zinc-400" if dark else "text-zinc-500"),
                    ),
                ],
            ),
            ul(
                className="divide-y " + ("divide-white/10" if dark else "divide-zinc-100"),
                children=[
                    li(
                        key=m["subject"],
                        className="px-4 " + ("py-1.5" if compact else "py-3"),
                        children=[
                            div(
                                className="flex items-baseline justify-between gap-3",
                                children=[
                                    span(m["from"], className="truncate font-medium"),
                                    span(m["time"], className="text-[0.8em] " + ("text-zinc-500" if dark else "text-zinc-400")),
                                ],
                            ),
                            p(m["subject"], className="truncate " + ("text-zinc-400" if dark else "text-zinc-500")),
                        ],
                    )
                    for m in MESSAGES
                ],
            ),
        ],
    )


@component
def Preferences(store: str = "orbit.preferences.v1"):
    # `store` is the name the settings are kept under. The ".v1" lets a later version start afresh rather than
    # misread old data; tests pass names of their own, so they don't share one.
    stored = load_json(store)
    prefs, set_prefs = state(clean(stored))
    # What is in storage now, to show it, and what the last save did, for the line under the title.
    kept, set_kept = state(stored if isinstance(stored, dict) else None)
    status, set_status = state("restored" if isinstance(stored, dict) else "defaults")
    # The setting changed last, so the page can say which one was saved.
    last, set_last = state("")

    def change(name: str, value):
        new = {**prefs, name: value}
        set_prefs(new)
        set_last(name)
        if save_json(store, new):
            set_kept(new)
            set_status("saved")
        else:
            set_status("failed")

    def reset():
        set_prefs(dict(DEFAULTS))
        forget(store)
        set_kept(None)
        set_status("reset")

    changed = len([name for name in DEFAULTS if prefs[name] != DEFAULTS[name]])
    # Says which setting was saved and what to, so the line changes with every save.
    if status == "saved":
        note = f"{LABELS[last]} saved: {shown(last, prefs[last])}."
    elif status == "failed":
        note = "This browser won't let the page save. Your changes last until you leave."
    elif status == "reset":
        note = "Back to the defaults."
    elif status == "restored":
        note = "Restored from your last visit."
    else:
        note = "Using the defaults."
    saved_here = status == "saved" and last in APPEARANCE

    return div(
        className="w-full max-w-4xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="flex flex-wrap items-center gap-x-4 gap-y-3 border-b border-zinc-100 px-5 py-5 sm:px-6",
                children=[
                    div(
                        className="min-w-0 flex-1",
                        children=[
                            h1("Preferences", className="text-base font-semibold tracking-tight text-zinc-950"),
                            p(
                                role="status",
                                className="mt-1 flex items-center gap-1.5 text-sm "
                                + ("text-amber-700" if status == "failed" else "text-zinc-500"),
                                children=[
                                    Icon("warning" if status == "failed" else "check", size="sm"),
                                    span(note),
                                ],
                            ),
                        ],
                    ),
                    Button(
                        "Reset to defaults",
                        on_click=reset,
                        variant="secondary",
                        size="sm",
                        disabled=changed == 0,
                    ),
                ],
            ),
            div(
                className="grid md:grid-cols-[minmax(0,1fr)_300px]",
                children=[
                    div(
                        children=[
                            Section(
                                "Appearance",
                                saved=saved_here,
                                children=[
                                    RadioGroup(
                                        THEMES, prefs["theme"], on_change=lambda v: change("theme", v),
                                        label="Theme", variant="cards", columns=2,
                                    ),
                                    RadioGroup(
                                        DENSITIES, prefs["density"], on_change=lambda v: change("density", v),
                                        label="Density", variant="cards", columns=2,
                                    ),
                                    Slider(
                                        prefs["text_size"], on_input=lambda v: change("text_size", int(v)),
                                        label="Text size", min=13, max=17, step=1, suffix=" px",
                                    ),
                                ],
                            ),
                            Section(
                                "Calendar and mail",
                                saved=status == "saved" and not saved_here,
                                children=[
                                    div(
                                        className="grid gap-4 sm:grid-cols-2",
                                        children=[
                                            Select(prefs["start_page"], START_PAGES,
                                                   on_change=lambda v: change("start_page", v), label="Start page"),
                                            Select(prefs["week_start"], WEEK_STARTS,
                                                   on_change=lambda v: change("week_start", v), label="Week starts on"),
                                        ],
                                    ),
                                    Switch(prefs["daily_summary"], on_change=lambda v: change("daily_summary", v),
                                           label="Daily summary",
                                           description="An email at 8:00 with what's due today."),
                                    Switch(prefs["sounds"], on_change=lambda v: change("sounds", v),
                                           label="Sounds", description="A soft chime when a message arrives."),
                                ],
                            ),
                        ],
                    ),
                    div(
                        className="border-t border-zinc-100 bg-zinc-50/70 px-5 py-5 md:border-t-0 md:border-l sm:px-6",
                        children=[
                            h2("Preview", className="text-sm font-semibold text-zinc-950"),
                            p("How your inbox looks with these settings.", className="mt-1 text-sm text-zinc-500"),
                            div(className="mt-4", children=[Preview(prefs)]),
                            h2("In local storage", className="mt-6 text-sm font-semibold text-zinc-950"),
                            p(
                                className="mt-1 text-sm text-zinc-500",
                                children=[span("Under "), span(store, className="font-mono text-[13px] text-zinc-700")],
                            ),
                            div(
                                className="mt-3 overflow-x-auto rounded-lg bg-white px-3 py-2.5 font-mono text-xs leading-5 "
                                "text-zinc-700 ring-1 ring-zinc-950/10",
                                children=[
                                    p(json.dumps(kept, indent=2), className="whitespace-pre") if kept
                                    else p("Nothing yet: change a setting.", className="font-sans text-zinc-500"),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
