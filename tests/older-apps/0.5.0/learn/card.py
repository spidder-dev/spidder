from spidder import component, div, h2, p, span


@component
def ProfileCard():
    return div(
        className="w-72 rounded-2xl border border-white/10 bg-zinc-900 p-6",
        children=[
            span("Python developer", className="text-xs uppercase tracking-widest text-red-400"),
            h2("Ada Lovelace", className="mt-2 text-2xl font-semibold text-white"),
            p("Writes the first program, a century early.", className="mt-2 text-sm text-zinc-400"),
        ],
    )
