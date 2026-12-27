"""Small, general pieces. Nothing here knows about habits."""

from spidder import component, div, h2, p, span


@component
def Panel(title: str, subtitle: str, children=None):
    return div(
        className="w-[22rem] max-w-full rounded-2xl border border-white/10 bg-zinc-900 p-5",
        children=[
            h2(title, className="text-lg font-semibold text-white"),
            p(subtitle, className="text-xs text-zinc-400"),
            div(children, className="mt-4 flex flex-col gap-3"),
        ],
    )


@component
def Streak(days: int, done: bool):
    return span(
        f"{days} day streak",
        className="rounded-full bg-emerald-500/15 px-2 py-0.5 text-xs text-emerald-300"
        if done
        else "rounded-full bg-white/5 px-2 py-0.5 text-xs text-zinc-400",
    )
