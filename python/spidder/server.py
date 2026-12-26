"""spidder.server — helpers for your server, in ordinary Python.

    from fastapi import FastAPI
    from spidder.server import table_route

    app = FastAPI()
    table_route(app, "/api/sales", df, columns=["order", "date", "total"])

The route answers one page of a table: sorted, searched and filtered as the
address asks. The data stays on the server, however many rows it has. With
another web framework, or a route of your own, use `table_page`.

This module runs on the server, in Python, unlike the rest of spidder, which
is compiled for the browser: a component can't import it. It needs pandas
only if you give it a DataFrame, and FastAPI only for `table_route`.
"""

import calendar
import csv
import difflib
import heapq
import io
import json
import math
import re
import threading
from array import array
from datetime import date, datetime, time, timedelta
from decimal import Decimal
from typing import Any, Callable, Iterable, Mapping, Sequence, Union
from urllib.parse import parse_qsl

__all__ = ["TableError", "table_chart", "table_csv", "table_keys", "table_page", "table_route"]

# The largest whole number JavaScript keeps exactly.
_EXACT = 2**53 - 1
_LONGEST_SEARCH = 200
_LONGEST_FILTERS = 4000
# How many sorted, searched or filtered orders a table remembers. Each takes
# eight bytes a row: 64 MB in all for a million rows.
_KEPT = 8
# How many charts it remembers. Those are small.
_CHARTS_KEPT = 64
# The bars a chart gets, if it doesn't say how many.
_BARS = 50


class TableError(ValueError):
    """The request asks for something the table can't answer, such as a
    column it doesn't have. Its text says what, for whoever made the
    request: answer with status 422 and that text."""


def table_page(
    data: Any,
    params: Mapping[str, str],
    *,
    columns: Union[Sequence[str], str],
    size: int = 50,
    max_size: int = 500,
    totals: Sequence[str] = (),
) -> dict:
    """One page of `data`, as a dict to answer with.

    `data` is a pandas DataFrame, a list of dicts, or a function that
    returns either, for data that changes or that differs for each user. The
    function must return its rows in the same order every time (a database
    query needs an `ORDER BY`), or rows repeat or go missing between pages.
    The data is never changed.

    `columns` lists the columns to send, in order. Nothing else can be sent,
    sorted, searched or filtered, so a column you leave out stays private.
    `columns="all"` sends every one: only for a prototype, since a column
    added to the data later is then public too.

    `params` is what the address asks, such as FastAPI's
    `request.query_params`:

    - `page`, from 1, and `size`, the rows on a page: `size` of them if not
      said, and never more than `max_size`;
    - `sort`, a column's name, and `dir`, `asc` or `desc`;
    - `search`, text to find in the text columns, whatever its case;
    - `filters`, JSON by column: `{"status": ["Open", null]}` for any of
      these (`null` is a missing value), `{"total": {"min": 10, "max": 50}}`
      for numbers and dates, both included;
    - `hide`, the columns people have hidden, such as `email,phone`, with
      `%2C` for a comma in a name. The search skips them, so it finds no row
      for a reason nobody sees. The rows still have them: to keep a column
      private, leave it out of `columns`;
    - `pick`, the column that tells the rows apart, when people can pick rows.
      It changes nothing, but a column with the same value in two rows, or
      with none in one, is refused: what is done to the picked rows would
      reach others too.

    The answer has the `rows`, the `total` that match, the `page` and `size`
    used, and the `columns`, each with a `key`, a `label` and a `type`:
    `text`, `number`, `date`, `datetime`, `bool` or `numbers`.

    `numbers` is a column that holds a list of numbers in each row, such as a
    customer's sales month by month, for a small chart. A missing one in a
    list is `null`. It can't be sorted or filtered. The whole list is sent
    with its row, so keep it to what a small chart can show.

    `totals` lists the number columns to add up, such as `totals=["price"]`.
    The answer then has their `totals` too, `{"price": 1043221.5}`: over every
    row that matches, not only the page, without the missing values. Each has
    to be in `columns`, since a total tells people about its column.

    A request it can't answer raises `TableError`. A mistake in the call,
    such as a column that isn't in the data, raises `ValueError` or
    `TypeError`."""
    if params.get("format"):
        raise TableError("There is no download here." if params["format"] == "csv" else "There are only pages here.")
    return _Table(data() if callable(data) else data, columns, totals).page(params, size, max_size)


def table_csv(data: Any, params: Mapping[str, str], *, columns: Union[Sequence[str], str], max_rows: int = 100_000) -> bytes:
    """Every row of `data` that matches the search and filters in `params`,
    in the order asked, as a CSV file: `table_page` without the pages. At
    most the first `max_rows`. The columns in `params["hide"]` aren't in it.
    Answer with it as `text/csv; charset=utf-8`.

    It opens in Excel with every letter right. A text cell that a spreadsheet
    would run as a formula, such as `=HYPERLINK(...)`, gets a `'` in front,
    since anyone may have typed it."""
    return _Table(data() if callable(data) else data, columns).csv(params, max_rows)


def table_keys(data: Any, params: Mapping[str, str], *, columns: Union[Sequence[str], str], max_rows: int = 10_000) -> list:
    """What tells apart every row of `data` that matches the search and
    filters in `params`, in the order asked: the values of the column that
    `params["pick"]` names. It is what a `DataTable` picks for "Pick all 312".
    At most the first `max_rows`."""
    return _Table(data() if callable(data) else data, columns).keys(params, max_rows)


def table_chart(data: Any, params: Mapping[str, str], *, columns: Union[Sequence[str], str], max_size: int = 500) -> dict:
    """The bars of a chart: the rows of `data` put together by one column,
    with another added up. `params` is what the address asks:

    - `x`, the column whose values are the bars, such as `status`;
    - `y`, the column of numbers to add up for each. Without it, the rows are
      counted;
    - `by`, for an `x` of dates: `day`, `week` (from Monday), `month` or
      `year`. It is `month` if not said;
    - `size`, how many bars: 50 if not said, and never more than `max_size`;
    - `search`, `filters` and `hide`, as `table_page` takes them, for the rows
      that match only. Or `view`: what a table's link says, such as
      `search=kite&status=Open,Late&total=500..`, with its words for `x`
      itself left out, so that picking one bar leaves the others in sight.

    The answer has the `rows`, one for each bar, such as
    `{"x": "Open", "y": 1200.5}`, or `{"x": "2026-05-01", "to": "2026-05-31",
    "y": 1200.5}` for dates. `x` is `null` for the rows without a value, but
    those without a date are in no bar. `total` is how many bars there are in
    all.

    The bars keep their places, whatever is searched or filtered: the largest
    first, or in order for dates, numbers and ordered categories. One with no
    rows left is zero, and so is a month without any. When there are more than
    `size`, they are the latest ones of dates, and else the largest of what
    matches."""
    return _Table(data() if callable(data) else data, columns).chart(params, max_size)


