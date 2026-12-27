"""A chart from your data.

A shop's revenue, drawn by Chart.js. Pick a range and the chart is drawn
again with that range's numbers; turn on the comparison and the period
before it is drawn behind. The same numbers are in words for screen
readers, and in a table for anyone who wants them exact.
"""

from spidder import component, js, state, div, h1, p, span
from spidder.ui import Button, Icon, Switch, Table, Tabs

# chart.js is the JavaScript that hands the numbers to Chart.js. In your own app, save it beside app.py and
# write @js("./chart.js", ...). This recipe loads the same file from the cookbook's repository, so app.py
# runs on its own.


@js("https://cdn.jsdelivr.net/gh/spidder-dev/spidder-info@eafa55e54820e2bc18e3065742016f71bdf5a37d/apps/web/spidder/cookbook/chart/chart.js", name="drawChart")
def draw_chart(element, labels: list, current: list, previous: list, kind: str): ...


# What a shop sold, in dollars: for each range, this period and the one before it.
RANGES = {
    "7 days": {
        "labels": ["Tue 15", "Wed 16", "Thu 17", "Fri 18", "Sat 19", "Sun 20", "Mon 21"],
        "current": [4400, 4590, 4520, 4670, 5070, 5160, 4260],
        "previous": [4200, 4230, 4260, 4690, 4880, 4890, 4440],
        "dates": "Dec 15 – 21",
        "before": "the week before",
        "per": "day",
    },
    "30 days": {
        "labels": [
            "Nov 22", "Nov 23", "Nov 24", "Nov 25", "Nov 26", "Nov 27", "Nov 28", "Nov 29", "Nov 30", "Dec 1",
            "Dec 2", "Dec 3", "Dec 4", "Dec 5", "Dec 6", "Dec 7", "Dec 8", "Dec 9", "Dec 10", "Dec 11",
            "Dec 12", "Dec 13", "Dec 14", "Dec 15", "Dec 16", "Dec 17", "Dec 18", "Dec 19", "Dec 20", "Dec 21",
        ],
        "current": [
            4240, 3790, 3770, 3770, 3960, 5410, 4590, 4340, 4590, 3950, 4330, 4360, 4600, 5120, 4890,
            4150, 4200, 4230, 4260, 4690, 4880, 4890, 4440, 4400, 4590, 4520, 4670, 5070, 5160, 4260,
        ],
        "previous": [
            3690, 3880, 3910, 2900, 3040, 3150, 3530, 3570, 4400, 3880, 3050, 3210, 3650, 3730, 3740,
            4280, 3900, 3600, 3340, 3480, 3690, 3880, 4590, 4020, 3540, 3480, 3650, 3910, 4400, 4480,
        ],
        "dates": "Nov 22 – Dec 21",
        "before": "the 30 days before",
        "per": "day",
    },
    "12 months": {
        "labels": ["Dec", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov"],
        "current": [114300, 80300, 76500, 90300, 90000, 98500, 98700, 93500, 99400, 103000, 113300, 128500],
        "previous": [93800, 64700, 61900, 71900, 71200, 78100, 77700, 72800, 77600, 78700, 85500, 101200],
        "dates": "Dec 2025 – Nov 2026",
        "before": "the year before",
        "per": "month",
    },
}


def money(amount: int) -> str:
    return f"${amount:,}"


def change(current: list, previous: list) -> float:
    """How much the total moved from the period before, in percent, to one decimal place."""
    return round((sum(current) - sum(previous)) / sum(previous) * 100, 1)


def when(data: dict, i: int) -> str:
    """When point `i` was, the way a sentence says it: "on Nov 27", "in Nov"."""
    return ("in " if data["per"] == "month" else "on ") + data["labels"][i]


def peak(current: list) -> int:
    """Where the highest point is."""
    return current.index(max(current))


def describe(data: dict) -> str:
    """The chart in words, for screen readers: a canvas has nothing in it to read out."""
    moved = change(data["current"], data["previous"])
    way = "up" if moved >= 0 else "down"
    return (
        f"Revenue, {data['dates']}: {money(sum(data['current']))}, {way} {abs(moved)}% on {data['before']}. "
        f"Highest {when(data, peak(data['current']))}, {money(max(data['current']))}."
    )


@component
def Stat(label: str, value: str, note: str):
    return div(
        className="min-w-0 px-5 py-4 sm:px-6",
        children=[
            p(label, className="text-xs font-medium text-zinc-500"),
            p(value, className="mt-1 text-xl font-semibold tracking-tight text-zinc-950 tabular-nums"),
            p(note, className="mt-0.5 truncate text-xs text-zinc-500"),
        ],
    )


@component
def Key(label: str, dashed: bool):
    line = "border-t-2 border-dashed border-zinc-400" if dashed else "border-t-2 border-zinc-900"
    return span(
        className="inline-flex items-center gap-2 text-xs text-zinc-600",
        children=[span(className=f"w-4 {line}"), span(label)],
    )


@component
def Revenue():
    picked, set_picked = state("30 days")
    compare, set_compare = state(False)
    as_table, set_as_table = state(False)

    data = RANGES[picked]
    labels = data["labels"]
    current = data["current"]
    previous = data["previous"] if compare else []
    moved = change(current, data["previous"])
    # The same numbers as a table: exact, and easier for some people to read than a line.
    columns = [
        {"key": "when", "label": data["per"].capitalize(), "sortable": False},
        {"key": "current", "label": "This period", "align": "right"},
    ] + ([{"key": "previous", "label": "Period before", "align": "right"}] if compare else [])
    rows = [
        {"when": labels[i], "current": current[i], "previous": data["previous"][i]}
        for i in range(len(labels))
    ]

    return div(
        className="w-full max-w-3xl overflow-hidden rounded-2xl bg-white "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07]",
        children=[
            div(
                className="px-5 pt-5 sm:px-6",
                children=[
                    h1("Revenue", className="text-base font-semibold tracking-tight text-zinc-950"),
                    p(f"Orbit store · {data['dates']}", className="mt-0.5 text-sm text-zinc-500"),
                ],
            ),
            Tabs(
                list(RANGES),
                picked,
                on_select=set_picked,
                variant="pills",
                className="mx-5 mt-4 sm:mx-6",
                children=[
                    div(
                        className="flex flex-col",
                        children=[
                            div(
                                className="grid grid-cols-2 border-y border-zinc-100 sm:grid-cols-3 sm:divide-x sm:divide-zinc-100",
                                children=[
                                    div(
                                        className="col-span-2 border-b border-zinc-100 px-5 py-4 sm:col-span-1 sm:border-b-0 sm:px-6",
                                        children=[
                                            p("Total", className="text-xs font-medium text-zinc-500"),
                                            div(
                                                className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1",
                                                children=[
                                                    span(
                                                        money(sum(current)),
                                                        className="text-xl font-semibold tracking-tight text-zinc-950 tabular-nums",
                                                    ),
                                                    span(
                                                        className="inline-flex items-center gap-1 rounded-full px-1.5 py-0.5 text-xs font-medium "
                                                        + ("bg-emerald-50 text-emerald-700" if moved >= 0 else "bg-red-50 text-red-700"),
                                                        children=[
                                                            Icon("trending-up" if moved >= 0 else "trending-down", size=14),
                                                            span(f"{moved:+.1f}%"),
                                                        ],
                                                    ),
                                                ],
                                            ),
                                            p(f"against {data['before']}", className="mt-0.5 text-xs text-zinc-500"),
                                        ],
                                    ),
                                    Stat(
                                        f"Average a {data['per']}",
                                        money(round(sum(current) / len(current))),
                                        f"over {len(current)} {data['per']}s",
                                    ),
                                    Stat(f"Best {data['per']}", money(max(current)), when(data, peak(current))),
                                ],
                            ),
                            div(
                                className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 px-5 pt-4 sm:px-6",
                                children=[
                                    div(
                                        className="flex flex-wrap items-center gap-x-4 gap-y-1",
                                        children=[
                                            Key("This period", dashed=False) if not as_table else None,
                                            Key("Period before", dashed=True) if compare and not as_table else None,
                                        ],
                                    ),
                                    Switch(compare, on_change=set_compare, label="Compare with the period before"),
                                ],
                            ),
                            # New lists in `labels`, `current` or `previous` draw the chart again: spidder calls
                            # what the last draw returned, which takes that chart down, then this.
                            div(
                                className="px-3 pt-3 pb-2 sm:px-4",
                                children=[
                                    div(
                                        className="relative h-64",
                                        role="img",
                                        aria_label=describe(data),
                                        use=lambda element: draw_chart(element, labels, current, previous, "line"),
                                    )
                                    if not as_table
                                    else None,
                                ],
                            )
                            if not as_table
                            else None,
                            div(
                                className="px-5 pt-4 pb-5 sm:px-6",
                                children=[
                                    Table(
                                        columns,
                                        rows,
                                        cell=lambda row, column: span(money(row[column]), className="tabular-nums")
                                        if column != "when"
                                        else None,
                                        label=f"Revenue, {data['dates']}",
                                        page_size=5,
                                    )
                                    if as_table
                                    else None,
                                ],
                            )
                            if as_table
                            else None,
                            div(
                                className="border-t border-zinc-100 px-3 py-2 sm:px-4",
                                children=[
                                    Button(
                                        "Show as a chart" if as_table else "Show as a table",
                                        on_click=lambda: set_as_table(not as_table),
                                        variant="ghost",
                                        size="sm",
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
