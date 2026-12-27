"""Load each page when it's visited.

An analytics app with four pages. Built with `spidder build --split`, each
page goes in a file of its own, fetched the first time it shows, so the
first visit downloads the shell and the page it opens on, and Billing's
sortable table only comes when someone opens Billing. Here, as the cookbook
builds every recipe, it is built in one piece: see "Split it into files"
below for the layout and what the build writes.
"""

from statistics import mean, median

from spidder import Router, a, component, div, h1, h2, header, li, location, main, nav, p, rect, span, state, svg, ul
from spidder.ui import Badge, Icon, Switch, Table

MONTHS = ["Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
REVENUE = [18400, 21250, 19800, 24600, 27100, 31900]
SIGNUPS = [312, 365, 341, 402, 455, 520]

INVOICES = [
    {"number": "INV-2207", "issued": "Dec 1", "amount": "$1,240.00", "status": "Due"},
    {"number": "INV-2196", "issued": "Nov 1", "amount": "$1,180.00", "status": "Paid"},
    {"number": "INV-2181", "issued": "Oct 1", "amount": "$1,180.00", "status": "Paid"},
    {"number": "INV-2170", "issued": "Sep 1", "amount": "$960.00", "status": "Paid"},
]

# What is outside the Router (the header and its links) is in the main bundle; each page can go in a file of its own.
MENU = [("Overview", "/"), ("Reports", "/reports"), ("Billing", "/billing"), ("Settings", "/settings")]


def thousands(amount: float) -> str:
    return f"${amount / 1000:.1f}k"


@component
def Title(text: str, sub: str):
    return div(className="mb-6", children=[
        h1(text, className="text-2xl font-semibold tracking-tight text-zinc-950"),
        p(sub, className="mt-1 text-sm text-zinc-500"),
    ])


@component
def Tile(label: str, value: str, note: str):
    return div(className="rounded-xl border border-zinc-200 bg-white p-4 shadow-xs", children=[
        p(label, className="text-sm text-zinc-500"),
        p(value, className="mt-1 text-2xl font-semibold tracking-tight tabular-nums text-zinc-950"),
        p(note, className="mt-1 text-xs text-zinc-500"),
    ])


@component
def Overview():
    return div(children=[
        Title("Overview", "December so far, against November."),
        div(className="grid gap-3 sm:grid-cols-3", children=[
            Tile("Revenue", thousands(REVENUE[-1]), f"+{round((REVENUE[-1] / REVENUE[-2] - 1) * 100)}% on November"),
            Tile("Sign-ups", str(SIGNUPS[-1]), f"+{SIGNUPS[-1] - SIGNUPS[-2]} on November"),
            Tile("Paying teams", "1,284", "+38 this month"),
        ]),
        a(href="/reports", className="mt-6 flex items-center justify-between rounded-xl border border-zinc-200 bg-white px-4 py-3 text-sm shadow-xs hover:bg-zinc-50",
          children=[span("Six months of revenue and sign-ups, in Reports", className="text-zinc-700"), Icon("arrow-right", size="sm", className="text-zinc-400")]),
    ])


@component
def Bars(values: list, labels: list):
    """A bar chart in SVG, scaled to the largest value; the last month is dark."""
    top = max(values)
    bars = [{"label": labels[i], "x": 21 + i * 100, "height": values[i] / top * 170, "last": i == len(values) - 1}
            for i in range(len(values))]
    return div(children=[
        svg(
            view_box="0 0 600 180",
            role="img",
            aria_label="Revenue by month: " + ", ".join(f"{labels[i]} {thousands(values[i])}" for i in range(len(values))),
            className="h-auto w-full",
            children=[
                rect(x=str(bar["x"]), y=str(180 - bar["height"]), width="58", height=str(bar["height"]), rx="6",
                     className="fill-zinc-900" if bar["last"] else "fill-zinc-300", key=bar["label"])
                for bar in bars
            ],
        ),
        # The months as text under the chart, not in it, so they stay readable however narrow the chart gets.
        div(aria_hidden="true", className="mt-2 grid grid-cols-6 text-center text-xs text-zinc-500",
            children=[span(bar["label"], key=bar["label"]) for bar in bars]),
    ])


@component
def Reports():
    growth = [round((REVENUE[i] / REVENUE[i - 1] - 1) * 100, 1) for i in range(1, len(REVENUE))]
    return div(children=[
        Title("Reports", "Revenue and sign-ups, July to December."),
        div(className="rounded-xl border border-zinc-200 bg-white p-5 shadow-xs", children=[
            div(className="mb-4 flex flex-wrap items-baseline justify-between gap-2", children=[
                h2("Revenue", className="text-sm font-medium text-zinc-950"),
                span(f"Average {thousands(mean(REVENUE))} · median {thousands(median(REVENUE))}", className="text-xs text-zinc-500"),
            ]),
            Bars(REVENUE, MONTHS),
        ]),
        div(className="mt-4 grid gap-3 sm:grid-cols-3", children=[
            Tile("Best month", MONTHS[REVENUE.index(max(REVENUE))], thousands(max(REVENUE))),
            Tile("Average growth", f"{mean(growth):.1f}%", "Month on month"),
            Tile("Sign-ups", f"{sum(SIGNUPS):,}", f"{round(mean(SIGNUPS))} a month on average"),
        ]),
    ])


@component
def Billing():
    # The heaviest page: Table brings sorting with it. Nobody who never opens Billing needs that code.
    return div(children=[
        Title("Billing", "Business plan · renews on January 1."),
        Table(
            [{"key": "number", "label": "Invoice"}, {"key": "amount", "label": "Amount", "align": "right"},
             {"key": "status", "label": "Status", "badge": {"Due": "amber", "Paid": "green"}}],
            INVOICES,
            # The date it was issued under each number, which keeps the table narrow enough for a phone.
            cell=lambda row, key: div(children=[
                p(row["number"], className="font-medium text-zinc-900"),
                p(f"Issued {row['issued']}", className="text-xs text-zinc-500"),
            ]) if key == "number" else None,
            label="Invoices",
        ),
    ])


@component
def Settings():
    weekly, set_weekly = state(True)
    alerts, set_alerts = state(False)
    return div(className="max-w-xl", children=[
        Title("Settings", "What Orbit sends you, and when."),
        div(className="flex flex-col gap-4 rounded-xl border border-zinc-200 bg-white p-5 shadow-xs", children=[
            Switch(weekly, on_change=set_weekly, label="Weekly summary", description="Every Monday, the week's numbers by email."),
            Switch(alerts, on_change=set_alerts, label="Revenue alerts", description="When a day's revenue is far from the usual."),
        ]),
    ])


@component
def NotFound():
    path, _ = location()
    return div(className="py-14 text-center", children=[
        h1("Page not found", className="text-xl font-semibold tracking-tight text-zinc-950"),
        p(f"Nothing lives at {path}.", className="mt-1 text-sm text-zinc-500"),
    ])


@component
def MenuLink(label: str, to: str):
    path, _ = location()
    here = path == to
    return a(label, href=to, aria_current="page" if here else None,
             className="block rounded-md px-2.5 py-1.5 text-sm font-medium whitespace-nowrap "
             + ("bg-zinc-100 text-zinc-950" if here else "text-zinc-600 hover:text-zinc-950"))


@component
def App():
    return div(className="flex min-h-dvh w-full flex-col bg-zinc-50", children=[
        header(className="border-b border-zinc-200 bg-white", children=[
            div(className="mx-auto flex h-14 max-w-4xl items-center gap-4 px-4 sm:px-6", children=[
                a(href="/", className="flex items-center gap-2 text-sm font-semibold text-zinc-950", children=[
                    span("O", aria_hidden="true", className="grid size-7 place-items-center rounded-lg bg-zinc-900 text-xs font-semibold text-white"),
                    span("Orbit", className="hidden sm:inline"),
                ]),
                nav(aria_label="Main", className="min-w-0 flex-1 overflow-x-auto", children=[
                    ul(className="flex items-center gap-0.5", children=[li(MenuLink(label, to), key=to) for label, to in MENU]),
                ]),
                Badge("Business", tone="slate", className="hidden sm:inline-flex"),
            ]),
        ]),
        main(className="mx-auto w-full max-w-4xl flex-1 px-4 py-8 sm:px-6", children=[
            # Pages written by name: with --split, each one imported from a file of its own is fetched the first
            # time its path is visited, and kept after that.
            Router({"/": Overview, "/reports": Reports, "/billing": Billing, "/settings": Settings}, not_found=NotFound),
        ]),
    ])
