"""Change your profile picture.

A settings page where you pick a new picture, see it before it goes, and
upload it with a progress bar. The browser turns away the wrong type or size
at once; the server checks again, and also that the file really is a
picture. Once saved, the new picture shows everywhere you appear: the top
bar, the settings card and your comments.
"""

from typing import Optional

from spidder import component, delete, fetch, post, preview, state, div, h1, h2, header, img, li, main, p, span, ul
from spidder.ui import Button, FilePicker, Skeleton, Toast

TYPES = "image/png,image/jpeg,image/webp"
LIMIT = 5_000_000

COMMENTS = [
    ("Beacon", "Paging works now. The quiet hours still page me at 3 am, though.", "2h"),
    ("Compass", "Can search include archived projects? I keep looking for old specs.", "Yesterday"),
]


def initials(name: str) -> str:
    return "".join([word[0] for word in name.split()][:2]).upper()


def problem(error: str) -> str:
    """What to say when the server turns the picture down: its status, in words."""
    if error.startswith("413"):
        return "That picture is over 5 MB. Pick a smaller one."
    if error.startswith("415"):
        return "That file isn't a PNG, JPG or WebP picture."
    return f"The picture didn't upload ({error}). Try again."


@component
def Picture(url: Optional[str], name: str, size: str = "size-8", text: str = "text-xs"):
    """You, as everyone sees you: the picture if there is one, your initials if not."""
    return (
        img(src=url, alt="", className=f"{size} shrink-0 rounded-full object-cover ring-1 ring-zinc-950/10")
        if url
        else span(
            initials(name),
            aria_hidden="true",
            className=f"{size} {text} grid shrink-0 place-items-center rounded-full bg-zinc-100 font-medium text-zinc-700",
        )
    )


@component
def Settings():
    me, loading, error, reload = fetch("/api/me")
    picked, set_picked = state(None)
    # Counts the saves, for the toast that says one worked: each starts a toast of its own.
    saves, set_saves = state(0)
    toast_open, set_toast_open = state(False)

    def saved(answer):
        set_picked(None)
        set_saves(saves + 1)
        set_toast_open(True)
        reload()

    upload, uploading, upload_error, answer, progress = post("/api/me/picture", then=saved)
    remove, removing, remove_error = delete("/api/me/picture", then=lambda gone: reload())

    # What the big circle shows: the picture you picked, before it goes; then the one the server has.
    showing = preview(picked) if picked else me["picture"] if me else None

    return div(
        className="w-full max-w-2xl overflow-hidden rounded-2xl bg-zinc-50 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            # The app's top bar, where your picture is the first place you see it change.
            header(
                className="border-b border-zinc-200/70 bg-white",
                children=[
                    div(
                        className="flex h-14 items-center justify-between px-5 sm:px-6",
                        children=[
                            span("Orbit", className="text-sm font-semibold tracking-tight text-zinc-950"),
                            div(
                                className="flex items-center gap-2.5",
                                children=[
                                    span(me["name"], className="hidden text-sm text-zinc-600 sm:inline"),
                                    Picture(me["picture"], me["name"]),
                                ],
                            )
                            if me
                            else Skeleton("2rem", "2rem", round=True),
                        ],
                    )
                ],
            ),
            main(
                className="flex flex-col gap-5 px-5 py-6 sm:px-6",
                children=[
                    h1("Profile", className="text-lg font-semibold tracking-tight text-zinc-950"),
                    div(
                        role="alert",
                        className="flex items-center justify-between gap-3 rounded-lg bg-red-50 px-3 py-2 text-sm text-red-700 ring-1 ring-red-200",
                        children=[span(f"Couldn't load your profile ({error})."), Button("Try again", on_click=reload, variant="ghost", size="sm", loading=loading)],
                    )
                    if error and me is None
                    else None,
                    div(
                        className="rounded-2xl bg-white p-5 shadow-[0_1px_2px_rgb(24_24_27/0.04)] ring-1 ring-zinc-950/[0.07] sm:p-6",
                        children=[
                            h2("Picture", className="text-sm font-semibold text-zinc-950"),
                            p("Shown next to your name across the workspace.", className="mt-0.5 text-sm text-zinc-500"),
                            div(
                                className="mt-5 flex flex-col gap-5 sm:flex-row sm:items-start",
                                children=[
                                    div(
                                        className="flex flex-col items-center gap-2",
                                        children=[
                                            Picture(showing, me["name"], size="size-24", text="text-2xl")
                                            if me
                                            else Skeleton("6rem", "6rem", round=True),
                                            span("Preview" if picked else "Current", className="text-xs text-zinc-500"),
                                        ],
                                    ),
                                    div(
                                        className="flex min-w-0 flex-1 flex-col gap-3",
                                        children=[
                                            FilePicker(
                                                picked,
                                                on_change=set_picked,
                                                label="New picture",
                                                accept=TYPES,
                                                max_size=LIMIT,
                                                hint="PNG, JPG or WebP, up to 5 MB",
                                                uploading=uploading,
                                                progress=progress,
                                                error=problem(upload_error) if upload_error else "",
                                            ),
                                            div(
                                                className="flex flex-wrap justify-end gap-2",
                                                children=[
                                                    Button("Remove picture", on_click=lambda: remove(), variant="ghost", size="sm", loading=removing)
                                                    if me and me["picture"] and not picked
                                                    else None,
                                                    Button("Cancel", on_click=lambda: set_picked(None), variant="ghost", size="sm", disabled=uploading)
                                                    if picked
                                                    else None,
                                                    Button("Save picture", on_click=lambda: upload({"picture": picked}), size="sm", loading=uploading)
                                                    if picked
                                                    else None,
                                                ],
                                            ),
                                            p(f"Couldn't remove it ({remove_error}).", role="alert", className="text-xs text-red-600")
                                            if remove_error
                                            else None,
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    div(
                        className="rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04)] ring-1 ring-zinc-950/[0.07]",
                        children=[
                            h2("Your recent comments", className="px-5 pt-5 pb-2 text-sm font-semibold text-zinc-950 sm:px-6"),
                            ul(
                                className="divide-y divide-zinc-100",
                                children=[
                                    li(
                                        key=project,
                                        className="flex gap-3 px-5 py-3.5 sm:px-6",
                                        children=[
                                            Picture(me["picture"], me["name"]) if me else Skeleton("2rem", "2rem", round=True),
                                            div(
                                                className="min-w-0",
                                                children=[
                                                    p(
                                                        className="text-xs text-zinc-500",
                                                        children=[span(me["name"] if me else "You", className="font-medium text-zinc-900"), f" on {project} · {when}"],
                                                    ),
                                                    p(text, className="mt-0.5 text-sm text-zinc-700"),
                                                ],
                                            ),
                                        ],
                                    )
                                    for project, text, when in COMMENTS
                                ],
                            ),
                        ],
                    ),
                ],
            ),
            # The new picture looks like the preview it replaces, so this says it went.
            div(
                children=[
                    Toast(
                        "It shows next to your name across the workspace.",
                        title="Picture saved",
                        tone="success",
                        on_close=lambda: set_toast_open(False),
                        key=n,
                    )
                    for n in ([saves] if toast_open else [])
                ]
            ),
        ],
    )
