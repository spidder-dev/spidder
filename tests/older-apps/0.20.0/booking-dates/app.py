"""Booking dates.

Two date pickers for a stay: check-out can only fall after check-in, the
stay has a minimum and a maximum length, nights already taken can't be
booked, and the price is worked out night by night, with weekends costing
more.
"""

from datetime import date, timedelta

from spidder import component, state, div, h1, h2, li, p, span, ul
from spidder.ui import Alert, Button, DatePicker, Icon

WEEKNIGHT = 185
WEEKEND = 225
CLEANING = 60
MIN_NIGHTS = 2
MAX_NIGHTS = 14
DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]


# Days travel as ISO strings, "2027-01-08", the way DatePicker gives and takes them.
def plus(day: str, days: int) -> str:
    return (date.fromisoformat(day) + timedelta(days=days)).isoformat()


def nights_between(start: str, end: str) -> int:
    return (date.fromisoformat(end) - date.fromisoformat(start)).days


def short(day: str) -> str:
    """Fri 8 Jan."""
    return f"{DAYS[date.fromisoformat(day).weekday()]} {int(day[8:])} {MONTHS[int(day[5:7]) - 1]}"


def is_weekend(night: str) -> bool:
    # A night is named by the day it starts: Friday and Saturday nights cost more.
    return date.fromisoformat(night).weekday() in (4, 5)


def dollars(amount: int) -> str:
    return f"${amount:,}"


@component
def Line(label: str, amount: str, strong: bool = False):
    return div(
        className="flex items-baseline justify-between gap-4 " + ("text-base font-semibold text-zinc-950" if strong else "text-sm text-zinc-600"),
        children=[span(label), span(amount, className="tabular-nums")],
    )


