"""Delete with undo.

A list of files where Delete takes the row away at once, and a bar at the
bottom offers Undo for five seconds. Undo puts the file back where it was;
after five seconds the delete is final. Deleting another file makes the
first one final straight away and starts the clock again.
"""

from typing import Callable, Optional

from spidder import after, component, focus, state, button, div, h1, li, p, span, ul
from spidder.ui import Avatar, Button, Icon

FILES = [
    {"id": 1, "name": "Q4 board deck.pdf", "size": "4.2 MB", "edited": "Edited today", "owner": "Ada Lovelace"},
    {"id": 2, "name": "Hiring plan 2027.xlsx", "size": "88 KB", "edited": "Edited yesterday", "owner": "Grace Hopper"},
    {"id": 3, "name": "Brand guidelines.pdf", "size": "12.6 MB", "edited": "Edited Dec 14", "owner": "Margaret Hamilton"},
    {"id": 4, "name": "Launch checklist.docx", "size": "34 KB", "edited": "Edited Dec 11", "owner": "Ada Lovelace"},
    {"id": 5, "name": "Office floor plan.png", "size": "2.1 MB", "edited": "Edited Dec 2", "owner": "Alan Turing"},
]

# How long Undo is offered, in seconds.
UNDO_SECONDS = 5

KINDS = {"pdf": "file", "xlsx": "chart", "docx": "edit", "png": "image"}


def icon_for(name: str) -> str:
    return KINDS.get(name.rsplit(".", 1)[-1], "file")


@component
def FileRow(file: dict, on_delete: Callable[[dict], None]):
    return li(
        className="group flex items-center gap-3 px-5 py-3 sm:px-6",
        children=[
            span(
                className="grid size-9 shrink-0 place-items-center rounded-lg bg-zinc-100 text-zinc-600",
                children=[Icon(icon_for(file["name"]))],
            ),
            div(
                className="min-w-0 flex-1",
                children=[
                    p(file["name"], className="truncate text-sm font-medium text-zinc-900"),
                    p(f"{file['size']} · {file['edited']}", className="text-xs text-zinc-500"),
                ],
            ),
            div(
                className="hidden w-40 items-center gap-2 sm:flex",
                children=[
                    Avatar(file["owner"], size="sm", className="bg-none bg-zinc-100 text-zinc-700 shadow-none"),
                    span(file["owner"], className="truncate text-sm text-zinc-600"),
                ],
            ),
            button(
                type="button",
                id=f"delete-{file['id']}",
                aria_label=f"Delete {file['name']}",
                on_click=lambda: on_delete(file),
                className="grid size-8 cursor-pointer place-items-center rounded-md text-zinc-400 transition "
                "hover:bg-red-50 hover:text-red-600 focus-visible:outline-2 focus-visible:outline-zinc-900",
                children=[Icon("trash", size="sm")],
            ),
        ],
    )


@component
def UndoBar(name: str, on_undo: Callable[[], None], on_done: Callable[[], None]):
    """The bar that offers Undo. Its timer is its own: when the bar leaves, so does the timer."""
    after(UNDO_SECONDS, lambda: on_done())
    return div(
        role="status",
        className="fixed inset-x-4 bottom-4 z-10 mx-auto flex max-w-md items-center gap-3 rounded-xl bg-zinc-900 py-2.5 pr-2.5 pl-4 "
        "text-sm text-white shadow-[0_16px_40px_-12px_rgb(0_0_0/0.45)] ring-1 ring-white/10",
        children=[
            span(Icon("trash", size="sm"), className="text-zinc-400"),
            p(className="min-w-0 flex-1 truncate", children=[span("Deleted "), span(name, className="font-medium")]),
            Button("Undo", on_click=on_undo, variant="secondary", size="sm"),
            button(
                type="button",
                aria_label="Dismiss",
                on_click=on_done,
                className="grid size-8 cursor-pointer place-items-center rounded-md text-zinc-400 transition "
                "hover:bg-white/10 hover:text-white focus-visible:outline-2 focus-visible:outline-white",
                children=[Icon("x", size="sm")],
            ),
        ],
    )


@component
def Files():
    files, set_files = state(FILES)
    # The file waiting to be gone for good, and where it was, so Undo can put it back there.
    pending, set_pending = state(None)
    gone, set_gone = state(0)

    def delete(file: dict):
        # A delete still waiting is made final first: only one can be undone at a time.
        if pending:
            set_gone(gone + 1)
        place = files.index(file)
        set_pending({"file": file, "place": place})
        rest = files[:place] + files[place + 1:]
        set_files(rest)
        # The button that was pressed is gone: keep the keyboard in the list, on the row that took its place.
        if rest:
            focus(f"delete-{rest[min(place, len(rest) - 1)]['id']}")

    def undo():
        # Read what you need before the setter: after set_pending(None), pending is None.
        file, place = pending["file"], pending["place"]
        set_files(files[:place] + [file] + files[place:])
        set_pending(None)
        focus(f"delete-{file['id']}")

    def done():
        set_gone(gone + 1)
        set_pending(None)

    waiting: Optional[dict] = pending["file"] if pending else None

    return div(
        className="w-full max-w-2xl",
        children=[
            div(
                className="overflow-hidden rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
                "ring-1 ring-zinc-950/[0.07]",
                children=[
                    div(
                        className="flex items-center gap-3 border-b border-zinc-100 px-5 py-5 sm:px-6",
                        children=[
                            span(
                                className="grid size-10 shrink-0 place-items-center rounded-xl bg-zinc-900 text-white",
                                children=[Icon("folder")],
                            ),
                            div(
                                children=[
                                    h1("Shared files", className="text-base font-semibold tracking-tight text-zinc-950"),
                                    p(
                                        f"{len(files)} files" + (f" · {gone} deleted" if gone else ""),
                                        className="mt-0.5 text-sm text-zinc-500",
                                    ),
                                ],
                            ),
                        ],
                    ),
                    ul(
                        className="divide-y divide-zinc-100",
                        children=[FileRow(file, on_delete=delete, key=file["id"]) for file in files],
                    )
                    if files
                    else div(
                        className="flex flex-col items-center gap-2 px-6 py-14 text-center",
                        children=[
                            span(className="grid size-10 place-items-center rounded-full bg-zinc-100 text-zinc-500", children=[Icon("folder")]),
                            p("No files left", className="text-sm font-medium text-zinc-900"),
                        ],
                    ),
                ],
            ),
            # Keyed by the file, so each delete gets a bar, and a timer, of its own.
            div(
                children=[
                    UndoBar(file["name"], on_undo=undo, on_done=done, key=file["id"])
                    for file in ([waiting] if waiting else [])
                ]
            ),
        ],
    )
