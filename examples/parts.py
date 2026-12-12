"""Three small components of your own, imported by examples/dashboard.py
and examples/widgets/stat.py: a file of shared parts beside the app."""

from typing import Callable

from spidder import component, div, h2, span, button


@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"rounded-full px-2 py-0.5 text-xs bg-{tone}-100 text-{tone}-700")


@component
def Button(label: str, on_click: Callable[[], None], primary: bool = False):
    return button(
        label,
        className="rounded bg-slate-900 px-3 py-1 text-white" if primary else "rounded border px-3 py-1",
        on_click=on_click,
    )


@component
def Card(title: str, children=None):
    return div(
        className="flex flex-col gap-3 rounded-xl border p-6",
        children=[h2(title, className="text-lg font-semibold"), children],
    )
