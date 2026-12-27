from spidder import component, state, div, input, p


@component
def Keys():
    text, set_text = state("")
    last, set_last = state("none yet")

    return div(
        className="flex w-[22rem] max-w-full flex-col gap-3",
        children=[
            input(
                value=text,
                placeholder="Type something, then press Escape",
                on_input=lambda t: set_text(t),
                on_keydown=lambda key: set_text("") if key == "Escape" else set_last(key),
                className="rounded-lg border border-white/15 bg-zinc-900 px-3 py-1.5 text-sm text-white placeholder:text-zinc-500",
            ),
            p(f"Last key: {last}", className="font-mono text-sm text-white"),
        ],
    )
