"""Image gallery with a lightbox.

A grid of thumbnails, each a small file the browser picks by the space it has,
loaded only as it scrolls into view. A click opens the photo large in a
dialog, with previous and next, the arrow keys, and a counter. The large photo
shows a placeholder until it has loaded, then its size, and says so if it
can't be loaded.
"""

from spidder import component, state, button, div, figcaption, figure, img, li, p, section, span, ul
from spidder.ui import Button, Dialog

# The sample photos, from the site's repository: each 1200 by 800, with a 400 by 267 thumbnail. In your own app,
# put your files in public/ and write src="/photos/dusk.jpg".
MEDIA = "https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@c210337e883e083f1863066828ab781e01f89fbd/apps/web/public/media"

PHOTOS = [
    {"id": "dusk", "title": "Dusk", "alt": "A gradient from deep indigo at the top left through violet to pink."},
    {"id": "lagoon", "title": "Lagoon", "alt": "A gradient from pale aqua on the left through teal to dark green."},
    {"id": "ember", "title": "Ember", "alt": "A gradient from near-black red at the bottom left through red to amber."},
    {"id": "bloom", "title": "Bloom", "alt": "A pale yellow glow in the middle, turning orange, then dark red at the edges."},
    {"id": "tide", "title": "Tide", "alt": "Blue sweeping round a point low on the left, from navy to sky blue and nearly white."},
    {"id": "swirl", "title": "Swirl", "alt": "Grey sweeping round a point in the middle, from almost black to nearly white."},
]


def full_size(photo: dict) -> str:
    return f"{MEDIA}/{photo['id']}.jpg"


def thumbnail(photo: dict) -> str:
    return f"{MEDIA}/{photo['id']}-small.jpg"


@component
def Photo(photo: dict):
    # Keyed by the photo, so each one starts loading afresh: its own state, not the last photo's.
    size, set_size = state({})
    failed, set_failed = state(False)
    loading = not size and not failed
    return figure(
        className="flex flex-col gap-3",
        children=[
            div(
                className="relative aspect-[3/2] overflow-hidden rounded-xl bg-zinc-100",
                children=[
                    div(className="absolute inset-0 animate-pulse bg-zinc-200", aria_hidden="true") if loading else None,
                    p(
                        "This photo couldn't be loaded.",
                        role="alert",
                        className="absolute inset-0 grid place-items-center text-sm text-zinc-500",
                    )
                    if failed
                    else None,
                    img(
                        src=full_size(photo),
                        srcset=f"{thumbnail(photo)} 400w, {full_size(photo)} 1200w",
                        sizes="(min-width: 768px) 640px, 100vw",
                        width=1200,
                        height=800,
                        alt=photo["alt"],
                        on_load=set_size,
                        on_error=lambda: set_failed(True),
                        className="relative size-full object-cover transition-opacity duration-300 "
                        + ("opacity-0" if loading or failed else "opacity-100"),
                    ),
                ],
            ),
            figcaption(
                className="flex items-baseline justify-between gap-4 text-sm",
                children=[
                    span(photo["alt"], className="text-zinc-600"),
                    span(
                        f"{size['width']} × {size['height']}" if size else "Loading…" if not failed else "",
                        className="shrink-0 font-mono text-xs tabular-nums text-zinc-400",
                    ),
                ],
            ),
        ],
    )


@component
def ImageGallery():
    # The photo open in the lightbox, or -1 for none.
    showing, set_showing = state(-1)
    count = len(PHOTOS)

    def step(by: int):
        # Round the ends: next after the last is the first.
        set_showing((showing + by) % count)

    def key(name: str):
        if showing < 0:
            return
        if name == "ArrowLeft":
            step(-1)
        elif name == "ArrowRight":
            step(1)

    return section(
        on_keydown=key,
        className="w-full max-w-2xl",
        children=[
            ul(
                className="grid grid-cols-2 gap-3 sm:grid-cols-3",
                children=[
                    li(
                        key=photo["id"],
                        children=[
                            button(
                                img(
                                    src=thumbnail(photo),
                                    srcset=f"{thumbnail(photo)} 400w, {full_size(photo)} 1200w",
                                    sizes="(min-width: 640px) 220px, 50vw",
                                    width=400,
                                    height=267,
                                    loading="lazy",
                                    alt="",
                                    className="aspect-[3/2] w-full rounded-lg object-cover transition duration-200 group-hover:scale-[1.03]",
                                ),
                                span(photo["title"], className="mt-1.5 block text-left text-sm font-medium text-zinc-700"),
                                aria_label=f"Open {photo['title']}",
                                on_click=lambda: set_showing(index),
                                className="group block w-full cursor-pointer rounded-xl p-1 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-zinc-900 [&_img]:overflow-hidden",
                            ),
                        ],
                    )
                    for index, photo in enumerate(PHOTOS)
                ],
            ),
            Dialog(
                PHOTOS[showing]["title"],
                on_close=lambda: set_showing(-1),
                description=f"{showing + 1} of {count}. The arrow keys go to the photo before and after.",
                size="lg",
                children=[
                    div(children=[Photo(photo, key=photo["id"]) for photo in [PHOTOS[showing]]]),
                    div(
                        className="flex items-center justify-between gap-2",
                        children=[
                            Button("Previous", on_click=lambda: step(-1), variant="secondary", icon="chevron-left"),
                            span(f"{showing + 1} / {count}", aria_hidden="true", className="font-mono text-sm tabular-nums text-zinc-500"),
                            Button("Next", on_click=lambda: step(1), variant="secondary", end_icon="chevron-right"),
                        ],
                    ),
                ],
            )
            if showing >= 0
            else None,
        ],
    )
