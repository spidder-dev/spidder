from spidder import component, state, div, p, button


@component
def Scoreboard():
    score, set_score = state(0)
    muted, set_muted = state(False)

    return div(
        className="flex flex-col items-center gap-4",
        children=[
            p(f"Score: {score}", className="font-mono text-4xl font-semibold text-white"),
            p("Sound off" if muted else "Sound on", className="text-sm text-zinc-400"),
            div(
                className="flex flex-wrap justify-center gap-2",
                children=[
                    button("+1", className="rounded-lg bg-red-600 px-3 py-1.5 text-sm text-white", on_click=lambda: set_score(score + 1)),
                    button("+5", className="rounded-lg bg-red-600 px-3 py-1.5 text-sm text-white", on_click=lambda: set_score(score + 5)),
                    button("Reset", className="rounded-lg border border-white/15 px-3 py-1.5 text-sm text-zinc-300", on_click=lambda: set_score(0)),
                    button("Mute", className="rounded-lg border border-white/15 px-3 py-1.5 text-sm text-zinc-300", on_click=lambda: set_muted(not muted)),
                ],
            ),
        ],
    )
