"""A video's or an audio's playback set from state, for tests/browser/playback.html."""

from spidder import audio, button, component, div, p, state


@component
def Playback(src: str):
    playing, set_playing = state(False)
    at, set_at = state(0.0)
    level, set_level = state(1.0)
    speed, set_speed = state(1.0)
    blocked, set_blocked = state(False)

    return div(
        children=[
            audio(
                src=src,
                muted=True,
                preload="auto",
                className="tone",
                paused=not playing,
                current_time=at,
                volume=level,
                playback_rate=speed,
                on_play=lambda: set_playing(True),
                on_pause=lambda: set_playing(False),
                on_error=lambda: set_blocked(True),
            ),
            button("Play", on_click=lambda: set_playing(True), className="play"),
            button("Pause", on_click=lambda: set_playing(False), className="pause"),
            button("Half", on_click=lambda: set_at(0.5), className="half"),
            button("Nudge", on_click=lambda: set_at(0.6), className="nudge"),
            button("Quiet", on_click=lambda: set_level(0.25), className="quiet"),
            button("Loud", on_click=lambda: set_level(3.0), className="loud"),
            button("Fast", on_click=lambda: set_speed(1.5), className="fast"),
            p("playing" if playing else "paused", className="state"),
            p("blocked" if blocked else "", className="blocked"),
        ]
    )
