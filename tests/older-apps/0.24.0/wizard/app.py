"""Multi-step form.

Set up a workspace in three steps: name it, pick a plan, then check it all
before you create it. Back and Next keep everything you typed, each step
checks its own fields before it lets you go on, and the review can send you
back to any step.
"""

from spidder import component, state, focus, unique_id, button, dd, div, dl, dt, form, h1, h2, li, ol, p, span
from spidder.ui import Alert, Button, Icon, RadioGroup, Select, TextField

STEPS = ["Workspace", "Plan", "Review"]

SIZES = ["Just me", "2 to 5", "6 to 20", "21 to 100", "More than 100"]

PLANS = [
    {"value": "starter", "label": "Starter", "description": "Up to 5 people. Free, for good."},
    {"value": "team", "label": "Team", "description": "Up to 100 people, guests and timelines. $8 a person each month."},
    {"value": "business", "label": "Business", "description": "No limit on people, single sign-on and an audit log. $15 a person each month."},
]

PRICES = {"starter": 0, "team": 8, "business": 15}

# The panel the form sits in.
PANEL = "rounded-2xl bg-white dark:bg-zinc-900 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10"


def slug(name: str) -> str:
    """A web address made from a name: "Acme Inc." becomes "acme-inc"."""
    out = ""
    for char in name.lower().strip():
        if char.isalnum():
            out += char
        elif out and not out.endswith("-"):
            out += "-"
    return out.strip("-")


def name_error(name: str) -> str:
    return "" if name.strip() else "Give your workspace a name."


def address_error(address: str) -> str:
    if len(address) < 3:
        return "Use at least 3 characters."
    if not all([char.isalnum() or char == "-" for char in address]) or address != address.lower():
        return "Use lowercase letters, numbers and dashes."
    return ""


def plan_error(plan: str, size: str) -> str:
    """A rule that reads two steps: Starter is for up to 5 people."""
    if plan == "starter" and SIZES.index(size) > 1:
        return f"Starter is for up to 5 people, and you said {size.lower()}. Pick Team or Business, or change the team size."
    return ""


def price(plan: str, yearly: bool) -> str:
    if PRICES[plan] == 0:
        return "Free"
    if yearly:
        return f"${PRICES[plan] * 10} a person each year, two months free"
    return f"${PRICES[plan]} a person each month"


@component
def Steps(current: int):
    """Where you are: a numbered line of steps, the finished ones ticked."""
    return ol(
        [
            li(
                span(
                    Icon("check", size="sm") if i < current else span(str(i + 1)),
                    className="grid size-7 shrink-0 place-items-center rounded-full text-xs font-semibold "
                    + (
                        "bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900"
                        if i < current
                        else "bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900 ring-4 ring-zinc-900/10 dark:ring-white/10"
                        if i == current
                        else "bg-white dark:bg-zinc-900 text-zinc-500 dark:text-zinc-400 ring-1 ring-inset ring-zinc-300 dark:ring-zinc-700"
                    ),
                ),
                span(
                    title,
                    # On a phone only the current step is named; the numbers say where the others are.
                    className="text-sm " + ("font-medium text-zinc-950 dark:text-zinc-50" if i == current else "hidden text-zinc-500 dark:text-zinc-400 sm:inline"),
                ),
                span(
                    "(done)" if i < current else "",
                    className="sr-only",
                ),
                span(aria_hidden="true", className="mx-1 h-px flex-1 " + ("bg-zinc-900 dark:bg-zinc-100" if i < current else "bg-zinc-200 dark:bg-zinc-700"))
                if i < len(STEPS) - 1
                else None,
                aria_current="step" if i == current else None,
                className="flex items-center gap-2 " + ("flex-1" if i < len(STEPS) - 1 else ""),
                key=title,
            )
            for i, title in enumerate(STEPS)
        ],
        aria_label="Progress",
        className="flex items-center gap-2",
    )


@component
def Row(term: str, value: str, step: int, on_edit):
    return div(
        div(
            dt(term, className="text-xs text-zinc-500 dark:text-zinc-400"),
            dd(value, className="mt-0.5 text-sm font-medium break-words text-zinc-950 dark:text-zinc-50"),
            className="min-w-0",
        ),
        button(
            "Edit",
            type="button",
            aria_label=f"Edit {term.lower()}",
            on_click=lambda: on_edit(step),
            className="shrink-0 rounded-md px-2 py-1 text-sm font-medium text-zinc-600 dark:text-zinc-400 hover:bg-zinc-100 dark:hover:bg-zinc-800 "
            "hover:text-zinc-950 dark:hover:text-zinc-50 focus-visible:outline-2 focus-visible:outline-zinc-900 dark:focus-visible:outline-zinc-100",
        ),
        className="flex items-start justify-between gap-4 py-3",
    )


