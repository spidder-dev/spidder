"""Video player with chapters.

A video with its own controls, all driven by state: play and pause, skipping,
a seek bar split into chapters, the time and the chapter playing, volume, mute
and speed. The controls sit over the video and fade while it plays, coming
back when the pointer or the keyboard is on it. Chapters opens a list over the
video that jumps to each one and shows how much of it has played. With the
video focused, Space plays and pauses, the arrow keys skip 5 seconds and M
mutes.
"""

from spidder import component, state, focus, unique_id, button, div, input, li, ol, option, p, path, section, select, span, svg, video, source, track

# The sample video, 20 seconds of a clock whose tone steps up every 5 seconds, from the site's repository. In your
# own app, put your files in public/ and write src="/talk.mp4".
MEDIA = "https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@c210337e883e083f1863066828ab781e01f89fbd/apps/web/public/media"

CHAPTERS = [
    {"start": 0.0, "title": "A low tone"},
    {"start": 5.0, "title": "One step up"},
    {"start": 10.0, "title": "Another step"},
    {"start": 15.0, "title": "The highest"},
]
SPEEDS = ["0.75", "1", "1.25", "1.5", "2"]
SKIP = 5.0

PLAY = "M8 5.5v13l10.5-6.5z"
PAUSE = "M7 5h3v14H7zM14 5h3v14h-3z"
BACK = "M3 12a9 9 0 1 0 2.6-6.4L3 8M3 3v5h5"
FORWARD = "M21 12a9 9 0 1 1-2.6-6.4L21 8M21 3v5h-5"
SPEAKER = "M4 9.5v5h3.5L12 18V6L7.5 9.5z"
LOUD = "M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"
SILENT = "M16 9.5l5 5M21 9.5l-5 5"
LIST = "M4 6h16M4 12h16M4 18h10"
CLOSE = "M6 6l12 12M18 6L6 18"


def clock(seconds: float) -> str:
    """0:07, 1:05: minutes and seconds, as players show them."""
    whole = int(seconds)
    return f"{whole // 60}:{whole % 60:02d}"


def chapter_at(seconds: float) -> int:
    """The chapter `seconds` is in: the last one that has started."""
    current = 0
    for index, chapter in enumerate(CHAPTERS):
        if seconds >= chapter["start"]:
            current = index
    return current


def chapter_end(index: int, length: float) -> float:
    """Where a chapter ends: where the next starts, or, for the last, the end of the video."""
    if index + 1 < len(CHAPTERS):
        return CHAPTERS[index + 1]["start"]
    return max(length, CHAPTERS[index]["start"] + 1)


def played(index: int, at: float, length: float) -> float:
    """How much of a chapter has played, from 0 to 100."""
    start = CHAPTERS[index]["start"]
    share = (at - start) / (chapter_end(index, length) - start)
    return min(max(share, 0.0), 1.0) * 100


@component
def Glyph(d: str, solid: bool = True, size: str = "size-5"):
    # One icon: filled, or drawn with a line.
    return svg(
        path(d=d, fill="currentColor")
        if solid
        else path(d=d, fill="none", stroke="currentColor", stroke_width="2", stroke_linecap="round", stroke_linejoin="round"),
        view_box="0 0 24 24",
        className=size,
        aria_hidden="true",
    )


