"""Python's json module, in helpers, imported by tests/fixtures/stdlib.py.

tools/stdlib-oracle.py runs each one in CPython; tests/stdlib.mjs runs the
same calls on what spidder compiled, and requires the same answers, or the
same exception with the same message. Plain Python: nothing here imports
spidder. Both ways to import are used.
"""

import json
from dataclasses import dataclass
from json import JSONDecodeError, dumps, loads


@dataclass
class Point:
    x: int
    y: int


def dumped(obj):
    return json.dumps(obj)


def indented(obj, indent):
    return dumps(obj, indent=indent)


def sorted_keys(obj):
    return json.dumps(obj, sort_keys=True)


def compact(obj):
    return json.dumps(obj, separators=(",", ":"))


def unicode(obj):
    return json.dumps(obj, ensure_ascii=False)


def strict(obj):
    return json.dumps(obj, allow_nan=False)


def everything(obj):
    return json.dumps(obj, indent="\t", sort_keys=True, ensure_ascii=False, separators=(",", " = "))


def tuples():
    return dumps((1, [2, (3,)], ()))


def a_set():
    return dumps({1, 2})


def a_record():
    return dumps(Point(1, 2))


def a_record_as_dict():
    return dumps({"p": [Point(1, 2)]})


def circular():
    mine = []
    mine.append(mine)
    return dumps(mine)


def loaded(text):
    return json.loads(text)


def loaded_as(text):
    return loads(text)


def caught(text):
    try:
        return loads(text)
    except JSONDecodeError as e:
        return f"caught: {e}"


def caught_by_module(text):
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return "caught by json.JSONDecodeError"


def caught_as_value_error(text):
    try:
        return json.loads(text)
    except ValueError as e:
        return f"a ValueError: {e}"


def round_trip(obj):
    return loads(dumps(obj)) == obj


def settings(text):
    """A helper as an app writes one: saved settings, with defaults."""
    try:
        saved = json.loads(text)
    except ValueError:
        saved = {}
    return {"theme": saved.get("theme", "light"), "size": saved.get("size", 14)}
