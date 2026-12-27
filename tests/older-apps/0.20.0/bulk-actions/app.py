"""Select many, act on all.

A support inbox where each ticket has a checkbox, the header has Select all,
and a bar of actions appears once anything is picked: close the tickets,
assign them to yourself, or delete them after a confirmation. The selection
is a set of ids, so it survives changes to the tickets themselves.
"""

from typing import Callable

from spidder import component, focus, state, button, div, h1, input, p, span, table, tbody, td, th, thead, tr
from spidder.ui import Badge, Button, Dialog, Icon, Toast

TICKETS = [
    {"id": 481, "subject": "Can't reset my password", "customer": "Ada Lovelace", "status": "Open", "owner": "", "updated": "2 min ago"},
    {"id": 480, "subject": "Invoice shows the wrong VAT number", "customer": "Grace Hopper", "status": "Open", "owner": "", "updated": "18 min ago"},
    {"id": 479, "subject": "Export to CSV times out", "customer": "Alan Turing", "status": "Pending", "owner": "Sam", "updated": "1 hour ago"},
    {"id": 478, "subject": "Add a second admin to our plan", "customer": "Katherine Johnson", "status": "Open", "owner": "", "updated": "3 hours ago"},
    {"id": 477, "subject": "Dark mode on the mobile app?", "customer": "Margaret Hamilton", "status": "Pending", "owner": "Sam", "updated": "Yesterday"},
    {"id": 476, "subject": "Webhook retries after a 500", "customer": "Linus Torvalds", "status": "Closed", "owner": "Priya", "updated": "Yesterday"},
]
TONES = {"Open": "blue", "Pending": "amber", "Closed": "slate"}
ME = "You"

BOX = (
    "grid size-[18px] shrink-0 cursor-pointer place-items-center rounded-[5px] ring-1 "
    "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-900 "
)


@component
def SelectAll(checked: str, on_toggle: Callable[[], None]):
    """A checkbox that can also be half-checked, which a plain input can't show without JavaScript."""
    return button(
        type="button",
        role="checkbox",
        aria_checked=checked,
        aria_label="Select all tickets",
        on_click=on_toggle,
        className=BOX + ("bg-zinc-900 text-white ring-zinc-900" if checked != "false" else "bg-white ring-zinc-300 hover:ring-zinc-400"),
        children=[Icon("check" if checked == "true" else "minus", size="sm") if checked != "false" else None],
    )


@component
def TicketRow(ticket: dict, picked: bool, on_pick: Callable[[bool], None]):
    return tr(
        className="transition-colors " + ("bg-zinc-50" if picked else "hover:bg-zinc-50/60"),
        children=[
            td(
                className="w-12 py-3 pr-1 pl-5 align-top sm:pl-6",
                children=[
                    input(
                        type="checkbox",
                        checked=picked,
                        on_change=on_pick,
                        aria_label=f"Select “{ticket['subject']}”",
                        className="mt-0.5 size-[18px] cursor-pointer accent-zinc-900",
                    ),
                ],
            ),
            td(
                className="py-3 pr-3",
                children=[
                    p(ticket["subject"], className="text-sm font-medium text-zinc-900"),
                    p(f"#{ticket['id']} · {ticket['customer']}", className="mt-0.5 text-xs text-zinc-500"),
                ],
            ),
            td(className="hidden py-3 pr-3 text-sm text-zinc-600 sm:table-cell", children=[span(ticket["owner"]) if ticket["owner"] else span("Unassigned", className="text-zinc-400")]),
            td(className="py-3 pr-5 text-right sm:pr-6", children=[Badge(ticket["status"], tone=TONES[ticket["status"]], dot=True)]),
        ],
    )


