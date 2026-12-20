"""The elements and attributes added in 0.19, for tests/browser/elements.html."""

from spidder import (
    br, button, canvas, circle, component, defs, details, div, dl, dd, dt, figcaption, figure, g, iframe, img,
    input, line, linear_gradient, li, meter, p, polyline, rect, span, state, stop, summary, svg, text, time, title,
    ul, video,
)


def progress(done: int, total: int) -> str:
    """A helper named like an element: the app's meaning wins."""
    return f"{done} of {total}"


@component
def Elements():
    quiet, set_quiet = state(True)
    movable, set_movable = state(False)
    amount, set_amount = state(3)
    points, set_points = state([10, 30, 20])

    return div(
        children=[
            details(summary("More", className="more"), p("Hidden until opened", className="inside"), className="disclosure"),
            figure(img(src="/pixel.png", srcset="/pixel.png 1x, /pixel@2x.png 2x", alt="", draggable=movable, className="pic"), figcaption("A caption")),
            dl(dt("Term"), dd("Definition"), className="terms"),
            p("one", br(), "two", className="lines"),
            time("Monday", datetime="2026-12-21", className="when"),
            meter(value=amount, min=0, max=10, className="gauge"),
            p(progress(amount, 10), className="helper"),
            video(src="/clip.mp4", muted=quiet, playsinline=True, className="clip"),
            canvas(width=40, height=20, className="board"),
            iframe(title="Blank", src="about:blank", loading="lazy", className="frame"),
            input(value="", inputmode="numeric", enterkeyhint="done", pattern="[0-9]*", spellcheck=False, className="code"),
            svg(
                view_box="0 0 40 40",
                className="chart",
                children=[
                    title("Points"),
                    defs(linear_gradient(stop(offset="0", stop_color="red"), stop(offset="1", stop_color="blue"), id="fade")),
                    g(children=[rect(x=i * 10, y=40 - v, width=8, height=v, fill="url(#fade)") for i, v in enumerate(points)], className="bars"),
                    polyline(points=" ".join([f"{i * 10},{40 - v}" for i, v in enumerate(points)]), fill="none", stroke="black", className="trend"),
                    line(x1=0, y1=39, x2=40, y2=39, stroke="gray", stroke_dasharray="2 2"),
                    circle(cx=20, cy=20, r=2),
                    text("max", x=20, y=8, text_anchor="middle", className="label"),
                ],
            ),
            button("Sound", on_click=lambda: set_quiet(not quiet), className="sound"),
            button("Drag", on_click=lambda: set_movable(not movable), className="drag"),
            button("More", on_click=lambda: (set_amount(amount + 1), set_points(points + [35])), className="grow"),
            ul([li(span(str(v))) for v in points], className="values"),
        ]
    )
