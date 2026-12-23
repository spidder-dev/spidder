"""Values from media, image and scroll events, for tests/browser/media.html."""

from spidder import audio, component, div, img, p, source, state, video


@component
def Media():
    at, set_at = state(-1.0)
    length, set_length = state(None)
    level, set_level = state(-1.0)
    speed, set_speed = state(-1.0)
    problem, set_problem = state("")
    errors, set_errors = state(0)
    size, set_size = state({"width": 0, "height": 0})
    down, set_down = state(-1.0)

    def failed(message: str):
        set_problem(message)
        set_errors(errors + 1)

    return div(
        children=[
            audio(
                src="/api/tone.wav",
                preload="auto",
                className="tone",
                on_loadedmetadata=set_length,
                on_timeupdate=set_at,
                on_volumechange=lambda volume: set_level(volume),
                on_ratechange=set_speed,
            ),
            # Two sources that both fail: one error, once the browser has tried the last.
            video(
                children=[source(src="/missing.webm", type="video/webm"), source(src="/missing.mp4", type="video/mp4")],
                preload="auto",
                className="broken",
                on_error=failed,
            ),
            img(src="/api/image.png", alt="", className="pic", on_load=set_size),
            # A box that scrolls: its on_scroll gives how far down it is.
            div(
                div(style="height: 1000px"),
                className="scroller",
                style="height: 100px; overflow-y: auto",
                on_scroll=set_down,
            ),
            p(str(length), className="length"),
            p(str(at), className="at"),
            p(str(level), className="level"),
            p(str(speed), className="speed"),
            p(f"{errors}: {problem}", className="problem"),
            p(f"{size['width']}x{size['height']}", className="size"),
            p(str(down), className="down"),
        ]
    )