@component
def VideoPlayer():
    # What we want the video to do: paused=, current_time=, volume=, muted= and playback_rate= send it there.
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    volume, set_volume = state(0.8)
    muted, set_muted = state(False)
    speed, set_speed = state("1")
    # What only the video knows: its events tell us.
    length, set_length = state(0.0)
    problem, set_problem = state("")
    # Whether the chapters list is open over the video.
    listing, set_listing = state(False)

    now = chapter_at(at)
    ids = unique_id("player")

    def go_to(seconds: float):
        # Stay between the start and the end.
        set_at(min(max(0.0, seconds), length))

    def play_chapter(index: int):
        set_at(CHAPTERS[index]["start"])
        set_playing(True)
        set_listing(False)

    def close_list():
        # Back to the button that opened it, so the keyboard carries on from there.
        set_listing(False)
        focus(f"{ids}-chapters")

    def clicked_video():
        # A click on the video closes the list if it is open, as players do; otherwise it plays or pauses.
        if listing:
            set_listing(False)
        else:
            set_playing(not playing)

    def key(name: str):
        if name == " " or name == "k":
            set_playing(not playing)
        elif name == "ArrowLeft":
            go_to(at - SKIP)
        elif name == "ArrowRight":
            go_to(at + SKIP)
        elif name == "m":
            set_muted(not muted)

    def loudness(level: float):
        # Moving the volume unmutes, as players do.
        set_volume(level / 100)
        set_muted(False)

    # The controls size themselves by the player's width, not the screen's: a small player has smaller buttons,
    # and the skip buttons and speed give way first.
    button_look = "size-8 shrink-0 cursor-pointer place-items-center rounded-full text-white/90 transition hover:bg-white/15 hover:text-white focus-visible:outline-2 focus-visible:outline-white @md:size-9"
    icon_button = "grid " + button_look
    skip_button = "hidden @xs:grid " + button_look

    return section(
        # Escape closes the chapters list from anywhere in the player, the Chapters button included.
        on_keydown=lambda name: close_list() if name == "Escape" and listing else None,
        className="@container w-full max-w-3xl overflow-hidden rounded-2xl @md:rounded-3xl bg-zinc-950 text-white shadow-2xl shadow-zinc-950/30 ring-1 ring-white/10",
        children=[
            div(
                className="group relative bg-black",
                children=[
                    video(
                        source(src=f"{MEDIA}/clock.webm", type="video/webm"),
                        source(src=f"{MEDIA}/clock.mp4", type="video/mp4"),
                        track(kind="captions", src=f"{MEDIA}/clock.vtt", srclang="en", label="English", default=True),
                        poster=f"{MEDIA}/clock.jpg",
                        crossorigin="anonymous",
                        preload="metadata",
                        playsinline=True,
                        tabindex=0,
                        aria_label="Video: a 20-second clock. Space plays and pauses, the arrow keys skip 5 seconds, M mutes.",
                        paused=not playing,
                        current_time=at,
                        volume=volume,
                        muted=muted,
                        playback_rate=float(speed),
                        on_play=lambda: set_playing(True),
                        on_pause=lambda: set_playing(False),
                        on_timeupdate=set_at,
                        on_loadedmetadata=lambda seconds: set_length(seconds or 0.0),
                        on_error=set_problem,
                        on_click=clicked_video,
                        on_keydown=key,
                        # Captions sit above the controls (in Chrome, Edge and Safari, which let a page move them).
                        className="block aspect-video w-full cursor-pointer focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-white [&::-webkit-media-text-track-container]:[transform:translateY(-4rem)] @md:[&::-webkit-media-text-track-container]:[transform:translateY(-4.5rem)]",
                    ),
                    # A big play sign while paused, as most players show. A click on it reaches the video below.
                    # On a small player it centres in the space above the controls, so it never covers them.
                    div(
                        className="pointer-events-none absolute inset-x-0 top-0 bottom-14 grid place-items-center @md:bottom-0",
                        aria_hidden="true",
                        children=[
                            span(
                                Glyph(PLAY, size="size-6 translate-x-0.5 @md:size-8"),
                                className="grid size-14 place-items-center rounded-full bg-white/15 shadow-xl ring-1 ring-white/30 backdrop-blur-md transition group-hover:scale-105 group-hover:bg-white/25 @md:size-20",
                            ),
                        ],
                    )
                    if not playing and not problem and not listing
                    else None,
                    p(
                        problem,
                        role="alert",
                        className="absolute inset-x-6 top-1/2 -translate-y-1/2 rounded-xl bg-black/70 px-4 py-3 text-center text-sm text-white backdrop-blur",
                    )
                    if problem
                    else None,
                    # The chapters, over the video above the controls, while Chapters is open. Escape closes it.
                    div(
                        id=f"{ids}-list",
                        # On a small player it covers the video; on a wider one it sits above the controls.
                        className="absolute inset-2 z-10 overflow-y-auto rounded-xl bg-zinc-900/95 p-1.5 shadow-2xl ring-1 ring-white/10 backdrop-blur-xl "
                        "@md:inset-auto @md:right-5 @md:bottom-[4.75rem] @md:max-h-[calc(100%-5.5rem)] @md:w-64 @md:rounded-2xl @md:bg-zinc-900/90",
                        children=[
                            div(
                                className="flex items-center justify-between",
                                children=[
                                    p("Chapters", className="px-2.5 text-xs font-medium text-white/60"),
                                    # A way out on a touch screen, where there is no Escape.
                                    button(
                                        Glyph(CLOSE, solid=False, size="size-4"),
                                        aria_label="Close chapters",
                                        on_click=close_list,
                                        className="grid size-8 cursor-pointer place-items-center rounded-full text-white/70 transition hover:bg-white/10 hover:text-white focus-visible:outline-2 focus-visible:outline-white",
                                    ),
                                ],
                            ),
                            ol(
                                children=[
                                    li(
                                        key=chapter["title"],
                                        children=[
                                            button(
                                                span(clock(chapter["start"]), className="w-9 shrink-0 font-mono text-[11px] tabular-nums text-white/50"),
                                                span(
                                                    span(chapter["title"], className="block truncate text-sm"),
                                                    # How much of the chapter has played.
                                                    span(
                                                        span(className="block h-full bg-red-500", style=f"width: {played(index, at, length)}%"),
                                                        className="mt-1.5 block h-0.5 overflow-hidden rounded-full bg-white/10",
                                                    ),
                                                    className="min-w-0 flex-1",
                                                ),
                                                # Read out as "The highest, from 0:15", not "0:15The highest".
                                                aria_label=f"{chapter['title']}, from {clock(chapter['start'])}",
                                                aria_current="true" if index == now else None,
                                                on_click=lambda: play_chapter(index),
                                                className="flex w-full cursor-pointer items-center gap-2 rounded-xl px-2.5 py-2 text-left transition focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-white "
                                                + ("bg-white/15 text-white" if index == now else "text-white/80 hover:bg-white/10"),
                                            ),
                                        ],
                                    )
                                    for index, chapter in enumerate(CHAPTERS)
                                ],
                            ),
                        ],
                    )
                    if listing
                    else None,
                    # The controls, over a dark fade at the bottom. While it plays they fade away, and come back for
                    # the pointer or the keyboard.
                    div(
                        className="pointer-events-none absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/85 via-black/40 to-transparent px-2 pt-10 pb-1.5 transition-opacity duration-300 @md:px-5 @md:pt-16 @md:pb-3 "
                        # While it plays they fade, and come back for the pointer or the keyboard; on a touch screen,
                        # which has no pointer to hover, they stay.
                        + ("opacity-0 group-hover:opacity-100 focus-within:opacity-100 pointer-coarse:opacity-100" if playing and not listing else "opacity-100"),
                        children=[
                            # The seek bar: a segment per chapter, filled as far as it has played, under an invisible
                            # range input that does the seeking and speaks to screen readers.
                            div(
                                className="group/bar pointer-events-auto relative flex h-5 items-center rounded has-[input:focus-visible]:outline-2 has-[input:focus-visible]:outline-white",
                                children=[
                                    div(
                                        className="flex w-full gap-[3px]",
                                        aria_hidden="true",
                                        children=[
                                            div(
                                                key=chapter["title"],
                                                style=f"flex: {chapter_end(index, length) - chapter['start']} 1 0%",
                                                className="h-1 overflow-hidden rounded-full bg-white/25 transition-[height] group-hover/bar:h-1.5",
                                                children=[
                                                    div(className="h-full bg-red-500", style=f"width: {played(index, at, length)}%"),
                                                ],
                                            )
                                            for index, chapter in enumerate(CHAPTERS)
                                        ],
                                    ),
                                    span(
                                        style=f"left: {at / length * 100 if length > 0 else 0}%",
                                        aria_hidden="true",
                                        className="absolute size-3.5 -translate-x-1/2 scale-0 rounded-full bg-red-500 shadow transition group-hover/bar:scale-100",
                                    ),
                                    input(
                                        type="range",
                                        min=0,
                                        max=length,
                                        step=0.1,
                                        value=at,
                                        aria_label="Position",
                                        aria_valuetext=f"{clock(at)} of {clock(length)}, {CHAPTERS[now]['title']}",
                                        on_input=lambda moved: set_at(float(moved)),
                                        className="absolute inset-0 w-full cursor-pointer opacity-0",
                                    ),
                                ],
                            ),
                            div(
                                className="pointer-events-auto mt-0.5 flex items-center @md:mt-1 @md:gap-1",
                                children=[
                                    button(
                                        Glyph(PAUSE if playing else PLAY),
                                        aria_label="Pause" if playing else "Play",
                                        on_click=lambda: set_playing(not playing),
                                        className=icon_button,
                                    ),
                                    button(Glyph(BACK, solid=False), aria_label="Back 5 seconds", on_click=lambda: go_to(at - SKIP), className=skip_button),
                                    button(Glyph(FORWARD, solid=False), aria_label="Forward 5 seconds", on_click=lambda: go_to(at + SKIP), className=skip_button),
                                    div(
                                        className="flex items-center",
                                        children=[
                                            button(
                                                svg(
                                                    path(d=SPEAKER, fill="currentColor"),
                                                    path(d=SILENT if muted else LOUD, fill="none", stroke="currentColor", stroke_width="2", stroke_linecap="round"),
                                                    view_box="0 0 24 24",
                                                    className="size-5",
                                                    aria_hidden="true",
                                                ),
                                                aria_label="Unmute" if muted else "Mute",
                                                on_click=lambda: set_muted(not muted),
                                                className=icon_button,
                                            ),
                                            input(
                                                type="range",
                                                min=0,
                                                max=100,
                                                step=5,
                                                value=0 if muted else volume * 100,
                                                aria_label="Volume",
                                                aria_valuetext="Muted" if muted else f"{volume * 100:.0f}%",
                                                on_input=lambda level: loudness(float(level)),
                                                className="hidden w-20 cursor-pointer accent-white @md:block",
                                            ),
                                        ],
                                    ),
                                    p(
                                        className="ml-1 flex min-w-0 flex-1 items-baseline gap-2 text-sm @md:ml-2",
                                        children=[
                                            span(f"{clock(at)} / {clock(length)}", className="shrink-0 font-mono text-xs tabular-nums text-white/90"),
                                            span(CHAPTERS[now]["title"], className="hidden truncate text-white/60 @lg:inline"),
                                        ],
                                    ),
                                    button(
                                        Glyph(LIST, solid=False, size="size-4"),
                                        span("Chapters", className="hidden @md:inline"),
                                        id=f"{ids}-chapters",
                                        aria_label="Chapters",
                                        aria_expanded="true" if listing else "false",
                                        aria_controls=f"{ids}-list" if listing else None,
                                        on_click=lambda: set_listing(not listing),
                                        className="ml-auto flex shrink-0 cursor-pointer items-center gap-1.5 rounded-full px-2 py-1.5 text-xs font-medium text-white @md:px-3 transition focus-visible:outline-2 focus-visible:outline-white "
                                        + ("bg-white/25" if listing else "bg-white/10 hover:bg-white/20"),
                                    ),
                                    select(
                                        [option(f"{s}×", value=s, className="bg-zinc-900") for s in SPEEDS],
                                        value=speed,
                                        aria_label="Speed",
                                        on_change=set_speed,
                                        className="ml-1 hidden shrink-0 cursor-pointer appearance-none rounded-full bg-white/10 px-2.5 py-1.5 text-xs font-medium tabular-nums text-white [text-align-last:center] transition hover:bg-white/20 focus-visible:outline-2 focus-visible:outline-white @3xs:block @md:ml-1.5 @md:px-3",
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