def table_route(
    app: Any,
    path: str,
    data: Any,
    *,
    columns: Union[Sequence[str], str],
    size: int = 50,
    max_size: int = 500,
    totals: Sequence[str] = (),
    download: int = 100_000,
    pick_all: int = 10_000,
    **options: Any,
) -> None:
    """Adds a GET route to `app`, a FastAPI app or an `APIRouter`, that
    answers pages of `data`: `table_page` says how, and what `columns`,
    `size`, `max_size` and `totals` do. A request it can't answer gets a 422
    that says why.

    `?format=csv` downloads every matching row instead of a page, as
    `table_csv` does: the first `download` of them at most, and no totals.
    `download=0` has no download.

    `?format=keys&pick=order` answers with the `order` of every matching row,
    as `table_keys` does, for a `DataTable` where people pick rows: the first
    `pick_all` at most, or `pick_all=0` for picking by hand only.

    `?format=chart&x=status&y=total` adds up the `total` of each `status`, as
    `table_chart` does, for a `DataChart`: up to `max_size` bars.

    **Anyone who can open the address gets the data.** `options` go to
    `app.get`, so a login check goes there:

        table_route(app, "/api/sales", df, columns=["order", "total"], dependencies=[Depends(signed_in)])

    A DataFrame or a list is read once, now, and a column that isn't in it
    stops the app as it starts. Its last few orders are remembered, so the
    next page of a sorted or searched table isn't sorted or searched again.
    For data that changes, pass a function: it is called for each request,
    and nothing is remembered. FastAPI fills in what it asks for, as for any
    dependency, so it can take the `Request`, or the user who is signed in:

        def my_sales(user: User = Depends(signed_in)):
            return pd.read_sql("SELECT * FROM sales WHERE seller = %s ORDER BY id", database, params=[user.id])

        table_route(app, "/api/my-sales", my_sales, columns=["order", "total"])
    """
    from fastapi import Depends, HTTPException, Request, Response

    # `/api/sales` downloads as sales.csv.
    named = [part for part in path.split("/") if part and "{" not in part]
    file = re.sub("[^A-Za-z0-9_-]+", "-", named[-1] if named else "table") + ".csv"

    def answer(request: Request, table: _Table) -> Any:
        params = request.query_params
        wanted = params.get("format") or "json"
        try:
            if wanted == "csv" and download > 0:
                return Response(
                    table.csv(params, download),
                    media_type="text/csv; charset=utf-8",
                    headers={"Content-Disposition": f'attachment; filename="{file}"'},
                )
            if wanted == "keys" and pick_all > 0:
                return {"keys": table.keys(params, pick_all)}
            if wanted == "chart":
                return table.chart(params, max_size)
            if wanted != "json":
                raise TableError(
                    "There is no download here."
                    if wanted == "csv"
                    else "Rows are picked by hand here."
                    if wanted == "keys"
                    else f'`format` is "csv", "keys" or "chart", not {_quoted(wanted)}.'
                )
            page = table.page(params, size, max_size)
        except TableError as error:
            raise HTTPException(422, str(error)) from None
        # The table offers a download, and to pick every row, and says so if
        # some rows are left out.
        if download > 0:
            page["download"] = download
        if pick_all > 0 and params.get("pick"):
            page["pick_all"] = pick_all
        return page

    # Plain `def` routes: FastAPI runs them in a worker thread, so nobody
    # else waits while pandas sorts.
    if callable(data):
        if columns != "all":
            _added(totals, _listed(columns, []))

        def rows(request: Request, found: Any = Depends(data)) -> Any:
            return answer(request, _Table(found, columns, totals))
    else:
        table = _Table(data, columns, totals)

        def rows(request: Request) -> Any:
            return answer(request, table)

    options.setdefault("name", path.strip("/").replace("/", "-") or "table")
    app.get(path, **options)(rows)


# ---- What the address asks ----


def _listing(values: Any) -> Any:
    """An array as a list: Python goes through that much quicker."""
    return values.tolist() if hasattr(values, "tolist") else values


def _whole(params: Mapping[str, str], name: str, otherwise: int) -> int:
    text = params.get(name)
    if text is None or text == "":
        return otherwise
    if not re.fullmatch("[0-9]{1,9}", str(text)) or int(text) < 1:
        raise TableError(f"`{name}` is a whole number from 1, not {_quoted(text)}.")
    return int(text)


def _quoted(value: Any) -> str:
    text = value if isinstance(value, str) else json.dumps(value)
    return json.dumps(text if len(text) <= 60 else text[:60] + "…", ensure_ascii=False)


def _no_constant(name: str) -> None:
    raise ValueError(name)


def _filters(text: str) -> dict:
    if len(text) > _LONGEST_FILTERS:
        raise TableError(f"The filters are too long: {_LONGEST_FILTERS:,} characters at most.")
    try:
        found = json.loads(text, parse_constant=_no_constant)
        # Half of a surrogate pair is no text: pandas can't compare it, and an
        # answer that quotes it can't be sent.
        json.dumps(found, ensure_ascii=False).encode()
    except (ValueError, RecursionError):
        found = None
    if not isinstance(found, dict):
        raise TableError('`filters` is JSON by column, such as {"status": ["Open"]}.')
    return found


