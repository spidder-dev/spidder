"""Audio playlist.

A player for a list of tracks: play and pause, previous and next, a seek bar
and the time, and the list itself, where a click plays a track. When a track
ends the next one starts, and with Repeat on the last one goes back to the
first. Previous goes to the start of the track first, as players do, and to
the track before only near its start.
"""

from spidder import component, state, audio, button, div, h2, input, li, ol, p, path, section, span, svg
from spidder.ui import Slider, Switch

# The sample tracks, short arpeggios, from the site's repository. In your own app, put your files in public/ and
# write src="/morning.mp3".
MEDIA = "https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@c210337e883e083f1863066828ab781e01f89fbd/apps/web/public/media"

TRACKS = [
    {"id": "morning", "title": "Morning", "notes": "C, E, G and C", "seconds": 12},
    {"id": "drift", "title": "Drift", "notes": "G, B, D and F", "seconds": 15},
    {"id": "pulse", "title": "Pulse", "notes": "E, A, B and G sharp", "seconds": 10},
]
# Previous before this many seconds goes to the track before; after, to the start of this one.
RESTART_AFTER = 3.0


def clock(seconds: float) -> str:
    """0:07, 1:05: minutes and seconds, as players show them."""
    whole = int(seconds)
    return f"{whole // 60}:{whole % 60:02d}"


@component
def Icon(d: str):
    return svg(path(d=d, fill="currentColor"), view_box="0 0 24 24", className="size-5", aria_hidden="true")


PLAY = "M8 5.5v13l10.5-6.5z"
PAUSE = "M7 5h3v14H7zM14 5h3v14h-3z"
PREVIOUS = "M6 6h2v12H6zM9.5 12 18 18V6z"
NEXT = "M16 6h2v12h-2zM6 18l8.5-6L6 6z"


@component
def AudioPlaylist():
    current, set_current = state(0)
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    length, set_length = state(0.0)
    volume, set_volume = state(0.8)
    repeat, set_repeat = state(False)
    problem, set_problem = state("")

    track = TRACKS[current]
    last = len(TRACKS) - 1

    def play(index: int):
        # A new track starts at its beginning, and its length comes once it has loaded.
        set_current(index)
        set_at(0.0)
        set_length(0.0)
        set_problem("")
        set_playing(True)

    def previous():
        if at > RESTART_AFTER or current == 0:
            set_at(0.0)
        else:
            play(current - 1)

    def ended():
        if current < last:
            play(current + 1)
        elif repeat:
            play(0)
        else:
            # The end of the list: stop, ready to play it again from the first track.
            set_playing(False)
            set_current(0)
            set_at(0.0)

    control = "grid size-10 cursor-pointer place-items-center rounded-full text-zinc-700 transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-zinc-900 disabled:cursor-not-allowed disabled:opacity-40"

    return section(
        className="w-full max-w-md rounded-2xl bg-white p-5 shadow-sm ring-1 ring-zinc-950/[0.06]",
        children=[
            # One audio for the track playing, keyed by it, so a new track is a new element that starts
            # from nothing. Without controls= it is never seen: the buttons below drive it.
            div(
                children=[
                    audio(
                        src=f"{MEDIA}/{t['id']}.mp3",
                        preload="metadata",
                        paused=not playing,
                        current_time=at,
                        volume=volume,
                        on_play=lambda: set_playing(True),
                        on_pause=lambda: set_playing(False),
                        on_timeupdate=set_at,
                        on_loadedmetadata=lambda seconds: set_length(seconds or 0.0),
                        on_ended=ended,
                        on_error=set_problem,
                        key=t["id"],
                    )
                    for t in [track]
                ],
            ),
            p("Now playing" if playing else "Paused", className="text-xs font-medium uppercase tracking-wide text-zinc-500"),
            h2(track["title"], className="mt-1 text-lg font-semibold text-zinc-900"),
            p(f"{track['notes']} · track {current + 1} of {len(TRACKS)}", className="text-sm text-zinc-500"),
            p(problem, role="alert", className="mt-3 rounded-lg bg-red-50 px-3 py-2 text-sm text-red-700") if problem else None,
            div(
                className="mt-4 flex items-center gap-3",
                children=[
                    input(
                        type="range",
                        min=0,
                        max=length,
                        step=0.1,
                        value=at,
                        aria_label="Position",
                        aria_valuetext=f"{clock(at)} of {clock(length)}",
                        on_input=lambda moved: set_at(float(moved)),
                        className="w-full cursor-pointer accent-zinc-900",
                    ),
                    span(f"{clock(at)} / {clock(length)}", className="shrink-0 font-mono text-xs tabular-nums text-zinc-500"),
                ],
            ),
            div(
                className="mt-3 flex items-center justify-center gap-2",
                children=[
                    button(Icon(PREVIOUS), aria_label="Previous", on_click=previous, className=control),
                    button(
                        Icon(PAUSE if playing else PLAY),
                        aria_label="Pause" if playing else "Play",
                        on_click=lambda: set_playing(not playing),
                        className="grid size-12 cursor-pointer place-items-center rounded-full bg-zinc-900 text-white transition hover:bg-zinc-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-zinc-900",
                    ),
                    button(
                        Icon(NEXT),
                        aria_label="Next",
                        disabled=current == last and not repeat,
                        on_click=lambda: play(0 if current == last else current + 1),
                        className=control,
                    ),
                ],
            ),
            div(
                className="mt-4 flex items-end justify-between gap-4",
                children=[
                    Slider(value=volume * 100, on_input=lambda level: set_volume(level / 100), label="Volume", max=100, step=5, suffix="%", className="w-40"),
                    Switch(checked=repeat, on_change=set_repeat, label="Repeat"),
                ],
            ),
            ol(
                className="mt-5 grid gap-1 border-t border-zinc-100 pt-4",
                children=[
                    li(
                        key=t["id"],
                        children=[
                            button(
                                span(str(index + 1), className="w-4 font-mono text-xs text-zinc-400"),
                                span(t["title"], className="flex-1 font-medium"),
                                span(clock(t["seconds"]), className="font-mono text-xs tabular-nums text-zinc-500"),
                                aria_label=f"{t['title']}, {clock(t['seconds'])}",
                                aria_current="true" if index == current else None,
                                on_click=lambda: play(index),
                                className="flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2 text-left text-sm transition hover:bg-zinc-100 focus-visible:outline-2 focus-visible:outline-zinc-900 "
                                + ("bg-zinc-100 text-zinc-900" if index == current else "text-zinc-700"),
                            ),
                        ],
                    )
                    for index, t in enumerate(TRACKS)
                ],
            ),
        ],
    )
