"""Python's datetime module, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. Dates are not JSON, so helpers give
their repr() or str(). Nothing here reads the local time, which differs
between machines: tests/stdlib.mjs checks that against the browser. Plain
Python: nothing here imports spidder. Both ways to import are used.
"""

import datetime
from datetime import date, time, timedelta, timezone
from datetime import datetime as moment

IST = timezone(timedelta(hours=5, minutes=30))


def make_date(y, m, d):
    return f"{date(y, m, d)!r}"


def make_moment(y, m, d, hh, mm, ss, us):
    return f"{moment(y, m, d, hh, mm, ss, us)!r}"


def make_time(hh, mm, ss, us):
    return f"{time(hh, mm, ss, us)!r} {time(hh, mm, ss, us)}"


def delta(days, seconds, micros, millis, minutes, hours, weeks):
    made = timedelta(days, seconds, micros, millis, minutes, hours, weeks)
    return [f"{made!r}", str(made), made.days, made.seconds, made.microseconds, made.total_seconds()]


def shown(y, m, d):
    day = date(y, m, d)
    return [str(day), f"{day!r}", day.isoformat(), f"{day}", day.year, day.month, day.day, day.weekday(), day.isoweekday(), day.toordinal(), day.ctime()]


def shown_moment(y, m, d, hh, mm, ss, us):
    at = moment(y, m, d, hh, mm, ss, us, tzinfo=IST)
    return [str(at), f"{at!r}", at.isoformat(), at.isoformat(" ", "minutes"), at.isoformat(timespec="milliseconds"),
            str(at.date()), str(at.time()), str(at.utcoffset()), at.tzname(), at.timestamp(), at.hour, at.microsecond]


def formatted(y, m, d, hh, mm, ss, us, pattern):
    return moment(y, m, d, hh, mm, ss, us).strftime(pattern)


def formatted_aware(pattern):
    return moment(2024, 1, 31, 13, 5, 9, 123, tzinfo=IST).strftime(pattern)


def formatted_date(y, m, d, pattern):
    return date(y, m, d).strftime(pattern)


def in_fstring(y, m, d):
    day = date(y, m, d)
    return f"{day:%A %d %B %Y} | {day} | {moment(y, m, d, 9, 5):%H:%M on %a} | {time(7, 30):%I:%M %p}"


def bad_spec():
    return f"{timedelta(1):%d}"


def plus_days(y, m, d, n):
    return f"{date(y, m, d) + timedelta(days=n)!r}"


def ordered(y, m, d, n):
    # A date plus a timedelta, abs() of one and sum() from one are not
    # numbers: comparing them is Python's comparison, not JavaScript's.
    day = date(y, m, d)
    later = day + timedelta(days=n)
    total = sum([timedelta(hours=1), timedelta(minutes=n)], timedelta())
    return [later > day, later < day, later == day, abs(day - later) <= timedelta(days=1), total > timedelta(hours=1)]


def days_between(a, b):
    return (date.fromisoformat(b) - date.fromisoformat(a)).days


def arithmetic():
    start = moment(2024, 1, 31, 23, 30)
    a, b = timedelta(days=1, hours=2), timedelta(hours=5)
    return [f"{start + timedelta(hours=1)!r}", f"{start - timedelta(days=31)!r}", f"{timedelta(hours=1) + start!r}",
            f"{moment(2024, 3, 1) - start!r}", f"{a + b!r}", f"{a - b!r}", f"{a * 2!r}", f"{3 * b!r}", f"{a * 0.5!r}",
            a / b, a // b, f"{a % b!r}", f"{a / 4!r}", f"{a // 3!r}", f"{-a!r}", f"{abs(-a)!r}", a > b, a == timedelta(seconds=93600),
            f"{date(2024, 1, 31) - timedelta(days=1, hours=23)!r}"]