def _from_link(text: str, kind: str) -> Any:
    """A column's filter as a table's link has it, `Open,Late` or `500..`, as
    `filters` has it: `["Open", "Late"]` or `{"min": 500}`. What makes no
    sense for the column is left out, since anyone can change a link."""

    def read(word: str) -> Any:
        if kind == "bool":
            return {"yes": True, "no": False}.get(word)
        if kind == "number":
            try:
                value = float(word)
            except ValueError:
                return None
            return value if abs(value) < 1e300 else None
        if kind == "text":
            return word.replace("%2C", ",")
        try:
            datetime.fromisoformat(word[:-1] if word.endswith("Z") else word)
        except ValueError:
            return None
        return word

    if ".." in text and kind in ("number", "date", "datetime"):
        ends = zip(("min", "max"), map(read, text.split("..")))
        return {name: value for name, value in ends if value is not None}
    words = [(word, read(word)) for word in text.split(",")] if text else []
    return [None if word == "none" else value for word, value in words if word == "none" or value is not None]


# ---- The values ----


def _missing(value: Any) -> bool:
    if value is None:
        return True
    if isinstance(value, float):
        return not math.isfinite(value)
    if isinstance(value, Decimal):
        return not value.is_finite()
    # pandas' NaT and NA, without importing pandas.
    return type(value).__name__ in ("NaTType", "NAType")


def _plain(value: Any) -> Any:
    """A numpy number as Python's own, and a numpy array as a list: a Parquet
    file's lists are arrays."""
    return value.tolist() if type(value).__module__ == "numpy" and hasattr(value, "tolist") else value


def _day(value: Any) -> bool:
    return isinstance(value, date) and not isinstance(value, datetime)


def _countable(value: Any) -> bool:
    """Whether `value` is a list of numbers, or of missing ones, that
    JavaScript reads back as they are."""
    for item in value:
        kind = type(item)
        # Most are one of these two, and a million rows of twelve are many.
        if kind is float or (kind is int and -_EXACT <= item <= _EXACT):
            continue
        item = _plain(item)
        if not _missing(item) and (not _number(item) or (isinstance(item, int) and abs(item) > _EXACT)):
            return False
    return True


def _type_of(values: Iterable[Any]) -> str:
    """The type every value has, or `text`. `whole` is a column of numbers
    with one too large for JavaScript."""
    found = set()
    large = False
    midnight = True
    for value in values:
        if isinstance(value, bool):
            found.add("bool")
        elif isinstance(value, (int, float, Decimal)):
            found.add("number")
            large = large or (isinstance(value, int) and abs(value) > _EXACT)
        elif isinstance(value, datetime):
            found.add("zoned" if value.tzinfo else "datetime")
            midnight = midnight and value.time() == time.min and value.tzinfo is None
        elif isinstance(value, date):
            found.add("date")
        elif isinstance(value, (list, tuple)) and _countable(value):
            found.add("numbers")
        else:
            return "text"
    if len(found) != 1:
        return "text"
    kind = found.pop()
    if kind == "number":
        return "whole" if large else "number"
    if kind == "datetime" and midnight:
        return "date"
    return "datetime" if kind == "zoned" else kind


def _sent(value: Any, kind: str) -> Any:
    """`value` as JSON can carry it and JavaScript reads it back."""
    value = _plain(value)
    if _missing(value):
        return None
    if kind == "bool":
        return bool(value)
    if kind == "number":
        return float(value) if isinstance(value, Decimal) else value
    if kind == "date":
        return value.isoformat()[:10]
    if kind == "datetime":
        return value.isoformat()
    if kind == "numbers":
        return [_sent(item, "number") for item in value]
    return str(value)


def _number(value: Any) -> bool:
    return isinstance(value, (int, float, Decimal)) and not isinstance(value, bool)


def _sum(values: Iterable[Any], kind: str) -> Any:
    """The sum of `values`, none of them missing, as JSON can carry it. It
    adds them as they are written: 20.15 is stored as a little less, so adding
    what is stored, as pandas does, can show 2033.1499999999999. pandas also
    goes round to a negative number past 2**63."""
    total = sum(Decimal(repr(value)) if isinstance(value, float) else value for value in values)
    if kind == "whole":
        # The column is sent as text, with every digit.
        return str(total)
    if isinstance(total, Decimal) or abs(total) > _EXACT:
        total = float(total)
    return total if math.isfinite(total) else None


# What makes a spreadsheet read a cell as a formula, in any width.
_FORMULA = ("=", "+", "-", "@", "\t", "\r", "\n", "\uff1d", "\uff0b", "\uff0d", "\uff20")


def _cell(value: Any, kind: str) -> Any:
    """`value` in a CSV file: a number whole, and a missing one empty."""
    value = _plain(value)
    if _missing(value):
        return ""
    if kind == "text":
        text = str(value)
        return "'" + text if text.startswith(_FORMULA) else text
    if kind == "date":
        return value.isoformat()[:10]
    if kind == "datetime":
        # Excel doesn't read the T.
        return value.isoformat(sep=" ")
    if kind == "numbers":
        return json.dumps(_sent(value, kind))
    return value


def _added_up(values: Iterable[Any], at: Iterable[int], count: int) -> list:
    """The sum of each of `count` groups, where `at` has each value's own."""
    groups: dict = {}
    for value, group in zip(values, at):
        if not _missing(value):
            groups.setdefault(group, []).append(value)
    return [(_sum(groups[group], "number") or 0) if group in groups else 0 for group in range(count)]


# ---- A chart's dates ----

# Days, weeks, months and years are counted from the year 1, whose first day
# was a Monday.


def _step(day: date, by: str) -> int:
    """Which one `day` is in."""
    if by == "year":
        return day.year
    if by == "month":
        return day.year * 12 + day.month - 1
    return day.toordinal() if by == "day" else (day.toordinal() - 1) // 7


def _step_ends(step: int, by: str) -> tuple:
    """Its first day and its last."""
    if by == "year":
        return date(step, 1, 1), date(step, 12, 31)
    if by == "month":
        year, month = step // 12, step % 12 + 1
        return date(year, month, 1), date(year, month, calendar.monthrange(year, month)[1])
    if by == "day":
        return date.fromordinal(step), date.fromordinal(step)
    return date.fromordinal(step * 7 + 1), date.fromordinal(min(step * 7 + 7, date.max.toordinal()))


# ---- What a filter asks of one column ----


