"""time, uuid and zoneinfo, as helpers: tools/stdlib-oracle.py runs each in CPython."""

import time
import uuid
from datetime import datetime, timedelta, timezone
from uuid import NAMESPACE_DNS, NAMESPACE_URL, UUID, uuid4, uuid5
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError


def clocks():
    start = time.time()
    first = time.monotonic()
    second = time.monotonic()
    counter = time.perf_counter_ns()
    return [start > 1.7e9, second >= first, time.perf_counter() >= 0, counter > 0, time.monotonic_ns() > 0, len(time.strftime("%Y-%m-%d %H:%M"))]


def named(namespace, name):
    space = NAMESPACE_DNS if namespace == "dns" else NAMESPACE_URL if namespace == "url" else uuid.NAMESPACE_OID
    made = uuid5(space, name)
    return [str(made), made.version, made.hex, made.urn]


def parsed(text):
    made = UUID(text)
    return [str(made), repr(made), made.hex, made.version]


def fresh():
    made = uuid4()
    text = str(made)
    return [made.version, len(text), text[14], text.count("-"), made != uuid4(), UUID(text) == made]


def ordered(a, b):
    first, second = UUID(a), UUID(b)
    return [first < second, first == second, len({first: 1, second: 2}), str(min(first, second))]


def zoned(key, year, month, day, hour, minute):
    moment = datetime(year, month, day, hour, minute, tzinfo=ZoneInfo(key))
    return [moment.isoformat(), moment.tzname(), str(moment.utcoffset()), str(moment.dst()), repr(moment), moment.strftime("%H:%M %Z %z")]


def folded(key, year, month, day, hour, minute):
    early = datetime(year, month, day, hour, minute, tzinfo=ZoneInfo(key))
    late = early.replace(fold=1)
    return [str(early.utcoffset()), str(late.utcoffset()), early.tzname(), late.tzname(), early == late, early.fold, late.fold]


def from_utc(key, year, month, day, hour, minute):
    moment = datetime(year, month, day, hour, minute, tzinfo=timezone.utc).astimezone(ZoneInfo(key))
    return [repr(moment), moment.fold, moment.isoformat(), str(moment)]


def converted(source, target, year, month, day, hour):
    moment = datetime(year, month, day, hour, tzinfo=ZoneInfo(source))
    there = moment.astimezone(ZoneInfo(target))
    return [there.isoformat(), there == moment, there.tzname(), moment.timestamp() == there.timestamp()]


def across(key):
    zone = ZoneInfo(key)
    before = datetime(2024, 11, 2, 12, tzinfo=zone)
    after = before + timedelta(days=1)
    gap = after.astimezone(timezone.utc) - before.astimezone(timezone.utc)
    return [str(after), str(after - before), str(gap), before < after, after.utcoffset() == before.utcoffset()]


def zone_values(key):
    zone = ZoneInfo(key)
    clock = datetime(2024, 7, 1, 12).time().replace(tzinfo=zone)
    return [
        repr(zone), str(zone), zone.key, zone == ZoneInfo(key), {zone: 1}[ZoneInfo(key)],
        str(zone.utcoffset(None)), zone.tzname(None), str(zone.dst(None)), str(zone.utcoffset(datetime(2024, 1, 15))), zone.tzname(datetime(2024, 7, 15)),
        repr(clock), str(clock.utcoffset()), clock.tzname(), clock.isoformat(),
    ]


def found(key):
    try:
        return str(ZoneInfo(key))
    except ZoneInfoNotFoundError as error:
        return "not found: " + str(error)


def found_as_key_error(key):
    try:
        return str(ZoneInfo(key))
    except KeyError:
        return "a KeyError"


def zone(key):
    return str(ZoneInfo(key))