def operator_error(which):
    day, gap = date(2024, 1, 1), timedelta(days=1)
    if which == 1:
        return day + 1
    if which == 2:
        return 1 + day
    if which == 3:
        return day < moment(2024, 1, 1)
    if which == 4:
        return moment(2024, 1, 1) - moment(2024, 1, 1, tzinfo=timezone.utc)
    if which == 5:
        return moment(2024, 1, 1) < moment(2024, 1, 1, tzinfo=timezone.utc)
    if which == 6:
        return gap / 0
    if which == 7:
        return gap * "a"
    if which == 8:
        return date(9999, 12, 31) + gap
    if which == 9:
        return day.hour
    if which == 10:
        return gap // timedelta(0)
    return day - gap * 1000000


def equality():
    naive, utc = moment(2024, 1, 1, 5, 30), moment(2024, 1, 1, tzinfo=timezone.utc)
    return [date(2024, 1, 1) == moment(2024, 1, 1), naive == utc, utc == moment(2024, 1, 1, 5, 30, tzinfo=IST),
            date(2024, 1, 1) == date(2024, 1, 1), len({date(2024, 1, 1), date(2024, 1, 1), date(2024, 1, 2)}),
            utc in {moment(2024, 1, 1, 5, 30, tzinfo=IST)}, bool(timedelta(0)), bool(timedelta(microseconds=1)),
            [str(d) for d in sorted([date(2024, 3, 1), date(2023, 12, 31), date(2024, 1, 15)])],
            str(max(timedelta(1), timedelta(hours=30))), str(min([moment(2024, 1, 2), moment(2024, 1, 1, 23)]))]


def zones():
    return [f"{timezone.utc!r}", str(timezone.utc), str(IST), f"{IST!r}", f"{timezone(timedelta(hours=-3), 'BRT')!r}",
            str(timezone(timedelta(hours=-3), "BRT")), f"{timezone(timedelta(0))!r}", f"{datetime.UTC!r}",
            str(moment(2024, 1, 31, 10, 30, tzinfo=timezone.utc).astimezone(IST)),
            str(moment(2024, 1, 31, 23, 0, tzinfo=IST).astimezone(timezone.utc)), str(datetime.timezone(-timedelta(hours=5, minutes=45)))]


def bad_zone(hours):
    return timezone(timedelta(hours=hours))


def from_iso(text):
    return f"{moment.fromisoformat(text)!r}"


def from_iso_date(text):
    return f"{date.fromisoformat(text)!r}"


def from_iso_time(text):
    return f"{time.fromisoformat(text)!r}"


def parsed(text, pattern):
    return f"{moment.strptime(text, pattern)!r}"


def from_stamp(seconds):
    return f"{moment.fromtimestamp(seconds, timezone.utc)!r} {moment.fromtimestamp(seconds, IST)}"


def from_ordinal(n):
    return f"{date.fromordinal(n)!r}"


def replaced(y, m, d):
    day, at = date(y, m, d), moment(y, m, d, 10, 30, tzinfo=IST)
    return [f"{day.replace(month=2)!r}", f"{day.replace(2025)!r}", f"{at.replace(hour=0, tzinfo=None)!r}",
            f"{at.replace(day=1, minute=5)!r}", f"{time(10, 30).replace(second=5)!r}"]


def combined():
    return f"{moment.combine(date(2024, 1, 31), time(10, 30, tzinfo=IST))!r} {datetime.datetime.combine(date(2024, 1, 31), time(8))}"


def by_module():
    start = datetime.date(2024, 1, 31)
    return [str(start + datetime.timedelta(weeks=1)), f"{datetime.datetime(2024, 1, 31, 10, tzinfo=datetime.timezone.utc)!r}",
            str(datetime.datetime.strptime("31.01.2024", "%d.%m.%Y").date()), datetime.MINYEAR, datetime.MAXYEAR]


def countdown(launch, today):
    """A helper as an app writes one."""
    left = date.fromisoformat(launch) - date.fromisoformat(today)
    if left.days < 0:
        return "launched"
    weeks, days = left.days // 7, left.days % 7
    return f"{weeks} weeks and {days} days, on {date.fromisoformat(launch):%a %d %b}"