class _Condition:
    """A column's filter, read: any of `values` (and missing ones, if
    `missing`), or from `low` to `high`. A pair in `values`, and `high` when
    `open` is set, stop just before their end, as a whole day does."""

    def __init__(self) -> None:
        self.missing = False
        self.values: list = []
        self.spans: list = []
        self.low: Any = None
        self.high: Any = None
        self.open = False
        self.ranged = False

    def takes(self, value: Any) -> bool:
        """Whether a value that isn't missing passes."""
        if self.ranged:
            if self.low is not None and value < self.low:
                return False
            if self.high is None:
                return True
            return value < self.high if self.open else value <= self.high
        return value in self.values or any(start <= value and (end is None or value < end) for start, end in self.spans)


def _moment(text: Any, name: str, zone: Any) -> tuple:
    """`text` as a datetime in the column's zone, and, for a date with no
    time, the start of the next day (or `None`)."""
    wrong = TableError(f"The filter on {_quoted(name)} takes dates such as \"2026-12-24\", not {_quoted(text)}.")
    if not isinstance(text, str):
        raise wrong
    whole = re.fullmatch(r"\d{4}-\d\d-\d\d", text, re.ASCII) is not None
    try:
        # Python 3.10 doesn't read the Z.
        value = datetime.fromisoformat(text[:-1] + "+00:00" if text.endswith("Z") else text)
    except ValueError:
        raise wrong from None
    if zone is None and value.tzinfo is not None:
        raise TableError(f"{_quoted(name)} has no time zone, so its filter takes a time without one, not {_quoted(text)}.")
    after = None
    if whole:
        try:
            # From the date, not by adding 24 hours: a day the clocks change
            # has 23 or 25.
            after = _in_zone(value + timedelta(days=1), zone)
        except OverflowError:
            after = None  # The last day there is: nothing comes after it.
    return _in_zone(value, zone), whole, after


def _in_zone(value: datetime, zone: Any) -> datetime:
    if zone is None or value.tzinfo is not None:
        return value
    # A pytz zone, which older pandas uses, has a method of its own for this.
    return zone.localize(value) if hasattr(zone, "localize") else value.replace(tzinfo=zone)


def _condition(asked: Any, name: str, kind: str, zone: Any) -> _Condition:
    condition = _Condition()
    dated = kind in ("date", "datetime")

    def number(value: Any) -> Any:
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            raise TableError(f"The filter on {_quoted(name)} takes numbers, not {_quoted(value)}.")
        if isinstance(value, int) and abs(value) > _EXACT:
            # pandas can't compare a whole number of any length. No number in
            # the column is as large as one that isn't a float either.
            try:
                return float(value)
            except OverflowError:
                return math.inf if value > 0 else -math.inf
        return value

    if isinstance(asked, list):
        for value in asked:
            if value is None:
                condition.missing = True
            elif dated:
                start, whole, after = _moment(value, name, zone)
                if whole:
                    condition.spans.append((start, after))
                else:
                    condition.values.append(start)
            elif kind == "number":
                condition.values.append(number(value))
            elif kind == "bool":
                if not isinstance(value, bool):
                    raise TableError(f"The filter on {_quoted(name)} takes true or false, not {_quoted(value)}.")
                condition.values.append(value)
            elif isinstance(value, str):
                condition.values.append(value)
            else:
                raise TableError(f"The filter on {_quoted(name)} takes text, not {_quoted(value)}.")
        return condition

    if not isinstance(asked, dict) or not asked or not set(asked) <= {"min", "max"}:
        raise TableError(f'The filter on {_quoted(name)} is a list of values, or "min" and "max".')
    if not dated and kind != "number":
        raise TableError(f'The filter on {_quoted(name)} is a list of values: "min" and "max" are for numbers and dates.')
    condition.ranged = True
    low, high = asked.get("min"), asked.get("max")
    if dated:
        if low is not None:
            condition.low = _moment(low, name, zone)[0]
        if high is not None:
            condition.high, whole, after = _moment(high, name, zone)
            if whole:
                # Through the end of that day.
                condition.high, condition.open = after, True
    else:
        condition.low = None if low is None else number(low)
        condition.high = None if high is None else number(high)
    return condition


# ---- A column ----


class _Values:
    """A column as a list of Python values: of a list of dicts, or of a
    DataFrame's column that holds Python objects."""

    def __init__(self, name: str, values: list) -> None:
        self.name = name
        self.values = [_plain(value) for value in values]
        self.kind = _type_of(value for value in self.values if not _missing(value))
        self.zone = next((v.tzinfo for v in self.values if isinstance(v, datetime) and v.tzinfo), None) if self.kind == "datetime" else None
        if self.kind == "datetime" and self.zone is not None and any(isinstance(v, datetime) and not v.tzinfo for v in self.values if not _missing(v)):
            self.kind, self.zone = "text", None

    def _comparable(self) -> list:
        """The values as sorting and filters compare them; None if missing."""
        if self.kind == "text":
            return [None if _missing(value) else str(value) for value in self.values]
        if self.kind == "date":
            return [
                None if _missing(value) else datetime(value.year, value.month, value.day) if _day(value) else value
                for value in self.values
            ]
        return [None if _missing(value) else value for value in self.values]

    def order(self, rows: Any, ascending: bool) -> list:
        keys = self._comparable()
        rows = [int(row) for row in rows]
        there = [row for row in rows if keys[row] is not None]
        # sorted() keeps equal values in the rows' order, reversed or not.
        return sorted(there, key=keys.__getitem__, reverse=not ascending) + [row for row in rows if keys[row] is None]

    def matches(self, condition: _Condition) -> list:
        if self.kind == "whole":
            keys = [None if _missing(value) else str(value) for value in self.values]
        elif self.kind == "number":
            # As they were sent: a Decimal's 1.10 is JavaScript's 1.1.
            keys = [None if _missing(value) else float(value) if isinstance(value, Decimal) else value for value in self.values]
        else:
            keys = self._comparable()
        return [condition.missing if key is None else condition.takes(key) for key in keys]

    def contains(self, text: str) -> list:
        return [not _missing(value) and text in str(value).casefold() for value in self.values]

    def send(self, rows: Any) -> list:
        return [_sent(self.values[row], self.kind) for row in rows]

    def cells(self, rows: Any) -> list:
        return [_cell(self.values[row], self.kind) for row in rows]

    def odd(self) -> list:
        """The first value that can't be added up, if there is one."""
        return [value for value in self.values if not _missing(value) and not _number(value)][:1]

    def twin(self) -> list:
        """The first value that a row before it has too, or None for a row
        without one: [] if the column tells every row apart."""
        seen = set()
        for value in self.send(range(len(self.values))):
            if value is None or value in seen:
                return [value]
            seen.add(value)
        return []

    def sum(self, rows: Any) -> Any:
        values = (self.values[row] for row in rows)
        return _sum((value for value in values if not _missing(value)), self.kind)

    def sums(self, rows: Any, at: Any, count: int) -> list:
        """The sum of each of `count` groups, where `at` has each row's own."""
        return _added_up((self.values[row] for row in rows), _listing(at), count)

    def groups(self) -> tuple:
        """Each row's group, and each group's value as it is sent."""
        found: dict = {}
        return [found.setdefault(value, len(found)) for value in self.send(range(len(self.values)))], list(found)

    def steps(self, by: str) -> list:
        """Each row's day, week, month or year; None without a date."""
        # In the column's one zone, as its filter has it.
        return [
            None if _missing(value) else _step(value if self.zone is None else value.astimezone(self.zone), by)
            for value in self.values
        ]

    def place(self, value: Any) -> Any:
        """What puts a group's `value` in order; None if its size does."""
        return value if self.kind == "number" else not value if self.kind == "bool" else None