@component
def Inbox():
    tickets, set_tickets = state(TICKETS)
    # The ids of the picked tickets: a set, so picking twice is harmless and order doesn't matter.
    selected, set_selected = state(set())
    confirming, set_confirming = state(False)
    # What the last action did, for the toast that says so. `n` counts the actions, so each starts a toast of its own.
    done, set_done = state({"n": 0, "text": ""})

    count = len(selected)
    # Worked out before an action clears the selection: in a handler, a state read after its setter gives the new value.
    picked_words = f"{count} {'ticket' if count == 1 else 'tickets'}"
    waiting = {status: len([t for t in tickets if t["status"] == status]) for status in ["Open", "Pending"]}
    everything = {ticket["id"] for ticket in tickets}
    all_state = "false" if count == 0 else "true" if selected == everything else "mixed"

    def pick(id: int, on: bool):
        set_selected(selected | {id} if on else selected - {id})

    def toggle_all():
        set_selected(set() if all_state == "true" else everything)

    def update(changes: dict, said: str):
        text = f"{picked_words} {said}."
        set_tickets([{**ticket, **changes} if ticket["id"] in selected else ticket for ticket in tickets])
        set_selected(set())
        set_done({"n": done["n"] + 1, "text": text})

    def delete():
        text = f"{picked_words} deleted."
        set_tickets([ticket for ticket in tickets if ticket["id"] not in selected])
        set_selected(set())
        set_confirming(False)
        set_done({"n": done["n"] + 1, "text": text})
        focus("inbox-title")

    return div(
        className="w-full max-w-3xl overflow-hidden rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
        "ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="flex min-h-[4.75rem] items-center gap-3 border-b border-zinc-100 px-5 py-3 sm:px-6",
                children=[
                    # The header turns into the action bar while anything is picked: the actions sit where the eye already is.
                    div(
                        className="flex flex-1 flex-wrap items-center gap-2",
                        children=[
                            span(f"{count} selected", className="mr-2 text-sm font-semibold text-zinc-950 tabular-nums"),
                            Button("Close", on_click=lambda: update({"status": "Closed"}, "closed"), variant="secondary", size="sm", icon="check"),
                            Button("Assign to me", on_click=lambda: update({"owner": ME}, "assigned to you"), variant="secondary", size="sm", icon="user"),
                            Button("Delete", on_click=lambda: set_confirming(True), variant="secondary", size="sm", icon="trash",
                                   className="text-red-600"),
                            Button("Clear", on_click=lambda: set_selected(set()), variant="ghost", size="sm", className="ml-auto"),
                        ],
                    )
                    if count
                    else div(
                        className="flex-1",
                        children=[
                            h1("Inbox", id="inbox-title", tabindex="-1", className="text-base font-semibold tracking-tight text-zinc-950 outline-none"),
                            p(f"{waiting['Open']} open · {waiting['Pending']} pending", className="mt-0.5 text-sm text-zinc-500"),
                        ],
                    ),
                ],
            ),
            table(
                className="w-full border-collapse",
                children=[
                    thead(
                        className="border-b border-zinc-100 bg-zinc-50/70 text-left text-xs font-medium text-zinc-500",
                        children=[
                            tr(children=[
                                th(className="w-12 py-2.5 pr-1 pl-5 sm:pl-6", children=[SelectAll(all_state, on_toggle=toggle_all)]),
                                th("Ticket", className="py-2.5 pr-3 font-medium"),
                                th("Owner", className="hidden py-2.5 pr-3 font-medium sm:table-cell"),
                                th("Status", className="py-2.5 pr-5 text-right font-medium sm:pr-6"),
                            ]),
                        ],
                    ),
                    tbody(
                        className="divide-y divide-zinc-100",
                        children=[
                            TicketRow(ticket, picked=ticket["id"] in selected, on_pick=lambda on: pick(ticket["id"], on), key=ticket["id"])
                            for ticket in tickets
                        ],
                    ),
                ],
            ),
            p("No tickets. Nice work.", className="px-6 py-12 text-center text-sm text-zinc-500") if not tickets else None,
            # Said to screen readers as the selection changes.
            span(f"{count} selected" if count else "", aria_live="polite", className="sr-only"),
            Dialog(
                f"Delete {count} {'ticket' if count == 1 else 'tickets'}?",
                on_close=lambda: set_confirming(False),
                description="They go for good, with their replies. This can't be undone.",
                tone="danger",
                icon="trash",
                size="sm",
                children=[
                    div(
                        className="flex justify-end gap-2",
                        children=[
                            Button("Cancel", on_click=lambda: set_confirming(False), variant="secondary"),
                            Button("Delete", on_click=delete, variant="danger"),
                        ],
                    ),
                ],
            )
            if confirming
            else None,
            # The rows change where they are, but a delete takes them away: this says what happened, either way.
            div(
                children=[
                    Toast(note["text"], tone="success", on_close=lambda: set_done({"n": done["n"], "text": ""}), key=note["n"])
                    for note in ([done] if done["text"] else [])
                ]
            ),
        ],
    )
