"""Unsaved changes.

Workspace settings that are saved together. A bar appears as soon as
something differs from what was saved, says how many changes there are, and
offers Discard to go back or Save to keep them. Change a field back by hand
and the bar goes away on its own.
"""

from spidder import component, focus, state, div, form, h1, h2, p, span
from spidder.ui import Button, RadioGroup, Select, Switch, TextField, Toast

SAVED = {
    "name": "Orbit Labs",
    "slug": "orbit-labs",
    "timezone": "Europe/London",
    "week": "Monday",
    "mentions": True,
    "digest": False,
}

TIMEZONES = ["America/New_York", "America/Los_Angeles", "Europe/London", "Europe/Berlin", "Asia/Kolkata", "Asia/Tokyo"]


@component
def Section(title: str, description: str, children=None):
    return div(
        className="grid gap-4 px-5 py-6 sm:grid-cols-[13rem_1fr] sm:gap-8 sm:px-6",
        children=[
            div(
                children=[
                    h2(title, className="text-sm font-semibold text-zinc-950"),
                    p(description, className="mt-1 text-sm text-zinc-500"),
                ],
            ),
            div(className="flex flex-col gap-4", children=children),
        ],
    )


@component
def Settings():
    # What the server has, and what the form shows. The form only ever changes the draft.
    saved, set_saved = state(SAVED)
    draft, set_draft = state(SAVED)
    toast, set_toast = state(False)

    def change(key: str, value):
        set_draft({**draft, key: value})

    # Worked out again whenever either dict changes: no flag to set, and none to forget to clear.
    changes = len([key for key in draft if draft[key] != saved[key]])
    name_error = "" if draft["name"].strip() else "Give the workspace a name."

    def save():
        if changes and not name_error:
            set_saved(draft)
            set_toast(True)

    def discard():
        set_draft(saved)
        focus("workspace-name")

    return div(
        on_keydown=lambda key: discard() if key == "Escape" and changes else None,
        className="w-full max-w-3xl pb-24",
        children=[
            form(
                on_submit=save,
                className="overflow-hidden rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
                "ring-1 ring-zinc-950/[0.07]",
                children=[
                    div(
                        className="border-b border-zinc-100 px-5 py-5 sm:px-6",
                        children=[
                            h1("Workspace settings", className="text-base font-semibold tracking-tight text-zinc-950"),
                            p("These apply to everyone in Orbit Labs.", className="mt-0.5 text-sm text-zinc-500"),
                        ],
                    ),
                    div(
                        className="divide-y divide-zinc-100",
                        children=[
                            Section(
                                "General",
                                "How the workspace appears to its members.",
                                children=[
                                    TextField(draft["name"], on_input=lambda text: change("name", text), label="Workspace name",
                                              id="workspace-name", error=name_error),
                                    TextField(draft["slug"], on_input=lambda text: change("slug", text.lower().replace(" ", "-")),
                                              label="Address", hint=f"orbit.app/{draft['slug']}"),
                                ],
                            ),
                            Section(
                                "Region",
                                "Used for dates, reminders and reports.",
                                children=[
                                    Select(draft["timezone"], TIMEZONES, on_change=lambda zone: change("timezone", zone), label="Time zone"),
                                    RadioGroup(["Monday", "Sunday"], draft["week"], on_change=lambda day: change("week", day),
                                               label="Week starts on", variant="cards", columns=2),
                                ],
                            ),
                            Section(
                                "Notifications",
                                "What we email you about.",
                                children=[
                                    Switch(draft["mentions"], on_change=lambda on: change("mentions", on), label="Mentions",
                                           description="When someone mentions you in a comment."),
                                    Switch(draft["digest"], on_change=lambda on: change("digest", on), label="Weekly digest",
                                           description="A summary of the week, every Friday."),
                                ],
                            ),
                        ],
                    ),
                    # The bar: only while something differs from what was saved.
                    div(
                        role="region",
                        aria_label="Unsaved changes",
                        className="fixed inset-x-4 bottom-4 z-10 mx-auto flex max-w-lg items-center gap-3 rounded-xl bg-zinc-900 py-2.5 pr-2.5 pl-4 "
                        "text-sm text-white shadow-[0_16px_40px_-12px_rgb(0_0_0/0.45)] ring-1 ring-white/10 "
                        "transition duration-200 starting:translate-y-3 starting:opacity-0 motion-reduce:transition-none",
                        children=[
                            span(className="size-2 shrink-0 rounded-full bg-amber-400"),
                            p(f"{changes} unsaved {'change' if changes == 1 else 'changes'}", className="min-w-0 flex-1 truncate font-medium"),
                            Button("Discard", on_click=discard, variant="ghost", size="sm", className="text-zinc-300 hover:bg-white/10 hover:text-white"),
                            Button("Save changes", type="submit", variant="secondary", size="sm"),
                        ],
                    )
                    if changes
                    else None,
                ],
            ),
            Toast("Your settings are saved.", on_close=lambda: set_toast(False), seconds=3, tone="success") if toast else None,
        ],
    )