class _Series:
    """A DataFrame's column of numbers, dates, bools or pandas' own strings,
    kept as pandas keeps it."""

    def __init__(self, name: str, series: Any, kind: str) -> None:
        self.name = name
        # By position: an index can repeat, and lining up by it goes wrong.
        self.series = series.reset_index(drop=True)
        self.kind = kind
        self.zone = getattr(series.dt, "tz", None) if kind == "datetime" else None
        self.scaled: Any = None

    def order(self, rows: Any, ascending: bool) -> Any:
        keys = self.series.iloc[rows]
        if self.kind == "number":
            keys = keys.where(~self._endless().iloc[rows])
        keys = keys.reset_index(drop=True)
        # Without kind="stable", equal values change places between pages.
        return rows[keys.sort_values(ascending=ascending, kind="stable", na_position="last").index.to_numpy()]

    def _endless(self) -> Any:
        """Infinity, and the NaN that `Float64` before pandas 3 doesn't count
        as missing."""
        return self.series.isin([math.inf, -math.inf]) | (self.series != self.series).fillna(False).astype(bool)

    def _there(self) -> Any:
        there = self.series.notna()
        return there & ~self._endless() if self.kind == "number" else there

    def matches(self, condition: _Condition) -> Any:
        import pandas

        there = self._there()
        series = self.series.astype("string") if self.kind == "whole" else self.series
        if condition.ranged:
            passes = there.copy()
            if condition.low is not None:
                passes &= (series >= condition.low).fillna(False).astype(bool)
            if condition.high is not None:
                high = series < condition.high if condition.open else series <= condition.high
                passes &= high.fillna(False).astype(bool)
            return passes.to_numpy(dtype=bool)
        passes = pandas.Series(False, index=series.index)
        for value in condition.values:
            passes |= (series == value).fillna(False).astype(bool)
        for start, end in condition.spans:
            span = series >= start
            if end is not None:
                span &= series < end
            passes |= span.fillna(False).astype(bool)
        passes &= there
        if condition.missing:
            passes |= ~there
        return passes.to_numpy(dtype=bool)

    def contains(self, text: str) -> Any:
        words = self.series if self.kind == "text" else self.series.astype("string")
        return words.str.casefold().str.contains(text, regex=False).fillna(False).to_numpy(dtype=bool)

    def send(self, rows: Any) -> list:
        return [_sent(value, self.kind) for value in self.series.iloc[rows].tolist()]

    def cells(self, rows: Any) -> list:
        return [_cell(value, self.kind) for value in self.series.iloc[rows].tolist()]

    def odd(self) -> list:
        return [] if self.kind in ("number", "whole") else self.series[self._there()].head(1).tolist()

    def twin(self) -> list:
        if not self._there().all():
            return [None]
        # Much quicker than `duplicated`, for the usual answer.
        return [] if self.series.is_unique else self.send(self.series.duplicated().to_numpy().nonzero()[0][:1])

    def sum(self, rows: Any) -> Any:
        there = self._there().to_numpy(dtype=bool)[rows]
        return _sum(self.series.iloc[rows[there]].tolist(), self.kind)

    def _whole(self) -> tuple:
        """The numbers as whole ones, and what they were multiplied by: 20.15
        is 2015, and 100. Whole ones add up exactly, and quickly. Or () for
        numbers of more than six decimals, or too large for that."""
        import numpy

        if self.kind == "number":
            numbers = numpy.where(self._there().to_numpy(dtype=bool), self.series.to_numpy(dtype="float64", na_value=math.nan), 0)
            for scale in (1, 100, 10_000, 1_000_000):
                whole = numpy.rint(numbers * scale)
                if numpy.abs(whole).sum() < _EXACT // 2 and (whole / scale == numbers).all():
                    return whole, scale
        return ()

    def sums(self, rows: Any, at: Any, count: int) -> list:
        import numpy

        if self.scaled is None:
            self.scaled = self._whole()
        if not self.scaled:
            return _added_up(self.series.iloc[rows].tolist(), at.tolist(), count)
        whole, scale = self.scaled
        found = numpy.bincount(at, weights=whole[rows], minlength=count)
        return (found.astype("int64") if scale == 1 else found / scale).tolist()

    def groups(self) -> tuple:
        import numpy
        import pandas

        at, values = pandas.factorize(self.series.where(self._there()))
        names = [_sent(value, self.kind) for value in values.tolist()]
        # The rows without a value are a group too, the last.
        return (numpy.where(at < 0, len(names), at), [*names, None]) if (at < 0).any() else (at, names)

    def steps(self, by: str) -> Any:
        """Each row's day, week, month or year, and -1 without a date."""
        import numpy

        days = (self.series if self.zone is None else self.series.dt.tz_localize(None)).to_numpy()
        # Counted from 1970, whose first day is the 719,163rd.
        unit, before = {"year": ("Y", 1970), "month": ("M", 1970 * 12)}.get(by, ("D", 719_163))
        steps = days.astype(f"datetime64[{unit}]").astype("int64") + before
        return numpy.where(numpy.isnat(days), -1, (steps - 1) // 7 if by == "week" else steps)

    place = _Values.place


def _column(name: str, series: Any) -> Any:
    """A DataFrame's column, as pandas keeps it where that is one type."""
    from pandas.api import types

    dtype = series.dtype
    if hasattr(dtype, "pyarrow_dtype"):
        # Arrow's own kinds of column can't do all that pandas' can.
        usual = {"i": "Int64", "u": "UInt64", "f": "float64", "b": "boolean"}.get(dtype.kind)
        if dtype.kind == "M":
            zone = getattr(dtype.pyarrow_dtype, "tz", None)
            usual = f"datetime64[ns, {zone}]" if zone else "datetime64[ns]"
        if usual is None:
            return _Values(name, series.tolist())
        series = series.astype(usual)
        dtype = series.dtype
    if hasattr(dtype, "categories"):
        # An ordered one sorts in its own order, Low, Medium, High.
        if dtype.ordered:
            return _Ranked(name, series)
        series = series.astype(dtype.categories.dtype)
        dtype = series.dtype
    if types.is_bool_dtype(dtype) and dtype != object:
        return _Series(name, series, "bool")
    if types.is_integer_dtype(dtype):
        there = series.dropna()
        large = len(there) > 0 and (int(there.max()) > _EXACT or int(there.min()) < -_EXACT)
        return _Series(name, series, "whole" if large else "number")
    if types.is_float_dtype(dtype):
        return _Series(name, series, "number")
    if types.is_datetime64_any_dtype(dtype):
        there = series.dropna()
        midnight = getattr(series.dt, "tz", None) is None and bool((there == there.dt.normalize()).all())
        return _Series(name, series, "date" if midnight else "datetime")
    if types.is_string_dtype(dtype) and dtype != object:
        return _Series(name, series, "text")
    return _Values(name, series.tolist())


class _Ranked(_Values):
    """An ordered category: text, sorted in the order of its categories."""

    def __init__(self, name: str, series: Any) -> None:
        super().__init__(name, series.tolist())
        self.codes = series.cat.codes.tolist()
        self.ranks = {str(value): i for i, value in enumerate(series.cat.categories)}

    def order(self, rows: Any, ascending: bool) -> list:
        rows = [int(row) for row in rows]
        there = [row for row in rows if self.codes[row] >= 0]
        return sorted(there, key=self.codes.__getitem__, reverse=not ascending) + [row for row in rows if self.codes[row] < 0]

    def place(self, value: Any) -> Any:
        return self.ranks.get(str(value))


# ---- The table ----


def _label(name: str) -> str:
    words = name.replace("_", " ").strip()
    return words[:1].upper() + words[1:] or name


def _listed(columns: Any, names: list) -> list:
    """The columns to send, checked."""
    if isinstance(columns, str):
        if columns != "all":
            raise TypeError(f'`columns` is a list of names, such as columns=[{columns!r}], or "all" for a prototype.')
        columns = names
    columns = list(columns)
    if not columns:
        raise ValueError("`columns` is empty: list the columns to send.")
    for name in columns:
        if not isinstance(name, str):
            raise ValueError(f"The column {name!r} has a name that isn't text. Rename it first: `df.columns = df.columns.map(str)`.")
        if columns.count(name) > 1:
            raise ValueError(f"The column {name!r} is listed twice.")
    return columns


def _near(name: Any, names: list) -> str:
    near = difflib.get_close_matches(str(name), [other for other in names if isinstance(other, str)], n=1)
    return f" Did you mean {near[0]!r}?" if near else ""


def _absent(name: str, names: list) -> ValueError:
    return ValueError(f"There is no column {name!r} in the data." + _near(name, names))


def _added(totals: Any, listed: Iterable[str]) -> list:
    """The columns to add up, checked."""
    listed = list(listed)
    if isinstance(totals, str):
        raise TypeError(f"`totals` is a list of names, such as totals=[{totals!r}].")
    for name in totals:
        if name not in listed:
            raise ValueError(f"`totals` has {name!r}, which isn't in `columns`." + (_near(name, listed) or " Add it there too."))
    return list(totals)


class _Table:
    """The data, checked, with the type of each listed column."""

    def __init__(self, data: Any, columns: Any, totals: Sequence[str] = ()) -> None:
        self.kept: dict = {}
        self.sums: dict = {}
        self.grouped: dict = {}
        self.charts: dict = {}
        self.apart: set = set()
        self.lock = threading.Lock()
        self.framed = type(data).__module__.partition(".")[0] == "pandas" and hasattr(data, "columns")
        if self.framed:
            self._read_frame(data, columns)
        elif isinstance(data, (list, tuple)) and all(isinstance(row, Mapping) for row in data):
            self._read_rows(data, columns)
        else:
            raise TypeError(f"`data` is a pandas DataFrame, a list of dicts, or a function that returns one, not {type(data).__name__}.")
        # "all" the columns of a list with no rows is none, so nothing to add up.
        self.added = _added(totals, self.columns) if self.columns else []
        for name in self.added:
            for odd in self.columns[name].odd():
                raise ValueError(f"`totals` can't add up the column {name!r}: {odd!r} isn't a number.")

    def _read_frame(self, frame: Any, columns: Any) -> None:
        if frame.columns.nlevels > 1:
            raise ValueError("The DataFrame's columns have several header levels. Give each column one name first.")
        names = frame.columns.tolist()
        listed = _listed(columns, names)
        for name in listed:
            if name not in names:
                if name in frame.index.names:
                    raise ValueError(f"The column {name!r} is the DataFrame's index: call `df.reset_index()` first, so it's a column.")
                raise _absent(name, names)
            if names.count(name) > 1:
                raise ValueError(f"The data has two columns called {name!r}. Rename one.")
        self.count = len(frame)
        self.columns = {name: _column(name, frame[name]) for name in listed}

    def _read_rows(self, rows: Sequence[Mapping], columns: Any) -> None:
        names = list(dict.fromkeys(name for row in rows for name in row))
        # No rows say nothing about the columns, so the list stands.
        listed = _listed(columns, names) if rows or columns != "all" else []
        for name in listed:
            if rows and name not in names:
                raise _absent(name, names)
        self.count = len(rows)
        self.columns = {name: _Values(name, [row.get(name) for row in rows]) for name in listed}

    def _asked(self, name: Any) -> Any:
        """The listed column of that name. One that is in the data but isn't
        listed gets the same answer as one that isn't there at all."""
        if name not in self.columns:
            raise TableError(f"There is no column called {_quoted(name)}.")
        return self.columns[name]

    def _picked(self, params: Mapping[str, str]) -> Any:
        """The column that `pick` names, which has to tell every row apart."""
        name = params.get("pick") or ""
        if not name:
            raise TableError("`pick` is missing: it names the column that tells the rows apart.")
        column = self._asked(name)
        # Checked once: the data stays as it is.
        if name not in self.apart:
            if column.kind == "numbers":
                raise TableError(f"{_quoted(name)} holds lists of numbers, so it can't tell the rows apart.")
            for value in column.twin():
                raise TableError(
                    f"{_quoted(name)} can't tell the rows apart: "
                    + ("a row has no value in it." if value is None else f"more than one row has {_quoted(value)}.")
                )
            self.apart.add(name)
        return column

    def _hidden(self, params: Mapping[str, str]) -> tuple:
        """The listed columns that people have hidden. Any other name is
        skipped: a table can have columns of its own, which only it knows."""
        text = params.get("hide")
        asked = set(text.split(",")) if text else ()
        return tuple(name for name in self.columns if name.replace(",", "%2C") in asked)

    def _asks(self, params: Mapping[str, str], *names: str) -> tuple:
        """What decides the rows. Hidden columns do only in a search, so
        hiding one doesn't sort a table again."""
        asked = tuple(params.get(name) or "" for name in ("search", *names))
        return (*asked, self._hidden(params)) if asked[0] else asked

    def rows(self, params: Mapping[str, str]) -> Any:
        """Every row that matches, in the order asked, by its position."""
        asked = self._asks(params, "sort", "dir", "filters")
        return self._remember(self.kept, asked, lambda: self._find(params)) if any(asked) else self._all([])

    def _totals(self, params: Mapping[str, str], rows: Any) -> dict:
        """The sums over `rows`, which are the same in any order."""
        asked = self._asks(params, "filters")
        return self._remember(self.sums, asked, lambda: {name: self.columns[name].sum(rows) for name in self.added})

    def _remember(self, kept: dict, asked: tuple, find: Callable[[], Any], most: int = _KEPT) -> Any:
        """What `find` gives, from the last few times if it was asked then."""
        # A table that is read once answers many requests, in many threads,
        # and page 2 needs the order that page 1 did.
        with self.lock:
            found = kept.pop(asked, None)
            if found is not None:
                kept[asked] = found
                return found
        found = find()
        with self.lock:
            kept[asked] = found
            while len(kept) > most:
                # The one asked for longest ago.
                del kept[next(iter(kept))]
        return found

    def _find(self, params: Mapping[str, str]) -> Any:
        masks = []
        search = (params.get("search") or "").strip()
        if len(search) > _LONGEST_SEARCH:
            raise TableError(f"The search is too long: {_LONGEST_SEARCH} characters at most.")
        sort = params.get("sort") or None
        by = self._asked(sort) if sort is not None else None
        if by is not None and by.kind == "numbers":
            raise TableError(f"{_quoted(sort)} holds lists of numbers, so it can't be sorted.")
        direction = params.get("dir") or "asc"
        if direction not in ("asc", "desc"):
            raise TableError(f'`dir` is "asc" or "desc", not {_quoted(direction)}.')
        for name, asked in _filters(params.get("filters") or "{}").items():
            column = self._asked(name)
            if column.kind == "numbers":
                raise TableError(f"{_quoted(name)} holds lists of numbers, so it can't be filtered.")
            kind = "text" if column.kind == "whole" else column.kind
            masks.append(column.matches(_condition(asked, name, kind, column.zone)))
        if search:
            text, hidden = search.casefold(), self._hidden(params)
            found = [column.contains(text) for name, column in self.columns.items() if column.kind in ("text", "whole") and name not in hidden]
            masks.append(self._any(found))
        rows = self._all(masks)
        return rows if by is None else self._positions(by.order(rows, direction == "asc"))

    def _positions(self, rows: Any) -> Any:
        if not self.framed:
            # A third of the memory of a list.
            return array("q", rows)
        import numpy

        return numpy.asarray(rows, dtype="int64")

    def _any(self, masks: list) -> Any:
        if self.framed:
            import numpy

            return numpy.logical_or.reduce([numpy.asarray(mask, dtype=bool) for mask in masks]) if masks else numpy.zeros(self.count, dtype=bool)
        return [any(found) for found in zip(*masks)] if masks else [False] * self.count

    def _all(self, masks: list) -> Any:
        if self.framed:
            import numpy

            if not masks:
                return numpy.arange(self.count)
            return numpy.flatnonzero(numpy.logical_and.reduce([numpy.asarray(mask, dtype=bool) for mask in masks]))
        return [row for row in range(self.count) if all(mask[row] for mask in masks)]

    def page(self, params: Mapping[str, str], size: int, max_size: int) -> dict:
        size = min(_whole(params, "size", size), max_size)
        page = _whole(params, "page", 1)
        if params.get("pick"):
            self._picked(params)
        rows = self.rows(params)
        total = len(rows)
        # Past the last page, the last page.
        page = min(page, max(1, -(-total // size)))
        shown = rows[(page - 1) * size : page * size]
        values = {name: column.send(shown) for name, column in self.columns.items()}
        answer = {
            "rows": [{name: values[name][i] for name in values} for i in range(len(shown))],
            "total": total,
            "page": page,
            "size": size,
            "columns": [
                {"key": name, "label": _label(name), "type": "text" if column.kind == "whole" else column.kind}
                for name, column in self.columns.items()
            ],
        }
        return {**answer, "totals": self._totals(params, rows)} if self.added else answer

    def keys(self, params: Mapping[str, str], max_rows: int) -> list:
        return self._picked(params).send(self.rows(params)[:max_rows])

    def csv(self, params: Mapping[str, str], max_rows: int) -> bytes:
        hidden = self._hidden(params)
        columns = {name: column for name, column in self.columns.items() if name not in hidden}
        if hidden and not columns:
            raise TableError("`hide` has every column, so there is nothing to download.")
        rows = self.rows(params)[:max_rows]
        file = io.StringIO(newline="")
        writer = csv.writer(file)
        writer.writerow([_cell(_label(name), "text") for name in columns])
        writer.writerows(zip(*(column.cells(rows) for column in columns.values())))
        # Without the mark at the start, Excel reads "Zoë" as "ZoÃ«".
        return file.getvalue().encode("utf-8-sig", errors="replace")

    def chart(self, params: Mapping[str, str], max_size: int) -> dict:
        x, y, by = params.get("x") or "", params.get("y") or "", params.get("by") or ""
        if not x:
            raise TableError("`x` is missing: it names the column whose values are the bars.")
        column, added = self._asked(x), self._asked(y) if y else None
        if column.kind == "numbers":
            raise TableError(f"{_quoted(x)} holds lists of numbers, so it can't be a chart's bars.")
        if added is not None and added.odd():
            raise TableError(f"{_quoted(y)} isn't a column of numbers, so it can't be added up.")
        if by not in ("", "day", "week", "month", "year"):
            raise TableError(f'`by` is "day", "week", "month" or "year", not {_quoted(by)}.')
        dated = column.kind in ("date", "datetime")
        # A column with no values yet is text, whatever it will hold.
        if by and not dated and (column.kind != "text" or column.odd()):
            raise TableError(f"{_quoted(x)} isn't a column of dates, so `by` doesn't go with it.")
        by = (by or "month") if dated else ""
        size = min(_whole(params, "size", _BARS), max_size)
        if params.get("view"):
            params = {**params, **self._viewed(params["view"], x)}
        asked = (*self._asks(params, "filters"), x, y, by, size)
        rows, total = self._remember(self.charts, asked, lambda: self._bars(params, x, y, by, size), _CHARTS_KEPT)
        types = [(name, self.columns[name].kind) for name in (x, y) if name]
        return {
            "rows": rows,
            "total": total,
            **({"by": by} if by else {}),
            "columns": [{"key": name, "label": _label(name), "type": "text" if kind == "whole" else kind} for name, kind in types],
        }

    def _viewed(self, text: str, x: str) -> dict:
        """What a table's link says, as the address of a page asks it, but for
        the filter on `x`. The link has other words too: a page keeps its own
        there."""
        if len(text) > _LONGEST_FILTERS:
            raise TableError(f"The view is too long: {_LONGEST_FILTERS:,} characters at most.")
        words = dict(parse_qsl(text))
        filters = {}
        for name, column in self.columns.items():
            word = words.get(f"filter.{name}" if name in ("sort", "dir", "search", "page", "hide") else name)
            if word is None or name == x or column.kind == "numbers":
                continue
            asked = _from_link(word, "text" if column.kind == "whole" else column.kind)
            if column.kind == "text" and None in asked:
                # The link has the same word for a missing value and for the text "none".
                asked.append("none")
            if asked:
                filters[name] = asked
        return {
            "search": words.get("search", ""),
            "hide": words.get("hide", ""),
            "filters": json.dumps(filters, ensure_ascii=False) if filters else "",
        }

    def _groups(self, x: str, by: str) -> tuple:
        """Which bar each row is in, or -1, and what each bar is: its value, or
        its place among all days, weeks, months or years."""
        column = self.columns[x]
        if not by:
            at, names = column.groups()
        else:
            steps = column.steps(by)
            there = [step for step in {*_listing(steps)} if step is not None and step >= 0]
            names = range(min(there), max(there) + 1) if there else range(0)
            if self.framed and hasattr(steps, "tolist"):
                return steps - names.start * (steps >= 0), names
            at = [-1 if step is None else step - names.start for step in steps]
        if self.framed:
            import numpy

            at = numpy.asarray(at, dtype="int64")
        return at, names

    def _amounts(self, rows: Any, at: Any, count: int, y: str) -> tuple:
        """How many of `rows` each bar has, and what they add up to."""
        if self.framed:
            import numpy

            here = at[rows]
            rows, here = rows[here >= 0], here[here >= 0]
            many = numpy.bincount(here, minlength=count).tolist()
        else:
            rows = [row for row in rows if at[row] >= 0]
            here, many = [at[row] for row in rows], [0] * count
            for bar in here:
                many[bar] += 1
        return many, self.columns[y].sums(rows, here, count) if y else many

    def _bars(self, params: Mapping[str, str], x: str, y: str, by: str, size: int) -> tuple:
        """A chart's rows, and how many bars there are in all."""
        at, names = self._remember(self.grouped, (x, by), lambda: self._groups(x, by))
        count = len(names)
        # Not kept: what is asked decides the bars, and those are.
        rows = self._find({name: params.get(name) or "" for name in ("search", "filters", "hide")})
        many, amounts = self._amounts(rows, at, count, y)
        if by:
            shown = range(max(0, count - size), count)
            ends = {bar: _step_ends(names[bar], by) for bar in shown}
            return [{"x": ends[bar][0].isoformat(), "to": ends[bar][1].isoformat(), "y": amounts[bar]} for bar in shown], count
        shown = range(count)
        if count > size:
            shown = [bar for bar in shown if many[bar]]
            count = len(shown)
            shown = heapq.nlargest(size, shown, key=amounts.__getitem__)
            sizes = amounts
        else:
            # By their size in the whole table, so that they keep their places.
            all_of_it = len(rows) == self.count
            whole = lambda: amounts if all_of_it else self._amounts(self._all([]), at, count, y)[1]  # noqa: E731
            sizes = self._remember(self.charts, (x, y), whole, _CHARTS_KEPT)
        places = {bar: self.columns[x].place(names[bar]) for bar in shown}
        shown = sorted(shown, key=lambda bar: (names[bar] is None, -sizes[bar] if places[bar] is None else places[bar]))
        return [{"x": names[bar], "y": amounts[bar]} for bar in shown], count
