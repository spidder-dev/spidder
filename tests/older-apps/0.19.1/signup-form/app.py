"""Signup form with validation.

Each field shows its error once you leave it, and submitting too early says how
many fields are left to fix.
"""

from spidder import component, state, div, form, h1, p, ul, li, span
from spidder.ui import Alert, Avatar, Button, Checkbox, Icon, TextField

# What the product gives you, beside the form.
PERKS = ["Unlimited projects and tasks", "Invite your whole team", "Cancel any time, keep your data"]


def name_error(name: str) -> str:
    return "" if name.strip() else "Enter your name."


def email_error(email: str) -> str:
    if not email:
        return "Enter your email address."
    parts = email.split("@")
    if len(parts) != 2 or not parts[0] or "." not in parts[1] or " " in email:
        return "Enter an email like ada@example.com."
    return ""


def password_rules(password: str) -> list:
    return [
        ("At least 8 characters", len(password) >= 8),
        ("A letter", password.lower() != password.upper()),
        ("A number", any([c.isdigit() for c in password])),
    ]


def password_error(password: str) -> str:
    return "" if all([met for _, met in password_rules(password)]) else "Choose a stronger password."


def visible(errors: dict, left: set, tried: bool) -> dict:
    """The errors to show: a field's once the user has left it, all of them once they try to submit."""
    shown = {}
    for field, error in errors.items():
        shown[field] = error if tried or field in left else ""
    return shown


@component
def Rule(text: str, met: bool, flagged: bool):
    return li(
        className="flex items-center gap-2 "
        + ("text-emerald-700" if met else "font-medium text-red-600" if flagged else "text-zinc-500"),
        children=[Icon("check" if met else "x" if flagged else "minus", size="sm"), span(text)],
    )


@component
def Welcome(name: str, email: str, on_restart):
    return div(
        className="flex flex-1 flex-col items-center justify-center py-10 text-center",
        children=[
            div(
                className="flex size-12 items-center justify-center rounded-full bg-zinc-900 text-white ring-8 ring-zinc-100",
                children=[Icon("check", size="lg")],
            ),
            p(f"Welcome aboard, {name.split()[0]}!", className="mt-6 text-xl font-semibold tracking-tight text-zinc-950"),
            p(f"We sent a confirmation link to {email}.", className="mt-1.5 text-sm text-zinc-500"),
            Button("Start over", on_click=on_restart, variant="secondary", className="mt-8"),
        ],
    )


@component
def Pitch():
    """The dark half of the card: what signing up gets you. Hidden on a phone, where the form needs the room."""
    return div(
        className="relative hidden flex-col justify-between overflow-hidden bg-zinc-950 p-10 text-white md:flex",
        children=[
            # A faint grid of dots behind it all.
            div(
                aria_hidden="true",
                className="absolute inset-0 bg-[radial-gradient(rgb(255_255_255/0.09)_1px,transparent_1px)] "
                "[background-size:18px_18px] [mask-image:linear-gradient(to_bottom,black,transparent)]",
            ),
            div(
                className="relative flex items-center gap-2.5 text-sm font-semibold",
                children=[span("O", aria_hidden="true", className="grid size-7 place-items-center rounded-md bg-white text-zinc-950"), span("Orbit")],
            ),
            div(
                className="relative",
                children=[
                    p("Plan, track and ship, with everyone on the same page.", className="text-2xl font-semibold tracking-tight text-balance"),
                    ul(
                        className="mt-6 flex flex-col gap-3 text-sm text-zinc-300",
                        children=[
                            li(
                                className="flex items-center gap-3",
                                children=[span(className="grid size-5 place-items-center rounded-full bg-white/10 text-white", children=[Icon("check", size="sm")]), span(perk)],
                                key=perk,
                            )
                            for perk in PERKS
                        ],
                    ),
                ],
            ),
            div(
                className="relative flex items-center gap-3 border-t border-white/10 pt-6",
                children=[
                    Avatar("Grace Hopper", size="sm", className="bg-none bg-white/10 text-white shadow-none ring-white/10"),
                    p(
                        children=[
                            span("“We moved the whole team over in an afternoon.”", className="block text-sm text-zinc-200"),
                            span("Grace Hopper, Engineering manager", className="block text-xs text-zinc-400"),
                        ]
                    ),
                ],
            ),
        ],
    )


@component
def SignupForm():
    name, set_name = state("")
    email, set_email = state("")
    password, set_password = state("")
    agreed, set_agreed = state(False)
    left, set_left = state(set())  # the fields the user has been in and left
    tried, set_tried = state(False)  # pressed "Create account" at least once
    done, set_done = state(False)

    errors = {
        "name": name_error(name),
        "email": email_error(email),
        "password": password_error(password),
        "terms": "" if agreed else "Accept the terms to continue.",
    }
    shown = visible(errors, left, tried)
    count = len([error for error in errors.values() if error])

    def leave(field):
        set_left(left | {field})

    def submit():
        set_tried(True)
        set_done(count == 0)

    def restart():
        set_name("")
        set_email("")
        set_password("")
        set_agreed(False)
        set_left(set())
        set_tried(False)
        set_done(False)

    return div(
        className="grid w-full max-w-4xl overflow-hidden rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
        "ring-1 ring-zinc-950/[0.07] md:grid-cols-2",
        children=[
            div(
                className="flex flex-col p-6 sm:p-10",
                children=[
                    Welcome(name, email, on_restart=restart)
                    if done
                    else div(
                        children=[
                            h1("Create your account", className="text-xl font-semibold tracking-tight text-zinc-950"),
                            p("Free for 14 days. No card needed.", className="mt-1 mb-6 text-sm text-zinc-500"),
                            form(
                                on_submit=submit,
                                className="flex flex-col gap-4",
                                children=[
                                    Alert(
                                        "Check your details",
                                        f"{count} {'field needs' if count == 1 else 'fields need'} your attention.",
                                        tone="error",
                                    )
                                    if tried and count
                                    else None,
                                    TextField(
                                        name, on_input=set_name, label="Full name", placeholder="Ada Lovelace", autocomplete="name",
                                        hint="First and last name.", error=shown["name"], on_blur=lambda: leave("name"),
                                    ),
                                    TextField(
                                        email, on_input=set_email, label="Email", type="email", icon="mail", autocomplete="email",
                                        placeholder="ada@example.com", hint="We'll send a confirmation link.", error=shown["email"],
                                        on_blur=lambda: leave("email"),
                                    ),
                                    div(
                                        children=[
                                            TextField(
                                                password, on_input=set_password, label="Password", type="password",
                                                autocomplete="new-password", on_blur=lambda: leave("password"),
                                            ),
                                            # The rules turn red in place of an error line, so nothing below moves.
                                            ul(
                                                className="mt-2 flex flex-col gap-1 text-xs",
                                                children=[Rule(text, met, shown["password"] != "") for text, met in password_rules(password)],
                                            ),
                                        ],
                                    ),
                                    div(
                                        children=[
                                            Checkbox(agreed, on_change=set_agreed, label="I agree to the terms and privacy policy"),
                                            p(
                                                className="mt-1.5 flex items-center gap-1.5 text-xs font-medium text-red-600",
                                                children=[Icon("error", size="sm"), span(shown["terms"])],
                                            )
                                            if shown["terms"]
                                            else None,
                                        ]
                                    ),
                                    Button("Create account", type="submit", className="mt-1 w-full"),
                                ],
                            ),
                        ]
                    ),
                ],
            ),
            Pitch(),
        ],
    )
