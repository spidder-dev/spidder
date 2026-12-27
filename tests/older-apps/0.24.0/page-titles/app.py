"""Page titles and focus.

A mail app whose every page names the browser tab, so a tab, a bookmark and
the history say where they lead: "(2) Inbox · Relay", or the subject of the
message you opened. When the page changes, the keyboard focus moves to its
heading, so a screen reader announces the new page instead of nothing.
"""

from spidder import Router, a, aside, button, component, div, focus, h1, li, location, main, nav, on_mount, p, page_title, span, state, ul, unique_id
from spidder.ui import Avatar, Badge, Icon

PLAIN = "bg-none bg-zinc-100 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300 shadow-none"

MESSAGES = [
    {"id": "m6", "from": "Grace Hopper", "subject": "Launch review moved to Thursday", "time": "9:41",
     "body": "The review is now Thursday at 10:00, same room. Bring the numbers from the beta, and the list of what is still open."},
    {"id": "m5", "from": "Alan Turing", "subject": "Your invite to the design crit", "time": "8:15",
     "body": "We're looking at the new onboarding screens this afternoon. Come if you can; I'd like a second pair of eyes on the empty states."},
    {"id": "m4", "from": "Katherine Johnson", "subject": "Numbers for the board deck", "time": "Yesterday",
     "body": "Attached are the figures for December. Growth held at 14%, and churn came down for the third month running."},
    {"id": "m3", "from": "Margaret Hamilton", "subject": "Re: release checklist", "time": "Yesterday",
     "body": "I've added the rollback steps to the checklist. Nothing ships on Friday afternoons; we agreed on that one."},
    {"id": "m2", "from": "Edsger Dijkstra", "subject": "A shorter way to write the scheduler", "time": "Mon",
     "body": "Two loops can become one if we keep the queue sorted as we go. I've sketched it in the doc; tell me what you think."},
    {"id": "m1", "from": "Ada Lovelace", "subject": "Notes on the engine", "time": "Sun",
     "body": "Here are my notes from Saturday. The second table is the one that matters; the rest is working."},
]
SENT = [
    {"to": "Grace Hopper", "subject": "Re: Launch review moved to Thursday", "time": "9:52"},
    {"to": "Team", "subject": "Friday's demo, and who is showing what", "time": "Mon"},
]

# Which messages are unread and which are starred, for the whole app: the inbox, the menu and the titles all read them.
unread, set_unread = state({"m6", "m5"})
starred, set_starred = state({"m4"})

# Whether the app has just opened. The first page leaves the focus where the browser put it, at the top; every
# page after that takes it, since a change of page moves nothing else.
first, set_first = state(True)


def find(id: str):
    found = [message for message in MESSAGES if message["id"] == id]
    return found[0] if found else None


def tab(name: str, count: int = 0) -> str:
    """A tab's title: the page first, so it shows when the tab is narrow, and the app last."""
    return f"({count}) {name} · Relay" if count else f"{name} · Relay"


@component
def Heading(text: str, sub: str = ""):
    heading = unique_id("heading")
    # tabindex="-1" lets the heading take the focus from code without adding it to the Tab order.
    on_mount(lambda: set_first(False) if first else focus(heading))
    return div(
        h1(text, id=heading, tabindex="-1", className="text-xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50 outline-none"),
        p(sub, className="mt-1 text-sm text-zinc-500 dark:text-zinc-400") if sub else None,
        className="mb-5",
    )


@component
def Row(message: dict):
    new = message["id"] in unread
    return li(
        a(
            Avatar(message["from"], size="sm", className=PLAIN),
            div(
                div(
                    span(message["from"], className="truncate text-sm " + ("font-semibold text-zinc-950 dark:text-zinc-50" if new else "text-zinc-700 dark:text-zinc-300")),
                    span(message["time"], className="shrink-0 text-xs text-zinc-500 dark:text-zinc-400"),
                    className="flex items-baseline justify-between gap-3",
                ),
                p(message["subject"], className="truncate text-sm " + ("font-medium text-zinc-950 dark:text-zinc-50" if new else "text-zinc-600 dark:text-zinc-400")),
                className="min-w-0 flex-1",
            ),
            span(aria_hidden="true", className="mt-2 size-2 shrink-0 rounded-full " + ("bg-zinc-900 dark:bg-zinc-100" if new else "bg-transparent")),
            href=f"/messages/{message['id']}",
            # One clear name for the whole row, in place of the initials, name, time and subject run together.
            aria_label=f"{message['from']}: {message['subject']}" + (", unread" if new else ""),
            className="flex items-start gap-3 px-4 py-3 hover:bg-zinc-50 dark:hover:bg-zinc-800/50",
        ),
    )