@component
def Done(name: str, address: str, on_restart):
    return div(
        div(
            Icon("check", size="lg"),
            className="grid size-12 place-items-center rounded-full bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900 ring-8 ring-zinc-100 dark:ring-zinc-800",
        ),
        h2(f"{name.strip()} is ready", className="mt-6 text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
        p(
            span("Your team can find it at "),
            span(f"orbit.app/{address}", className="font-medium text-zinc-950 dark:text-zinc-50"),
            span("."),
            className="mt-1.5 text-sm text-zinc-500 dark:text-zinc-400",
        ),
        Button("Set up another", on_click=on_restart, variant="secondary", className="mt-8"),
        className="flex flex-col items-center px-6 py-14 text-center sm:px-10 " + PANEL,
    )


@component
def NewWorkspace():
    step, set_step = state(0)
    name, set_name = state("")
    address, set_address = state("")
    edited, set_edited = state(False)  # typed an address of their own, so it no longer follows the name
    size, set_size = state(SIZES[1])
    plan, set_plan = state("team")
    yearly, set_yearly = state(False)
    tried, set_tried = state(set())  # the steps where Next was pressed with something to fix
    done, set_done = state(False)
    ids = unique_id("workspace")

    url = address if edited else slug(name)
    errors = [
        {"name": name_error(name), "address": address_error(url)},
        {"plan": plan_error(plan, size)},
        {},
    ]
    shown = errors[step] if step in tried else {}

    def go(to):
        set_step(to)
        focus(f"{ids}-heading")

    def type_address(text):
        set_address(text)
        set_edited(True)

    def next_step():
        problems = [field for field, error in errors[step].items() if error]
        if problems:
            set_tried(tried | {step})
            focus(f"{ids}-{problems[0]}")
        elif step == len(STEPS) - 1:
            set_done(True)
            focus(f"{ids}-done")
        else:
            go(step + 1)

    def restart():
        set_name("")
        set_address("")
        set_edited(False)
        set_size(SIZES[1])
        set_plan("team")
        set_yearly(False)
        set_tried(set())
        set_done(False)
        go(0)

    return div(
        div(
            Done(name, url, on_restart=restart),
            id=f"{ids}-done",
            tabindex="-1",
            className="outline-none",
        )
        if done
        else form(
            div(
                p("New workspace", className="text-sm text-zinc-500 dark:text-zinc-400"),
                h1("Set up your team's home in Orbit", className="mt-0.5 text-lg font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                div(Steps(step), className="mt-5"),
                className="border-b border-zinc-100 dark:border-zinc-800 px-6 pt-6 pb-5 sm:px-8",
            ),
            div(
                h2(
                    ["Name your workspace", "Pick a plan", "Check and create"][step],
                    id=f"{ids}-heading",
                    tabindex="-1",
                    className="text-base font-semibold text-zinc-950 dark:text-zinc-50 outline-none",
                ),
                # One step's fields at a time. The others are gone from the page, but their values are
                # state up here, so Back finds them as they were.
                div(
                    TextField(
                        name, on_input=set_name, label="Workspace name", placeholder="Acme Inc.",
                        autocomplete="organization", id=f"{ids}-name", error=shown.get("name", ""),
                        hint="Usually your company's or team's name.",
                    ),
                    TextField(
                        url, on_input=type_address, label="Web address", placeholder="acme",
                        autocomplete="off", id=f"{ids}-address", error=shown.get("address", ""),
                        hint=f"orbit.app/{url}" if url else "Made from the name until you change it.",
                    ),
                    Select(size, SIZES, on_change=set_size, label="How many people will use it?"),
                    className="flex flex-col gap-5",
                )
                if step == 0
                else div(
                    RadioGroup(PLANS, plan, on_change=set_plan, label="Plan", variant="cards"),
                    div(
                        p(
                            span("Pay yearly", className="block text-sm font-medium text-zinc-950 dark:text-zinc-50"),
                            span("Two months free.", className="block text-xs text-zinc-500 dark:text-zinc-400"),
                        ),
                        div(
                            [
                                button(
                                    choice,
                                    type="button",
                                    aria_pressed="true" if yearly == (choice == "Yearly") else "false",
                                    on_click=lambda: set_yearly(choice == "Yearly"),
                                    className="rounded-md px-3 py-1 text-sm font-medium "
                                    + ("bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900" if yearly == (choice == "Yearly") else "text-zinc-600 dark:text-zinc-400 hover:text-zinc-950 dark:hover:text-zinc-50"),
                                    key=choice,
                                )
                                for choice in ["Monthly", "Yearly"]
                            ],
                            role="group",
                            aria_label="Billing",
                            className="flex rounded-lg bg-white dark:bg-zinc-900 p-0.5 ring-1 ring-zinc-950/10 dark:ring-white/[0.14]",
                        ),
                        className="flex items-center justify-between rounded-lg bg-zinc-50 dark:bg-zinc-800/50 px-4 py-3",
                    ),
                    div(
                        Alert("This plan is too small", shown["plan"], tone="error"),
                        id=f"{ids}-plan",
                        tabindex="-1",
                        className="outline-none",
                    )
                    if shown.get("plan", "")
                    else None,
                    className="flex flex-col gap-5",
                )
                if step == 1
                else dl(
                    Row("Workspace name", name.strip(), 0, on_edit=go),
                    Row("Web address", f"orbit.app/{url}", 0, on_edit=go),
                    Row("Team size", size, 0, on_edit=go),
                    Row("Plan", [choice["label"] for choice in PLANS if choice["value"] == plan][0], 1, on_edit=go),
                    Row("Price", price(plan, yearly), 1, on_edit=go),
                    className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl border border-zinc-200 dark:border-zinc-800 px-4",
                ),
                className="flex flex-col gap-5 px-6 py-6 sm:px-8",
            ),
            div(
                Button("Back", on_click=lambda: go(step - 1), variant="ghost", icon="chevron-left")
                if step > 0
                else p(f"Step 1 of {len(STEPS)}", className="text-sm text-zinc-500 dark:text-zinc-400"),
                Button(
                    "Create workspace" if step == len(STEPS) - 1 else "Next",
                    type="submit",
                    end_icon="" if step == len(STEPS) - 1 else "chevron-right",
                ),
                className="flex items-center justify-between gap-3 rounded-b-2xl border-t border-zinc-100 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-800/35 px-6 py-4 sm:px-8",
            ),
            on_submit=next_step,
            className=PANEL,
        ),
        className="w-full max-w-xl",
    )
