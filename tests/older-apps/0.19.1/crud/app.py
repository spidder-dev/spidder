"""Create, edit and delete.

A list on a server you can add to, edit in place and delete from, with post,
put and delete. The list is fetched again after each change, so it always
shows what the server holds.
"""

from typing import Callable

from spidder import component, state, fetch, post, put, delete, focus, unique_id, div, form, h1, p, span, ul, li
from spidder.ui import Avatar, Button, Icon, TextField


def problem(error: str) -> str:
    """What to tell the user about a failed request: the server's status, in words."""
    if error.startswith("409"):
        return "That email is already on the list."
    if error.startswith("404"):
        return "Someone else deleted this contact."
    if error.startswith("422"):
        return "The server didn't accept that. Check the name and email."
    return f"That didn't go through ({error}). Try again."


def email_ok(email: str) -> bool:
    parts = email.split("@")
    return len(parts) == 2 and parts[0] != "" and "." in parts[1]


@component
def ContactRow(contact: dict, on_changed: Callable[[], None]):
    row = unique_id("contact")
    editing, set_editing = state(False)
    name, set_name = state(contact["name"])
    email, set_email = state(contact["email"])

    # Each row saves and deletes at its own address.
    save, saving, save_error = put(f"/api/contacts/{contact['id']}", then=lambda saved: done())
    remove, removing, remove_error = delete(f"/api/contacts/{contact['id']}", then=lambda gone: on_changed())
    error = save_error or remove_error

    def edit():
        set_name(contact["name"])
        set_email(contact["email"])
        set_editing(True)
        focus(f"{row}-name")

    def cancel():
        set_editing(False)
        focus(row)

    def done():
        set_editing(False)
        focus(row)
        on_changed()

    def submit():
        if name.strip() and email_ok(email):
            save({"name": name.strip(), "email": email.strip()})

    return li(
        className="px-5 py-3 sm:px-6 " + ("bg-zinc-50/80" if editing else ""),
        children=[
            form(
                on_submit=submit,
                className="flex flex-col gap-3",
                children=[
                    div(
                        className="grid gap-3 sm:grid-cols-2",
                        children=[
                            TextField(name, on_input=set_name, label="Name", id=f"{row}-name", error="" if name.strip() else "Enter a name."),
                            TextField(email, on_input=set_email, label="Email", type="email", error="" if email_ok(email) else "Enter an email like ada@example.com."),
                        ],
                    ),
                    div(
                        className="flex justify-end gap-2",
                        children=[
                            Button("Cancel", on_click=cancel, variant="ghost", size="sm"),
                            Button("Save", type="submit", size="sm", icon="check", loading=saving),
                        ],
                    ),
                ],
            )
            if editing
            else div(
                # Focus comes back here after Cancel or Save, so the next Tab reaches Edit again.
                id=row,
                tabindex="-1",
                className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-accent/50",
                children=[
                    Avatar(contact["name"], size="sm", className="bg-none bg-zinc-100 text-zinc-700 shadow-none"),
                    div(
                        className="min-w-40 flex-1",
                        children=[
                            p(contact["name"], className="truncate text-sm font-medium text-zinc-900"),
                            p(contact["email"], className="truncate text-xs text-zinc-500"),
                        ],
                    ),
                    # On a narrow screen the buttons wrap under the name, rather than squeeze it.
                    div(
                        className="ml-auto flex gap-1",
                        children=[
                            Button("Edit", on_click=edit, variant="ghost", size="sm", icon="edit"),
                            Button("Delete", on_click=lambda: remove(), variant="ghost", size="sm", icon="trash", loading=removing),
                        ],
                    ),
                ],
            ),
            p(problem(error), role="alert", className="mt-2 text-xs font-medium text-red-600") if error else None,
        ],
    )


@component
def Contacts():
    contacts, loading, error, reload = fetch("/api/contacts")
    name, set_name = state("")
    email, set_email = state("")
    tried, set_tried = state(False)

    def added(contact):
        set_name("")
        set_email("")
        set_tried(False)
        reload()

    create, creating, create_error = post("/api/contacts", then=added)

    name_error = "" if name.strip() else "Enter a name."
    email_error = "" if email_ok(email) else "Enter an email like ada@example.com."

    def submit():
        set_tried(True)
        if not name_error and not email_error:
            create({"name": name.strip(), "email": email.strip()})

    return div(
        className="w-full max-w-2xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="border-b border-zinc-100 px-5 pt-5 pb-6 sm:px-6",
                children=[
                    div(
                        className="flex items-center gap-2",
                        children=[
                            h1("Contacts", className="text-base font-semibold tracking-tight text-zinc-950"),
                            span(str(len(contacts)), className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs font-medium tabular-nums text-zinc-600")
                            if contacts
                            else None,
                        ],
                    ),
                    p("Add someone, or edit and delete the people already here.", className="mt-0.5 mb-5 text-sm text-zinc-500"),
                    form(
                        on_submit=submit,
                        className="grid items-start gap-3 sm:grid-cols-[1fr_1fr_auto]",
                        children=[
                            TextField(name, on_input=set_name, label="Name", placeholder="Ada Lovelace", error=name_error if tried else ""),
                            TextField(
                                email, on_input=set_email, label="Email", type="email", placeholder="ada@example.com",
                                error=email_error if tried else "",
                            ),
                            # Lined up with the boxes, under the labels.
                            Button("Add contact", type="submit", icon="plus", loading=creating, className="sm:mt-[1.625rem]"),
                            p(problem(create_error), role="alert", className="text-xs font-medium text-red-600 sm:col-span-3")
                            if create_error
                            else None,
                        ],
                    ),
                ],
            ),
            p(f"Couldn't load the contacts ({error}).", role="alert", className="px-6 py-12 text-center text-sm text-red-600")
            if error and contacts is None
            else p("Loading…", className="px-6 py-12 text-center text-sm text-zinc-500")
            if contacts is None
            else div(
                className="flex flex-col items-center gap-2 px-6 py-12 text-center",
                children=[
                    span(className="grid size-10 place-items-center rounded-full bg-zinc-100 text-zinc-500", children=[Icon("users")]),
                    p("No contacts yet", className="text-sm font-medium text-zinc-900"),
                    p("Add the first one above.", className="text-sm text-zinc-500"),
                ],
            )
            if not contacts
            else ul(
                className="divide-y divide-zinc-100",
                children=[ContactRow(contact, key=contact["id"], on_changed=reload) for contact in contacts],
            ),
            span(f"{len(contacts)} contacts" if contacts else "", aria_live="polite", className="sr-only"),
        ],
    )
