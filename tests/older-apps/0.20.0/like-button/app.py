"""Instant like button.

A feed of posts, each with a like button that fills in and counts up the
moment it is pressed. The request goes out behind it; if the server says no,
or can't be reached, the heart and the count go back and the post says why.
"""

from spidder import component, fetch, put, state, article, button, div, h1, p, path, span, svg
from spidder.ui import Avatar, Button, Icon, Skeleton

PLAIN = "bg-none bg-zinc-100 text-zinc-700 shadow-none"


def count_label(likes: int) -> str:
    """1 like, 12 likes, 1.2k likes: short enough for a button."""
    if likes >= 1000:
        return f"{likes / 1000:.1f}k".replace(".0k", "k")
    return str(likes)


def problem(error: str) -> str:
    """Why a like didn't stick, in words."""
    if error.startswith("404"):
        return "This post was deleted, so your like wasn't saved."
    if error.startswith("401"):
        return "Sign in again to like posts."
    return "Couldn't save that. Check your connection and try again."


@component
def Heart(filled: bool):
    return svg(
        aria_hidden="true",
        view_box="0 0 24 24",
        className="size-[18px] transition-transform duration-150 "
        + ("scale-110 fill-rose-500 stroke-rose-500" if filled else "fill-none stroke-current"),
        stroke_width="1.8",
        stroke_linejoin="round",
        children=[path(d="M12 20.5s-7.5-4.6-9.2-9.4C1.6 7.6 3.9 4.5 7.3 4.5c2 0 3.6 1.1 4.7 2.7 1.1-1.6 2.7-2.7 4.7-2.7 3.4 0 5.7 3.1 4.5 6.6-1.7 4.8-9.2 9.4-9.2 9.4z")],
    )


@component
def PostCard(post: dict):
    liked, set_liked = state(post["liked"])
    likes, set_likes = state(post["likes"])

    def show(sent):
        """Runs as the request goes, with the body sent: the page changes at once."""
        set_liked(sent["liked"])
        set_likes(likes + (1 if sent["liked"] else -1))

    def settle(answer):
        """The server's count, which takes in everyone else's likes too."""
        set_likes(answer["likes"])

    like, liking, like_error = put(f"/api/posts/{post['id']}/like", optimistic=show, then=settle)

    return article(
        className="px-5 py-4 sm:px-6",
        children=[
            div(
                className="flex items-center gap-3",
                children=[
                    Avatar(post["author"], size="sm", className=PLAIN),
                    div(
                        className="min-w-0 flex-1",
                        children=[
                            p(post["author"], className="truncate text-sm font-medium text-zinc-900"),
                            p(f"{post['role']} · {post['posted']}", className="truncate text-xs text-zinc-500"),
                        ],
                    ),
                ],
            ),
            p(post["text"], className="mt-3 text-sm/6 text-pretty text-zinc-700"),
            div(
                className="mt-3 flex items-center gap-3",
                children=[
                    button(
                        type="button",
                        aria_pressed="true" if liked else "false",
                        on_click=lambda: like({"liked": not liked}),
                        className="inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-sm font-medium tabular-nums "
                        "ring-1 transition-colors focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-zinc-950/30 "
                        + ("bg-rose-50 text-rose-700 ring-rose-200 hover:bg-rose-100" if liked else "bg-white text-zinc-700 ring-zinc-200 hover:bg-zinc-50"),
                        children=[Heart(liked), span("Like", className="sr-only"), span(count_label(likes))],
                    ),
                    span(f"{post['replies']} replies", className="text-xs text-zinc-500"),
                ],
            ),
            p(
                problem(like_error),
                role="alert",
                className="mt-3 flex items-center gap-1.5 text-xs font-medium text-red-600",
            )
            if like_error
            else None,
        ],
    )


@component
def LoadingPost():
    return div(
        aria_hidden="true",
        className="px-5 py-4 sm:px-6",
        children=[
            div(className="flex items-center gap-3", children=[Skeleton("2rem", "2rem", round=True), Skeleton("30%")]),
            div(className="mt-4 flex flex-col gap-2", children=[Skeleton("100%"), Skeleton("70%")]),
            Skeleton("4rem", "2rem", className="mt-4 rounded-full"),
        ],
    )


@component
def Feed():
    posts, loading, error, reload = fetch("/api/posts")

    return div(
        className="w-full max-w-xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="border-b border-zinc-100 px-5 py-5 sm:px-6",
                children=[
                    h1("Team updates", className="text-base font-semibold tracking-tight text-zinc-950"),
                    p("What everyone shipped this week.", className="mt-0.5 text-sm text-zinc-500"),
                ],
            ),
            div(
                className="divide-y divide-zinc-100",
                children=[LoadingPost(key=str(n)) for n in range(3)],
            )
            if posts is None and not error
            else div(
                role="alert",
                className="flex flex-col items-center gap-2 px-6 py-14 text-center",
                children=[
                    span(Icon("error", size="lg"), className="mb-1 grid size-10 place-items-center rounded-full bg-red-50 text-red-600"),
                    p("Couldn't load the updates", className="text-sm font-semibold text-zinc-900"),
                    p(error, className="text-sm text-zinc-500"),
                    Button("Try again", on_click=reload, variant="secondary", size="sm", loading=loading, className="mt-3"),
                ],
            )
            if posts is None
            else p("Nothing posted yet this week.", className="px-6 py-14 text-center text-sm text-zinc-500")
            if not posts
            else div(
                className="divide-y divide-zinc-100",
                children=[PostCard(post, key=post["id"]) for post in posts],
            ),
        ],
    )
