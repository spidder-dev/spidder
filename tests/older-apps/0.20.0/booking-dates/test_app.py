from datetime import date, timedelta

from spidder.testing import Screen, click, render

from app import Booking, is_weekend, nights_between, plus, short

DAY_NAMES = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
MONTH_NAMES = ["January", "February", "March", "April", "May", "June", "July", "August",
               "September", "October", "November", "December"]


def ahead(days: int) -> date:
    return date.today() + timedelta(days=days)


def pick(screen: Screen, which: int, day: date):
    """Opens the first (check-in) or second (check-out) picker and picks a day."""
    click(screen.find_all(css="button[aria-haspopup]")[which])
    name = f"{DAY_NAMES[day.weekday()]}, {day.day} {MONTH_NAMES[day.month - 1]} {day.year}"
    if not screen.has(role="gridcell", name=name):
        click(screen.find(role="button", name="Next month"))
    click(screen.find(role="gridcell", name=name))


def expected_total(start: date, nights: int) -> str:
    weekends = len([n for n in range(nights) if (start + timedelta(days=n)).weekday() in (4, 5)])
    return f"${(nights - weekends) * 185 + weekends * 225 + 60:,}"


def test_dates_are_worked_out_from_iso_strings():
    assert plus("2026-12-30", 3) == "2027-01-02"
    assert nights_between("2026-12-30", "2027-01-02") == 3
    assert short("2027-01-08") == "Fri 8 Jan"
    assert is_weekend("2027-01-08") and is_weekend("2027-01-09")
    assert not is_weekend("2027-01-10")


def test_the_price_is_worked_out_night_by_night():
    screen = render(Booking())
    assert screen.has(text="Total for 3 nights")
    assert screen.has(text=expected_total(ahead(7), 3))


def test_a_new_check_out_changes_the_price():
    screen = render(Booking())
    pick(screen, 1, ahead(9))
    assert screen.has(text="Total for 2 nights")
    assert screen.has(text=expected_total(ahead(7), 2))


def cell(screen: Screen, day: date):
    name = f"{DAY_NAMES[day.weekday()]}, {day.day} {MONTH_NAMES[day.month - 1]} {day.year}"
    if not screen.has(role="gridcell", name=name):
        click(screen.find(role="button", name="Previous month" if day < ahead(10) else "Next month"))
    return screen.find(role="gridcell", name=name)


def test_check_out_cant_be_too_soon_or_too_late():
    screen = render(Booking())
    click(screen.find_all(css="button[aria-haspopup]")[1])
    too_soon = cell(screen, ahead(8))
    assert too_soon.attr("aria-disabled") == "true"
    click(too_soon)
    assert screen.has(text="Total for 3 nights")
    assert cell(screen, ahead(7 + 14)).attr("aria-disabled") is None
    assert cell(screen, ahead(7 + 15)).attr("aria-disabled") == "true"


def test_moving_check_in_past_check_out_keeps_the_nights():
    screen = render(Booking())
    pick(screen, 0, ahead(20))
    assert screen.has(text="Total for 3 nights")
    assert screen.has(text=f"Check-out moved to {short(ahead(23).isoformat())}, to keep your 3 nights.")


def test_a_booked_night_stops_the_booking():
    screen = render(Booking())
    pick(screen, 1, ahead(14))
    assert screen.find(role="alert").text == f"The {short(ahead(12).isoformat())} night is already booked. Pick dates around it."
    assert screen.find(role="button", name="Reserve").disabled


def test_reserving_confirms_the_stay():
    screen = render(Booking())
    click(screen.find(role="button", name="Reserve"))
    assert screen.has(text="You're booked")
    assert screen.has(text=f"{short(ahead(7).isoformat())} to {short(ahead(10).isoformat())}, 3 nights, {expected_total(ahead(7), 3)}.")
    click(screen.find(role="button", name="Book other dates"))
    assert screen.has(role="button", name="Reserve")
