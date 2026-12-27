"""Log in, then on to the dashboard.

A sign-in card that sends the email and password with post. While it waits,
the button says "Signing in…"; if the server says no, a sentence says why;
once it says yes, the dashboard takes the card's place, and Sign out brings
the card back.
"""

from typing import Callable

from spidder import component, state, post, focus, unique_id, code, div, form, h1, h2, p, span
from spidder.ui import Alert, Avatar, Button, Checkbox, Icon, TextField

# The one account the server knows. The demo shows it under the card, with a button that fills it in.
DEMO = {"email": "ada@example.com", "password": "analytical"}

# The panel both views sit in.
PANEL = "rounded-2xl bg-white dark:bg-zinc-900 p-6 shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10 sm:p-8"


def problem(error: str) -> str:
    """What to tell the user when signing in fails, from the server's status."""
    if error.startswith("401"):
        return "That email and password don't match. Check them and try again."
    if error.startswith("429"):
        return "Too many tries. Wait a minute, then try again."
    return f"Couldn't reach the server ({error}). Try again in a moment."


@component
def Stat(label: str, value: int, icon: str):
    return div(
        div(
            span(label),
            Icon(icon, className="text-zinc-400 dark:text-zinc-500"),
            className="flex items-center justify-between text-sm text-zinc-500 dark:text-zinc-400",
        ),
        p(str(value), className="mt-2 text-3xl font-semibold tracking-tight tabular-nums text-zinc-950 dark:text-zinc-50"),
        className="rounded-xl border border-zinc-200 dark:border-zinc-800 p-4",
    )


@component
def Dashboard(account: dict, heading: str, on_signed_out: Callable[[], None]):
    leave, leaving, leave_error = post("/api/logout", then=lambda answer: on_signed_out())
    return div(
        div(
            Avatar(account["name"], className="bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"),
            div(
                # Focus moves here on signing in, so a screen reader says where the user is now.
                h2(
                    f"Welcome back, {account['name'].split(' ')[0]}",
                    id=heading,
                    tabindex="-1",
                    className="truncate text-base font-semibold text-zinc-950 dark:text-zinc-50 outline-none",
                ),
                p(account["email"], className="truncate text-sm text-zinc-500 dark:text-zinc-400"),
                className="min-w-0 flex-1",
            ),
            Button("Sign out", on_click=lambda: leave(), variant="secondary", size="sm", icon="log-out", loading=leaving),
            className="flex items-center gap-3",
        ),
        div(
            Stat("Due today", account["tasks_due"], "clock"),
            Stat("Unread", account["unread"], "mail"),
            className="grid grid-cols-2 gap-3",
        ),
        p(
            span(className="size-1.5 rounded-full bg-emerald-500"),
            span("Signed in on this device just now"),
            className="flex items-center gap-2 text-xs text-zinc-500 dark:text-zinc-400",
        ),
        Alert("Couldn't sign you out", f"{leave_error}. Try again.", tone="error") if leave_error else None,
        className="flex w-full max-w-md flex-col gap-5 " + PANEL,
    )


@component
def Demo(on_use: Callable[[], None]):
    """The account to try, under the card, and a button that fills it in."""
    return div(
        p(
            span("Try "),
            code(DEMO["email"], className="rounded-md bg-white dark:bg-zinc-900 px-1.5 py-0.5 font-mono text-xs text-zinc-800 dark:text-zinc-200 ring-1 ring-zinc-950/10 dark:ring-white/[0.14]"),
            span(" with "),
            code(DEMO["password"], className="rounded-md bg-white dark:bg-zinc-900 px-1.5 py-0.5 font-mono text-xs text-zinc-800 dark:text-zinc-200 ring-1 ring-zinc-950/10 dark:ring-white/[0.14]"),
            className="text-center text-sm text-zinc-500 dark:text-zinc-400",
        ),
        Button("Use demo account", on_click=on_use, variant="secondary", size="sm", icon="user"),
        className="mt-6 flex flex-col items-center gap-3",
    )


@component
def Login():
    account, set_account = state(None)
    email, set_email = state("")
    password, set_password = state("")
    show, set_show = state(False)
    tried, set_tried = state(False)
    ids = unique_id("login")

    def signed_in(answer):
        set_password("")
        set_show(False)
        set_tried(False)
        set_account(answer)
        focus(f"{ids}-welcome")

    def use_demo():
        set_email(DEMO["email"])
        set_password(DEMO["password"])
        set_tried(False)
        # On to Sign in, so Enter or a click sends it.
        focus(f"{ids}-submit")

    def signed_out():
        set_account(None)
        focus(f"{ids}-password")

    send, signing_in, error = post("/api/login", then=lambda answer: signed_in(answer))

    email_error = "" if "@" in email else "Enter the email you signed up with."
    password_error = "" if password else "Enter your password."

    def submit():
        set_tried(True)
        if not email_error and not password_error:
            send({"email": email.strip(), "password": password})

    return (
        Dashboard(account, heading=f"{ids}-welcome", on_signed_out=signed_out)
        if account
        else div(
            div(
                span("O", aria_hidden="true", className="grid size-10 place-items-center rounded-xl bg-zinc-900 dark:bg-zinc-100 text-base font-semibold text-white dark:text-zinc-900 shadow-sm"),
                h1("Sign in to Orbit", className="mt-5 text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
                p("Welcome back. Enter your details to continue.", className="mt-1 text-sm text-zinc-500 dark:text-zinc-400"),
                className="mb-8 flex flex-col items-center text-center",
            ),
            form(
                TextField(
                    email, on_input=set_email, label="Email", type="email", autocomplete="username",
                    error=email_error if tried else "",
                ),
                TextField(
                    password, on_input=set_password, label="Password", type="text" if show else "password",
                    autocomplete="current-password", id=f"{ids}-password", error=password_error if tried else "",
                ),
                Checkbox(show, on_change=set_show, label="Show password"),
                Alert("Couldn't sign you in", problem(error), tone="error") if error and not signing_in else None,
                Button("Signing in…" if signing_in else "Sign in", type="submit", loading=signing_in, className="w-full", id=f"{ids}-submit"),
                on_submit=submit,
                className="flex flex-col gap-4 " + PANEL,
            ),
            Demo(on_use=use_demo),
            className="w-full max-w-sm",
        )
    )