@component
def Booking():
    today = date.today().isoformat()
    # Nights someone else has booked. A real app would load these.
    taken = [plus(today, 12), plus(today, 13)]
    check_in, set_check_in = state(plus(today, 7))
    check_out, set_check_out = state(plus(today, 10))
    moved, set_moved = state("")
    booked, set_booked = state(False)

    # The stay, night by night, worked out again whenever either date changes.
    nights = nights_between(check_in, check_out) if check_in and check_out else 0
    stay = [plus(check_in, n) for n in range(nights)]
    weekends = len([night for night in stay if is_weekend(night)])
    clash = [night for night in stay if night in taken]
    total = (nights - weekends) * WEEKNIGHT + weekends * WEEKEND + CLEANING

    def pick_check_in(day: str):
        set_check_in(day)
        # A check-out that no longer makes a stay moves with check-in, keeping as many nights.
        if check_out and not MIN_NIGHTS <= nights_between(day, check_out) <= MAX_NIGHTS:
            keep = min(max(nights, MIN_NIGHTS), MAX_NIGHTS)
            set_check_out(plus(day, keep))
            set_moved(f"Check-out moved to {short(plus(day, keep))}, to keep your {keep} nights.")
        else:
            set_moved("")

    def pick_check_out(day: str):
        set_check_out(day)
        set_moved("")

    return div(
        className="grid w-full max-w-3xl rounded-2xl bg-white shadow-[0_1px_2px_rgb(24_24_27/0.04),0_16px_40px_-12px_rgb(24_24_27/0.12)] "
        "ring-1 ring-zinc-950/[0.07] md:grid-cols-[1fr_20rem]",
        children=[
            div(
                className="flex flex-col gap-4 p-5 sm:p-6",
                children=[
                    # The cabin's colours, standing in for its photo.
                    div(
                        aria_hidden="true",
                        className="flex h-32 items-end gap-2 rounded-xl bg-[#dfe4d8] p-3 md:h-40",
                        children=[
                            span(className="h-14 w-20 rounded-lg bg-[#b9c4ad] md:h-20"),
                            span(className="h-9 w-12 rounded-lg bg-[#c9b79c] md:h-12"),
                        ],
                    ),
                    div(
                        children=[
                            h1("Fernhill Cabin", className="text-base font-semibold tracking-tight text-zinc-950"),
                            p("Windermere, Lake District · Sleeps 4", className="mt-0.5 text-sm text-zinc-500"),
                        ],
                    ),
                    p(
                        "A timber cabin above the lake, with a wood stove, a deck facing west and a footpath down to the water.",
                        className="text-sm leading-6 text-zinc-600",
                    ),
                    ul(
                        className="flex flex-col gap-2 text-sm text-zinc-600",
                        children=[
                            li(className="flex items-center gap-2", children=[span(className="text-zinc-400", children=[Icon("clock", size="sm")]), span("Check-in from 3 pm, check-out by 10 am")]),
                            li(className="flex items-center gap-2", children=[span(className="text-zinc-400", children=[Icon("calendar", size="sm")]), span(f"{MIN_NIGHTS} to {MAX_NIGHTS} nights")]),
                            li(className="flex items-center gap-2", children=[span(className="text-zinc-400", children=[Icon("info", size="sm")]), span(f"Booked on the nights of {short(taken[0])} and {short(taken[1])}")]),
                        ],
                    ),
                ],
            ),
            div(
                className="flex flex-col gap-5 border-t border-zinc-100 p-5 sm:p-6 md:border-t-0 md:border-l",
                children=[
                    h2(
                        className="text-sm text-zinc-500",
                        children=[span(dollars(WEEKNIGHT), className="text-xl font-semibold tracking-tight text-zinc-950"), span(" a night")],
                    ),
                    div(
                        role="status",
                        className="flex flex-col items-start gap-2 rounded-xl bg-emerald-50 p-4 text-sm text-emerald-900",
                        children=[
                            span(className="flex items-center gap-2 font-medium", children=[Icon("check", size="sm"), span("You're booked")]),
                            p(f"{short(check_in)} to {short(check_out)}, {nights} nights, {dollars(total)}."),
                            Button("Book other dates", variant="secondary", size="sm", on_click=lambda: set_booked(False)),
                        ],
                    )
                    if booked
                    else div(
                        className="flex flex-col gap-5",
                        children=[
                            div(
                                className="flex flex-col gap-4",
                                children=[
                                    DatePicker(check_in, on_change=pick_check_in, label="Check-in", min=today, max=plus(today, 365), monday_first=True),
                                    # Check-out's range follows check-in, so a stay too short or too long can't be picked.
                                    DatePicker(check_out, on_change=pick_check_out, label="Check-out",
                                               min=plus(check_in, MIN_NIGHTS), max=plus(check_in, MAX_NIGHTS), monday_first=True),
                                    p(moved, aria_live="polite", className="-mt-2 text-xs text-zinc-500 empty:hidden"),
                                ],
                            ),
                            Alert(f"The {short(clash[0])} night is already booked. Pick dates around it.", tone="error")
                            if clash
                            else div(
                                className="flex flex-col gap-2 border-t border-zinc-100 pt-4",
                                children=[
                                    Line(f"{nights - weekends} {'weeknight' if nights - weekends == 1 else 'weeknights'} × {dollars(WEEKNIGHT)}", dollars((nights - weekends) * WEEKNIGHT))
                                    if nights - weekends
                                    else None,
                                    Line(f"{weekends} weekend {'night' if weekends == 1 else 'nights'} × {dollars(WEEKEND)}", dollars(weekends * WEEKEND))
                                    if weekends
                                    else None,
                                    Line("Cleaning", dollars(CLEANING)),
                                    div(className="mt-2 border-t border-zinc-100 pt-3", children=[Line(f"Total for {nights} nights", dollars(total), strong=True)]),
                                ],
                            ),
                            Button("Reserve", on_click=lambda: set_booked(True), disabled=len(clash) > 0, className="w-full"),
                        ],
                    ),
                ],
            ),
        ],
    )
