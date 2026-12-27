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
PANEL = "rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]"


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
        aria_label="Progress",
        className="flex items-center gap-2",
        children=[
            li(
                aria_current="step" if i == current else None,
                className="flex items-center gap-2 " + ("flex-1" if i < len(STEPS) - 1 else ""),
                children=[
                    span(
                        className="grid size-7 shrink-0 place-items-center rounded-full text-xs font-semibold "
                        + (
                            "bg-zinc-900 text-white"
                            if i < current
                            else "bg-zinc-900 text-white ring-4 ring-zinc-900/10"
                            if i == current
                            else "bg-white text-zinc-500 ring-1 ring-inset ring-zinc-300"
                        ),
                        children=[Icon("check", size="sm") if i < current else span(str(i + 1))],
                    ),
                    span(
                        title,
                        # On a phone only the current step is named; the numbers say where the others are.
                        className="text-sm " + ("font-medium text-zinc-950" if i == current else "hidden text-zinc-500 sm:inline"),
                    ),
                    span(
                        "(done)" if i < current else "",
                        className="sr-only",
                    ),
                    span(aria_hidden="true", className="mx-1 h-px flex-1 " + ("bg-zinc-900" if i < current else "bg-zinc-200"))
                    if i < len(STEPS) - 1
                    else None,
                ],
                key=title,
            )
            for i, title in enumerate(STEPS)
        ],
    )


@component
def Row(term: str, value: str, step: int, on_edit):
    return div(
        className="flex items-start justify-between gap-4 py-3",
        children=[
            div(
                className="min-w-0",
                children=[
                    dt(term, className="text-xs text-zinc-500"),
                    dd(value, className="mt-0.5 text-sm font-medium break-words text-zinc-950"),
                ],
            ),
            button(
                "Edit",
                type="button",
                aria_label=f"Edit {term.lower()}",
                on_click=lambda: on_edit(step),
                className="shrink-0 rounded-md px-2 py-1 text-sm font-medium text-zinc-600 hover:bg-zinc-100 "
                "hover:text-zinc-950 focus-visible:outline-2 focus-visible:outline-zinc-900",
            ),
        ],
    )


@component
def Done(name: str, address: str, on_restart):
    return div(
        className="flex flex-col items-center px-6 py-14 text-center sm:px-10 " + PANEL,
        children=[
            div(
                className="grid size-12 place-items-center rounded-full bg-zinc-900 text-white ring-8 ring-zinc-100",
                children=[Icon("check", size="lg")],
            ),
            h2(f"{name.strip()} is ready", className="mt-6 text-xl font-semibold tracking-tight text-zinc-950"),
            p(
                children=[span("Your team can find it at "), span(f"orbit.app/{address}", className="font-medium text-zinc-950"), span(".")],
                className="mt-1.5 text-sm text-zinc-500",
            ),
            Button("Set up another", on_click=on_restart, variant="secondary", className="mt-8"),
        ],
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
        className="w-full max-w-xl",
        children=[
            div(
                id=f"{ids}-done",
                tabindex="-1",
                className="outline-none",
                children=[Done(name, url, on_restart=restart)],
            )
            if done
            else form(
                on_submit=next_step,
                className=PANEL,
                children=[
                    div(
                        className="border-b border-zinc-100 px-6 pt-6 pb-5 sm:px-8",
                        children=[
                            p("New workspace", className="text-sm text-zinc-500"),
                            h1("Set up your team's home in Orbit", className="mt-0.5 text-lg font-semibold tracking-tight text-zinc-950"),
                            div(className="mt-5", children=[Steps(step)]),
                        ],
                    ),
                    div(
                        className="flex flex-col gap-5 px-6 py-6 sm:px-8",
                        children=[
                            h2(
                                ["Name your workspace", "Pick a plan", "Check and create"][step],
                                id=f"{ids}-heading",
                                tabindex="-1",
                                className="text-base font-semibold text-zinc-950 outline-none",
                            ),
                            # One step's fields at a time. The others are gone from the page, but their values are
                            # state up here, so Back finds them as they were.
                            div(
                                className="flex flex-col gap-5",
                                children=[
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
                                ],
                            )
                            if step == 0
                            else div(
                                className="flex flex-col gap-5",
                                children=[
                                    RadioGroup(PLANS, plan, on_change=set_plan, label="Plan", variant="cards"),
                                    div(
                                        className="flex items-center justify-between rounded-lg bg-zinc-50 px-4 py-3",
                                        children=[
                                            p(
                                                children=[
                                                    span("Pay yearly", className="block text-sm font-medium text-zinc-950"),
                                                    span("Two months free.", className="block text-xs text-zinc-500"),
                                                ]
                                            ),
                                            div(
                                                role="group",
                                                aria_label="Billing",
                                                className="flex rounded-lg bg-white p-0.5 ring-1 ring-zinc-950/10",
                                                children=[
                                                    button(
                                                        choice,
                                                        type="button",
                                                        aria_pressed="true" if yearly == (choice == "Yearly") else "false",
                                                        on_click=lambda: set_yearly(choice == "Yearly"),
                                                        className="rounded-md px-3 py-1 text-sm font-medium "
                                                        + ("bg-zinc-900 text-white" if yearly == (choice == "Yearly") else "text-zinc-600 hover:text-zinc-950"),
                                                        key=choice,
                                                    )
                                                    for choice in ["Monthly", "Yearly"]
                                                ],
                                            ),
                                        ],
                                    ),
                                    div(
                                        id=f"{ids}-plan",
                                        tabindex="-1",
                                        className="outline-none",
                                        children=[Alert("This plan is too small", shown["plan"], tone="error")],
                                    )
                                    if shown.get("plan", "")
                                    else None,
                                ],
                            )
                            if step == 1
                            else dl(
                                className="divide-y divide-zinc-100 rounded-xl border border-zinc-200 px-4",
                                children=[
                                    Row("Workspace name", name.strip(), 0, on_edit=go),
                                    Row("Web address", f"orbit.app/{url}", 0, on_edit=go),
                                    Row("Team size", size, 0, on_edit=go),
                                    Row("Plan", [choice["label"] for choice in PLANS if choice["value"] == plan][0], 1, on_edit=go),
                                    Row("Price", price(plan, yearly), 1, on_edit=go),
                                ],
                            ),
                        ],
                    ),
                    div(
                        className="flex items-center justify-between gap-3 rounded-b-2xl border-t border-zinc-100 bg-zinc-50/70 px-6 py-4 sm:px-8",
                        children=[
                            Button("Back", on_click=lambda: go(step - 1), variant="ghost", icon="chevron-left")
                            if step > 0
                            else p(f"Step 1 of {len(STEPS)}", className="text-sm text-zinc-500"),
                            Button(
                                "Create workspace" if step == len(STEPS) - 1 else "Next",
                                type="submit",
                                end_icon="" if step == len(STEPS) - 1 else "chevron-right",
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
