"""A chart from your data.

A shop's revenue, drawn by spidder.ui's LineChart. Pick a range and the
chart shows that range's numbers; turn on the comparison and the period
before it is drawn behind, in grey. The totals and the sentence that sums
the chart up are worked out in Python, and the chart's Table button shows
the same numbers for anyone who wants them exact.
"""

from spidder import component, state, div, h1, p
from spidder.ui import LineChart, Stat, Switch, Tabs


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
    """The chart in a sentence: the dates, the total, which way it moved, and the best point."""
    moved = change(data["current"], data["previous"])
    way = "up" if moved >= 0 else "down"
    return (
        f"Revenue, {data['dates']}: {money(sum(data['current']))}, {way} {abs(moved)}% on {data['before']}. "
        f"Highest {when(data, peak(data['current']))}, {money(max(data['current']))}."
    )


@component
def Revenue():
    picked, set_picked = state("30 days")
    compare, set_compare = state(False)

    data = RANGES[picked]
    current = data["current"]
    moved = change(current, data["previous"])
    # A row per point, as LineChart takes them: the label, this period, and the one before.
    rows = [
        {"when": label, "this": current[i], "before": data["previous"][i]}
        for i, label in enumerate(data["labels"])
    ]

    return div(
        div(
            h1("Revenue", className="text-base font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
            p(f"Orbit store · {data['dates']}", className="mt-0.5 text-sm text-zinc-500 dark:text-zinc-400"),
            className="px-5 pt-5 sm:px-6",
        ),
        Tabs(
            list(RANGES),
            picked,
            set_picked,
            div(
                div(
                    Stat("Total", money(sum(current)), change=moved, since=f"vs {data['before']}"),
                    Stat(f"Average a {data['per']}", money(round(sum(current) / len(current))), since=f"over {len(current)} {data['per']}s"),
                    Stat(f"Best {data['per']}", money(max(current)), since=when(data, peak(current))),
                    className="grid gap-3 sm:grid-cols-3",
                ),
                Switch(compare, set_compare, label="Compare with the period before"),
                p(describe(data), className="text-sm text-zinc-600 dark:text-zinc-400"),
                # One more key draws the period before, in grey behind this one.
                LineChart(
                    rows,
                    x="when",
                    y=["this", "before"] if compare else "this",
                    names=["This period", "Period before"] if compare else None,
                    label=f"Revenue, {data['dates']}",
                    prefix="$",
                ),
                className="flex flex-col gap-5 px-5 py-5 sm:px-6",
            ),
            variant="pills",
            className="mx-5 mt-4 sm:mx-6",
        ),
        className="w-full max-w-3xl overflow-hidden rounded-2xl bg-white dark:bg-zinc-900 pb-1 "
        "shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] ring-1 ring-zinc-950/[0.07] dark:ring-white/10",
    )
