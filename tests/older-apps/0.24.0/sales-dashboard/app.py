"""A sales dashboard.

A shop's year on one page: sales, orders and the average order, each with
its change, its trend and how close it is to its goal, then the months,
the channels and the quarters. Pick a region and all of it follows, because
every number is added up from the same rows.
"""

from spidder import component, state, div, h1, p, span
from spidder.ui import Badge, BarChart, Card, Donut, GoalBars, Stat, Tabs


MONTHS = ["Dec", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov"]
QUARTERS = ["Dec – Feb", "Mar – May", "Jun – Aug", "Sep – Nov"]
REGIONS = ["World", "Europe", "Americas", "Asia"]
CHANNELS = ["Online", "Stores", "Partners"]

# A row for each region and channel: twelve months of sales in dollars, the same months a year before, and orders.
SALES = [
    {
        "region": "Europe", "channel": "Online",
        "sales": [23700, 18100, 17200, 19300, 20000, 20500, 22200, 21200, 20300, 22700, 23800, 26200],
        "sales_before": [19700, 13900, 13200, 15000, 14800, 15300, 15500, 15600, 16400, 16200, 18000, 20500],
        "orders": [307, 232, 217, 243, 253, 268, 288, 281, 273, 301, 310, 343],
        "orders_before": 2444,
    },
    {
        "region": "Europe", "channel": "Stores",
        "sales": [22600, 13700, 14200, 15900, 16600, 18000, 17000, 16000, 18200, 17500, 19800, 24000],
        "sales_before": [18300, 11200, 10400, 13500, 11600, 12800, 14200, 12000, 13100, 14100, 14400, 18200],
        "orders": [245, 147, 159, 180, 186, 205, 195, 182, 206, 200, 230, 271],
        "orders_before": 1781,
    },
    {
        "region": "Europe", "channel": "Partners",
        "sales": [7500, 5100, 4800, 6000, 5800, 6100, 5800, 5900, 6000, 6800, 7700, 7700],
        "sales_before": [5300, 3800, 3700, 4400, 4300, 5200, 4500, 4500, 4800, 4900, 5500, 5700],
        "orders": [68, 48, 46, 58, 54, 60, 55, 56, 58, 65, 77, 77],
        "orders_before": 521,
    },
    {
        "region": "Americas", "channel": "Online",
        "sales": [24900, 17300, 16400, 20100, 19800, 22500, 21500, 19300, 21700, 20700, 23800, 26900],
        "sales_before": [20200, 14600, 15200, 16400, 17700, 19300, 18300, 17700, 18600, 18500, 20500, 24200],
        "orders": [317, 227, 206, 263, 262, 301, 279, 254, 284, 271, 311, 350],
        "orders_before": 2785,
    },
    {
        "region": "Americas", "channel": "Stores",
        "sales": [9500, 6400, 5900, 6800, 6200, 7400, 7300, 6400, 6700, 7100, 7900, 9600],
        "sales_before": [8300, 5500, 4600, 5700, 6000, 6700, 6300, 5900, 5700, 6500, 6900, 8900],
        "orders": [103, 72, 65, 77, 71, 83, 81, 74, 77, 82, 90, 111],
        "orders_before": 837,
    },
    {
        "region": "Americas", "channel": "Partners",
        "sales": [6400, 4800, 4200, 5100, 4700, 5000, 5200, 5400, 5300, 5700, 5800, 6500],
        "sales_before": [5700, 3800, 3600, 4400, 4400, 4500, 4900, 4200, 4700, 4500, 5500, 5800],
        "orders": [59, 44, 40, 47, 43, 49, 48, 51, 52, 55, 56, 62],
        "orders_before": 515,
    },
    {
        "region": "Asia", "channel": "Online",
        "sales": [7400, 5500, 5600, 7000, 6600, 7400, 7400, 7500, 8100, 9000, 9600, 11400],
        "sales_before": [6000, 4800, 4400, 4900, 5100, 5700, 5600, 5200, 5800, 5800, 5900, 7200],
        "orders": [95, 70, 70, 89, 83, 96, 96, 100, 105, 117, 127, 150],
        "orders_before": 836,
    },
    {
        "region": "Asia", "channel": "Stores",
        "sales": [4000, 2800, 2500, 3100, 2900, 3600, 3500, 3600, 3700, 3700, 4600, 5300],
        "sales_before": [3400, 2000, 2100, 2200, 2300, 2500, 2500, 2400, 2600, 2300, 2600, 3400],
        "orders": [45, 30, 27, 34, 32, 40, 40, 40, 41, 43, 54, 61],
        "orders_before": 329,
    },
    {
        "region": "Asia", "channel": "Partners",
        "sales": [8300, 6600, 5700, 7000, 7400, 8000, 8800, 8200, 9400, 9800, 10300, 10900],
        "sales_before": [6900, 5100, 4700, 5400, 5000, 6100, 5900, 5300, 5900, 5900, 6200, 7300],
        "orders": [77, 61, 53, 68, 69, 78, 82, 80, 91, 93, 102, 109],
        "orders_before": 641,
    },
]

# What each region set out to do: sales in each quarter, and orders over the year.
GOALS = [
    {"region": "Europe", "sales": [118000, 126000, 135000, 149000], "orders": 6000},
    {"region": "Americas", "sales": [94000, 102000, 106000, 122000], "orders": 4900},
    {"region": "Asia", "sales": [48000, 58000, 70000, 92000], "orders": 2900},
]


def number(value: float, prefix: str = "", cents: bool = False) -> str:
    """12345.6 as people read it: "12,346", "$12,346", or "$12,345.60" with its cents."""
    return prefix + (f"{value:,.2f}" if cents else f"{value:,.0f}")


def change(now: float, before: float) -> float:
    """How much a number moved, in percent, to one decimal place."""
    return round((now - before) / before * 100, 1)


def by_month(rows: list, key: str) -> list:
    """The rows' twelve months added together."""
    return [sum([row[key][m] for row in rows]) for m in range(12)]


def figures(region: str) -> dict:
    """Every number on the page, for one region or the whole world."""
    rows = [row for row in SALES if region in ("World", row["region"])]
    goals = [goal for goal in GOALS if region in ("World", goal["region"])]
    months, before = by_month(rows, "sales"), by_month(rows, "sales_before")
    orders = by_month(rows, "orders")
    return {
        "sales": sum(months),
        "sales_before": sum(before),
        "sales_goal": sum([sum(goal["sales"]) for goal in goals]),
        "orders": sum(orders),
        "orders_before": sum([row["orders_before"] for row in rows]),
        "orders_goal": sum([goal["orders"] for goal in goals]),
        "sales_trend": months,
        "orders_trend": orders,
        "average_trend": [months[m] / orders[m] for m in range(12)],
        "months": [{"month": month, "this": months[m], "before": before[m]} for m, month in enumerate(MONTHS)],
        "channels": [
            {"channel": channel, "sales": sum([sum(row["sales"]) for row in rows if row["channel"] == channel])}
            for channel in CHANNELS
        ],
        "quarters": [
            {"quarter": quarter, "sales": sum(months[q * 3 : q * 3 + 3]), "goal": sum([goal["sales"][q] for goal in goals])}
            for q, quarter in enumerate(QUARTERS)
        ],
    }


def describe(data: dict) -> str:
    """What the cards don't say: how far off the goal is, the best month, and where the sales come from."""
    gap = data["sales"] - data["sales_goal"]
    month = max(data["months"], key=lambda row: row["this"])
    channel = max(data["channels"], key=lambda row: row["sales"])
    return (
        f"{number(abs(gap), '$')} {'over' if gap >= 0 else 'short of'} the year's sales goal. "
        f"{month['month']} was the best month, with {number(month['this'], '$')}, "
        f"and {channel['channel']} the biggest channel, with {round(channel['sales'] / data['sales'] * 100)}% of sales."
    )


@component
def SalesCard(label: str, now: float, before: float, goal: float, trend: list, prefix: str = "", cents: bool = False):
    """A number, and what you'd ask next: is it moving, and is it enough?"""
    share = now / goal * 100
    met, close = share >= 100, share >= 95
    status = "Goal met" if met else "Nearly there" if close else "Behind goal"
    return Card(
        "",
        Stat(
            label, number(now, prefix, cents), change=change(now, before), since="vs the year before", trend=trend,
            className="bg-transparent p-0 shadow-none ring-0",
        ),
        div(
            div(
                # Rounded down: 99.7% of a goal isn't the goal.
                span(f"{int(share)}% of goal", className="font-medium text-zinc-900 dark:text-zinc-100"),
                Badge(status, tone="green" if met else "slate" if close else "amber"),
                className="flex items-center justify-between gap-2",
            ),
            # The words round it say the same, so a screen reader skips the bar.
            div(
                div(
                    style=f"width: {min(share, 100)}%",
                    className="h-full rounded-full " + ("bg-emerald-600" if met else "bg-accent" if close else "bg-amber-600"),
                ),
                aria_hidden="true",
                className="mt-3 h-1.5 overflow-hidden rounded-full bg-zinc-950/[0.07] dark:bg-white/[0.09]",
            ),
            div(
                span(f"{number(abs(goal - now), prefix, cents)} {'over' if met else 'to go'}"),
                span(span("Goal ", className="sr-only"), number(goal, prefix, cents)),
                className="mt-2 flex justify-between gap-2 text-zinc-500 dark:text-zinc-400 tabular-nums",
            ),
            className="border-t border-zinc-950/[0.06] dark:border-white/10 pt-4 text-sm",
        ),
        className="gap-4 p-5",
    )


@component
def SalesDashboard():
    region, set_region = state("World")
    data = figures(region)

    return div(
        h1("Sales", className="text-2xl font-semibold tracking-tight text-zinc-950 dark:text-zinc-50"),
        p("Orbit store · Dec 2025 – Nov 2026", className="mt-1 mb-5 text-sm text-zinc-500 dark:text-zinc-400"),
        Tabs(
            REGIONS,
            region,
            set_region,
            div(
                p(describe(data), aria_live="polite", className="text-sm text-zinc-600 dark:text-zinc-400"),
                div(
                    SalesCard("Sales", data["sales"], data["sales_before"], data["sales_goal"], data["sales_trend"], prefix="$"),
                    SalesCard("Orders", data["orders"], data["orders_before"], data["orders_goal"], data["orders_trend"]),
                    SalesCard(
                        "Average order",
                        data["sales"] / data["orders"],
                        data["sales_before"] / data["orders_before"],
                        data["sales_goal"] / data["orders_goal"],
                        data["average_trend"],
                        prefix="$",
                        cents=True,
                    ),
                    className="grid gap-4 md:grid-cols-3",
                ),
                Card(
                    "Sales by month",
                    BarChart(
                        data["months"], x="month", y=["this", "before"], names=["This year", "Year before"],
                        label=f"Sales by month, {region}", prefix="$", height=200,
                    ),
                    className="gap-4 p-5",
                ),
                div(
                    Card(
                        "Sales by channel",
                        Donut(data["channels"], name="channel", value="sales", caption="12 months", label=f"Sales by channel, {region}", prefix="$"),
                        className="gap-4 p-5",
                    ),
                    Card(
                        "Each quarter against its goal",
                        GoalBars(data["quarters"], name="quarter", value="sales", goal="goal", label=f"Sales against goal, {region}", prefix="$"),
                        className="gap-4 p-5",
                    ),
                    className="grid gap-4 md:grid-cols-2",
                ),
                className="flex flex-col gap-4",
            ),
        ),
        className="w-full max-w-4xl",
    )
