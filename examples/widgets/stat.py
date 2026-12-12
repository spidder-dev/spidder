"""A widget in a subfolder. `parts` is found from the entry file's folder."""

from spidder import component, div, p, span

from parts import Badge


@component
def Stat(label: str, value: int, goal: int):
    return div(
        className="flex items-center justify-between",
        children=[
            p(label, className="text-slate-600"),
            span(f"{value} / {goal}", className="font-mono"),
            Badge("done" if value >= goal else "open", tone="green" if value >= goal else "amber"),
        ],
    )