@component
def Inbox():
    # The title follows the unread count: open a message and the tab says one fewer.
    page_title(tab("Inbox", len(unread)))
    return div(
        Heading("Inbox", f"{len(unread)} unread" if unread else "All caught up"),
        ul([Row(message, key=message["id"]) for message in MESSAGES], className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900"),
    )


@component
def Starred():
    page_title(tab("Starred"))
    marked = [message for message in MESSAGES if message["id"] in starred]
    return div(
        Heading("Starred", f"{len(marked)} kept for later"),
        ul([Row(message, key=message["id"]) for message in marked], className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900")
        if marked
        else p("Star a message to keep it here.", className="rounded-xl border border-dashed border-zinc-300 dark:border-zinc-700 px-4 py-10 text-center text-sm text-zinc-500 dark:text-zinc-400"),
    )


@component
def Sent():
    page_title(tab("Sent"))
    return div(
        Heading("Sent"),
        ul(
            [
                li(
                    div(
                        p(f"To {sent['to']}", className="truncate text-sm text-zinc-700 dark:text-zinc-300"),
                        p(sent["subject"], className="truncate text-sm text-zinc-600 dark:text-zinc-400"),
                        className="min-w-0",
                    ),
                    span(sent["time"], className="shrink-0 text-xs text-zinc-500 dark:text-zinc-400"),
                    className="flex items-baseline justify-between gap-3 px-4 py-3",
                    key=sent["subject"],
                )
                for sent in SENT
            ],
            className="divide-y divide-zinc-100 dark:divide-zinc-800 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900",
        ),
    )


@component
def Reading(message: dict):
    # The subject names the tab, as it would a document: it is what a person looks for in a row of tabs.
    page_title(tab(message["subject"]))
    on_mount(lambda: set_unread(unread - {message["id"]}))
    kept = message["id"] in starred
    return div(
        a(
            Icon("chevron-left", size="sm"),
            span("Inbox"),
            href="/",
            className="mb-4 inline-flex items-center gap-1 text-sm text-zinc-500 dark:text-zinc-400 hover:text-zinc-950 dark:hover:text-zinc-50",
        ),
        Heading(message["subject"]),
        div(
            div(
                Avatar(message["from"], size="sm", className=PLAIN),
                div(
                    p(message["from"], className="text-sm font-medium text-zinc-950 dark:text-zinc-50"),
                    p(f"To you · {message['time']}", className="text-xs text-zinc-500 dark:text-zinc-400"),
                    className="min-w-0 flex-1",
                ),
                button(
                    span("Starred" if kept else "Star"),
                    type="button",
                    aria_pressed="true" if kept else "false",
                    on_click=lambda: set_starred(starred - {message["id"]} if kept else starred | {message["id"]}),
                    className="rounded-md px-2.5 py-1 text-sm font-medium ring-1 "
                    + ("bg-zinc-900 dark:bg-zinc-100 text-white dark:text-zinc-900 ring-zinc-900 dark:ring-zinc-100" if kept else "text-zinc-700 dark:text-zinc-300 ring-zinc-200 dark:ring-zinc-800 hover:bg-zinc-50 dark:hover:bg-zinc-800/50"),
                ),
                className="flex items-center gap-3",
            ),
            p(message["body"], className="mt-5 text-sm leading-relaxed text-zinc-700 dark:text-zinc-300"),
            className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 p-5",
        ),
        className="max-w-2xl",
    )


@component
def Message(id: str):
    message = find(id)
    return Reading(message) if message else NotFound()


@component
def NotFound():
    path, _ = location()
    page_title(tab("Not found"))
    return div(Heading("Page not found", f"Nothing lives at {path}."), a("Back to the inbox", href="/", className="text-sm font-medium text-zinc-950 dark:text-zinc-50 underline"))


@component
def MenuLink(label: str, to: str, icon: str, count: int = 0):
    path, _ = location()
    here = path == to or (to == "/" and path.startswith("/messages/"))
    return a(
        Icon(icon, className="text-zinc-950 dark:text-zinc-50" if here else "text-zinc-400 dark:text-zinc-500"),
        span(label, className="flex-1"),
        span(str(count), className="text-xs tabular-nums text-zinc-500 dark:text-zinc-400") if count else None,
        href=to,
        aria_current="page" if here else None,
        aria_label=f"{label}, {count} unread" if count else None,
        className="flex items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm font-medium whitespace-nowrap "
        + ("bg-zinc-200/70 dark:bg-zinc-800 text-zinc-950 dark:text-zinc-50" if here else "text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200/50 dark:hover:bg-zinc-800/60 hover:text-zinc-950 dark:hover:text-zinc-50"),
    )


@component
def App():
    return div(
        aside(
            div(
                span("R", aria_hidden="true", className="grid size-7 place-items-center rounded-lg bg-zinc-900 dark:bg-zinc-100 text-xs font-semibold text-white dark:text-zinc-900"),
                span("Relay", className="text-sm font-semibold text-zinc-950 dark:text-zinc-50"),
                Badge("Beta", tone="slate", className="ml-auto"),
                className="mb-3 hidden items-center gap-2 px-2.5 md:flex",
            ),
            nav(
                ul(
                    li(MenuLink("Inbox", "/", "mail", len(unread))),
                    li(MenuLink("Starred", "/starred", "check")),
                    li(MenuLink("Sent", "/sent", "arrow-right")),
                    className="flex gap-1 overflow-x-auto md:flex-col md:gap-0.5",
                ),
                aria_label="Mailboxes",
            ),
            className="shrink-0 border-b border-zinc-200 dark:border-zinc-800 p-3 md:w-56 md:border-r md:border-b-0",
        ),
        main(
            Router({"/": Inbox, "/starred": Starred, "/sent": Sent, "/messages/<id>": Message}, not_found=NotFound),
            className="min-w-0 flex-1 px-4 py-6 sm:px-8",
        ),
        className="flex min-h-dvh w-full flex-col bg-zinc-50 dark:bg-zinc-950 md:flex-row",
    )
