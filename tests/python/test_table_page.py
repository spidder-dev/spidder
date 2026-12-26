"""spidder.server's table_page, on a DataFrame and on a list of dicts: the
same questions, the same answers. Run in CPython with pytest.

    pip install pandas pytest && python -m pytest tests/python
"""

import copy
import csv
import io
import json
import math
import random
import sys
from datetime import date, datetime, timedelta, timezone
from decimal import Decimal
from pathlib import Path
from zoneinfo import ZoneInfo

import pandas as pd
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))

from spidder.server import TableError, _Table, table_csv, table_keys, table_page  # noqa: E402

ROWS = [
    {"order": 1, "customer": "Zoë", "status": "Open", "total_sales": 20.5, "paid": True, "day": date(2026, 12, 24), "secret": "a"},
    {"order": 2, "customer": "Straße 7", "status": "Paid", "total_sales": 5.0, "paid": False, "day": date(2026, 12, 23), "secret": "b"},
    {"order": 3, "customer": "ada", "status": None, "total_sales": None, "paid": None, "day": None, "secret": "c"},
    {"order": 4, "customer": "Ada (UK)", "status": "Open", "total_sales": 20.5, "paid": True, "day": date(2026, 1, 2), "secret": "d"},
    {"order": 5, "customer": None, "status": "open", "total_sales": -3.0, "paid": False, "day": date(2025, 12, 24), "secret": "e"},
]
LISTED = ["order", "customer", "status", "total_sales", "paid", "day"]


def frame(rows):
    made = pd.DataFrame(rows)
    # Numbers and dates as pandas reads them from a file.
    for name in made.columns:
        kinds = {type(value) for value in made[name] if value is not None and value == value}
        if kinds == {date}:
            made[name] = pd.to_datetime(made[name])
    return made


@pytest.fixture(params=["frame", "dicts"])
def made(request):
    return frame if request.param == "frame" else copy.deepcopy


def orders(answer):
    return [row["order"] for row in answer["rows"]]


def ask(data, columns=LISTED, **params):
    params = {name: json.dumps(value) if name == "filters" else str(value) for name, value in params.items()}
    answer = table_page(data, params, columns=columns)
    # What FastAPI sends: strict JSON, with no NaN.
    return json.loads(json.dumps(answer, allow_nan=False))


def added(data, names, columns=None, **params):
    """The totals of these columns."""
    params = {name: json.dumps(value) if name == "filters" else str(value) for name, value in params.items()}
    answer = table_page(data, params, columns=columns or names, totals=names)
    return json.loads(json.dumps(answer, allow_nan=False))["totals"]


# ---- The answer ----


def test_answers_a_page(made):
    answer = ask(made(ROWS), page=2, size=2)
    assert orders(answer) == [3, 4]
    assert (answer["total"], answer["page"], answer["size"]) == (5, 2, 2)
    assert answer["columns"] == [
        {"key": "order", "label": "Order", "type": "number"},
        {"key": "customer", "label": "Customer", "type": "text"},
        {"key": "status", "label": "Status", "type": "text"},
        {"key": "total_sales", "label": "Total sales", "type": "number"},
        {"key": "paid", "label": "Paid", "type": "bool"},
        {"key": "day", "label": "Day", "type": "date"},
    ]
    assert answer["rows"][0] == {"order": 3, "customer": "ada", "status": None, "total_sales": None, "paid": None, "day": None}
    assert answer["rows"][1]["day"] == "2026-01-02"


def test_past_the_last_page_is_the_last_page(made):
    answer = ask(made(ROWS), page=99, size=2)
    assert (orders(answer), answer["page"]) == ([5], 3)


def test_no_match_is_an_empty_first_page(made):
    answer = ask(made(ROWS), search="nobody", page=4)
    assert (answer["rows"], answer["total"], answer["page"]) == ([], 0, 1)


def test_no_rows(made):
    answer = ask([], columns=["order"])
    assert (answer["rows"], answer["total"], answer["columns"][0]["key"]) == ([], 0, "order")


def test_the_size_has_a_default_and_a_limit():
    rows = [{"order": i} for i in range(900)]
    assert len(ask(rows, ["order"])["rows"]) == 50
    assert ask(rows, ["order"], size=10_000_000)["size"] == 500
    assert table_page(rows, {"size": "80"}, columns=["order"], max_size=60)["size"] == 60
    assert table_page(rows, {}, columns=["order"], size=20)["size"] == 20


def test_a_function_is_called_for_each_request():
    calls = []

    def rows():
        calls.append(1)
        return ROWS

    ask(rows)
    ask(rows)
    assert len(calls) == 2


def test_the_data_is_never_changed(made):
    data = made(ROWS)
    before = copy.deepcopy(data)
    ask(data, sort="total_sales", dir="desc", search="ada", filters={"status": ["Open", None], "day": {"max": "2026-12-24"}})
    assert data.equals(before) if hasattr(data, "equals") else data == before


# ---- Sorting ----


def test_sorts_both_ways_with_missing_values_last(made):
    data = made(ROWS)
    assert orders(ask(data, sort="total_sales")) == [5, 2, 1, 4, 3]
    # 1 and 4 are equal: they keep the data's order this way round too.
    assert orders(ask(data, sort="total_sales", dir="desc")) == [1, 4, 2, 5, 3]
    assert orders(ask(data, sort="day")) == [5, 4, 2, 1, 3]
    assert orders(ask(data, sort="day", dir="desc")) == [1, 2, 4, 5, 3]


def test_every_row_is_on_exactly_one_page(made):
    # Many equal values: an unstable sort repeats some rows and drops others.
    random.seed(4)
    rows = [{"order": i, "group": random.choice(["a", "b", "c"])} for i in range(3000)]
    for direction in ("asc", "desc"):
        data = made(rows)
        seen = [order for page in range(1, 31) for order in orders(ask(data, ["order", "group"], sort="group", dir=direction, page=page, size=100))]
        assert sorted(seen) == list(range(3000))
        groups = [rows[order]["group"] for order in seen]
        assert groups == sorted(groups, reverse=direction == "desc")
        assert all(a < b for a, b, g, h in zip(seen, seen[1:], groups, groups[1:]) if g == h)


def test_a_column_of_lists_of_numbers_is_sent_as_numbers(made):
    rows = [
        {"order": 1, "sales": [10, 27.5, None], "tags": ["a", "b"], "big": [2**53], "flags": [True]},
        {"order": 2, "sales": None, "tags": [], "big": [1], "flags": [False]},
        {"order": 3, "sales": (float("nan"), float("inf"), Decimal("1.10")), "tags": ["c"], "big": [], "flags": []},
        {"order": 4, "sales": [], "tags": None, "big": None, "flags": None},
    ]
    answer = ask(made(rows), ["order", "sales", "tags", "big", "flags"])
    assert [column["type"] for column in answer["columns"]] == ["number", "numbers", "text", "text", "text"]
    assert [row["sales"] for row in answer["rows"]] == [[10, 27.5, None], None, [None, None, 1.1], []]
    # Anything else in a list, and a number JavaScript would change, as before.
    assert answer["rows"][0]["tags"] == "['a', 'b']"
    assert answer["rows"][0]["big"] == f"[{2**53}]"


def test_a_column_of_numpy_arrays_is_sent_as_lists(made):
    # What a Parquet file's lists are, once read.
    numpy = pytest.importorskip("numpy")
    rows = [
        {"order": 1, "sales": numpy.array([1, 2]), "one": numpy.array([5]), "tags": numpy.array(["a", "b"], dtype=object)},
        {"order": 2, "sales": [numpy.int64(3), numpy.float64("nan")], "one": numpy.array([6.5]), "tags": numpy.array([], dtype=object)},
    ]
    answer = ask(pd.DataFrame(rows) if made is frame else rows, ["order", "sales", "one", "tags"])
    assert [column["type"] for column in answer["columns"]] == ["number", "numbers", "numbers", "text"]
    assert [row["sales"] for row in answer["rows"]] == [[1, 2], [3, None]]
    assert [row["one"] for row in answer["rows"]] == [[5], [6.5]]
    assert answer["rows"][0]["tags"] == "['a', 'b']"


def test_a_column_of_lists_of_numbers_cannot_be_sorted_filtered_or_added_up(made):
    data = made([{"order": 1, "sales": [1, 2]}, {"order": 2, "sales": [3]}])
    with pytest.raises(TableError, match='"sales" holds lists of numbers, so it can\'t be sorted.'):
        ask(data, ["order", "sales"], sort="sales")
    with pytest.raises(TableError, match='"sales" holds lists of numbers, so it can\'t be filtered.'):
        ask(data, ["order", "sales"], filters={"sales": [None]})
    with pytest.raises(ValueError, match=r"can't add up the column 'sales': \[1, 2\] isn't a number"):
        table_page(data, {}, columns=["order", "sales"], totals=["sales"])
    # The other columns still sort, and a search passes it by.
    assert orders(ask(data, ["order", "sales"], sort="order", dir="desc")) == [2, 1]
    assert orders(ask(data, ["order", "sales"], search="1")) == []


def test_lists_of_numbers_in_a_csv_file(made):
    data = made([{"order": 1, "sales": [10, 2.5, None]}, {"order": 2, "sales": None}])
    rows = list(csv.reader(io.StringIO(table_csv(data, {}, columns=["order", "sales"]).decode("utf-8-sig"))))
    assert rows == [["Order", "Sales"], ["1", "[10, 2.5, null]"], ["2", ""]]


def test_a_column_of_mixed_kinds_is_text(made):
    data = made([{"order": 1, "x": "b"}, {"order": 2, "x": 10}, {"order": 3, "x": ["l"]}, {"order": 4, "x": None}])
    answer = ask(data, ["order", "x"], sort="x")
    assert orders(answer) == [2, 3, 1, 4]
    assert [row["x"] for row in answer["rows"]] == ["10", "['l']", "b", None]


# ---- Searching ----


def test_search_ignores_case_and_reads_only_text(made):
    data = made(ROWS)
    assert orders(ask(data, search="ADA")) == [3, 4]
    assert orders(ask(data, search="STRASSE")) == [2]
    assert orders(ask(data, search=" zoË ")) == [1]
    # 20.5 is in a number column.
    assert ask(data, search="20.5")["total"] == 0


@pytest.mark.parametrize("text", ["(", "[", "\\", ".*", "$", "a|b", "%"])
def test_search_is_never_a_pattern(made, text):
    data = made([{"order": 1, "customer": "ab"}, {"order": 2, "customer": f"x{text}y"}])
    assert orders(ask(data, ["order", "customer"], search=text)) == [2]


# ---- Filters ----


@pytest.mark.parametrize(
    "filters, found",
    [
        ({"status": ["Open"]}, [1, 4]),
        ({"status": ["Open", "open"]}, [1, 4, 5]),
        ({"status": [None]}, [3]),
        ({"status": [None, "Open"]}, [1, 3, 4]),
        ({"status": []}, []),
        ({"total_sales": [5]}, [2]),
        ({"total_sales": {"min": 5, "max": 20.5}}, [1, 2, 4]),
        ({"total_sales": {"max": 5}}, [2, 5]),
        ({"total_sales": {"min": 10**300}}, []),
        ({"order": {"min": 10**300}}, []),
        ({"order": {"max": 10**30}}, [1, 2, 3, 4, 5]),
        ({"order": [10**30, 2]}, [2]),
        ({"order": {"min": -(10**3900)}}, [1, 2, 3, 4, 5]),
        ({"total_sales": {"max": 10**3900}}, [1, 2, 4, 5]),
        ({"order": [2.5, 10**3900]}, []),
        ({"paid": [True]}, [1, 4]),
        ({"paid": [False, None]}, [2, 3, 5]),
        ({"day": {"min": "2026-01-02", "max": "2026-12-23"}}, [2, 4]),
        ({"day": ["2026-12-24", None]}, [1, 3]),
        ({"day": {"max": "9999-12-31"}}, [1, 2, 4, 5]),
        ({"day": {"min": "0001-01-01"}}, [1, 2, 4, 5]),
        ({"status": ["Open"], "total_sales": {"min": None, "max": None}, "customer": ["ada", "Ada (UK)"]}, [4]),
        ({}, [1, 2, 3, 4, 5]),
    ],
)
def test_filters(made, filters, found):
    assert orders(ask(made(ROWS), filters=filters)) == found


def test_filters_search_and_sort_together(made):
    answer = ask(made(ROWS), filters={"status": ["Open", None]}, search="ada", sort="order", dir="desc")
    assert orders(answer) == [4, 3]


@pytest.mark.parametrize(
    "filters, said",
    [
        ({"order": ["abc"]}, "takes numbers"),
        ({"order": [True]}, "takes numbers"),
        ({"order": {"min": "1"}}, "takes numbers"),
        ({"paid": [1]}, "takes true or false"),
        ({"status": [1]}, "takes text"),
        ({"status": {"min": "a"}}, "for numbers and dates"),
        ({"day": ["yesterday"]}, "takes dates"),
        ({"day": [20261224]}, "takes dates"),
        ({"day": {"max": "2026-13-45"}}, "takes dates"),
        ({"day": ["2026-12-24T00:00:00+05:30"]}, "has no time zone"),
        ({"day": {"most": "2026-12-24"}}, "a list of values"),
        ({"day": {}}, "a list of values"),
        ({"day": "2026-12-24"}, "a list of values"),
        ({"nope": [1]}, 'no column called "nope"'),
    ],
)
def test_a_filter_that_does_not_fit_says_so(made, filters, said):
    with pytest.raises(TableError, match=said):
        ask(made(ROWS), filters=filters)


@pytest.mark.parametrize("text", ["[", "[]", "1", "null", '"x"', '{"order": [NaN]}', "{'order': [1]}", "[" * 3000, '{"status": ["\\ud800"]}'])
def test_filters_that_are_not_json_by_column(made, text):
    with pytest.raises(TableError, match="JSON by column"):
        table_page(made(ROWS), {"filters": text}, columns=LISTED)


# ---- Dates and times ----


def times(zone=None):
    return [
        {"order": 1, "at": datetime(2026, 12, 23, 23, 59, 59, tzinfo=zone)},
        {"order": 2, "at": datetime(2026, 12, 24, 0, 0, tzinfo=zone)},
        {"order": 3, "at": datetime(2026, 12, 24, 23, 59, 59, tzinfo=zone)},
        {"order": 4, "at": datetime(2026, 12, 25, 0, 0, tzinfo=zone)},
        {"order": 5, "at": None},
    ]


@pytest.mark.parametrize("zone", [None, timezone.utc, ZoneInfo("America/New_York")])
def test_a_date_with_no_time_is_the_whole_day(made, zone):
    data = made(times(zone))
    assert orders(ask(data, ["order", "at"], filters={"at": {"max": "2026-12-24"}})) == [1, 2, 3]
    assert orders(ask(data, ["order", "at"], filters={"at": {"min": "2026-12-24"}})) == [2, 3, 4]
    assert orders(ask(data, ["order", "at"], filters={"at": ["2026-12-24", None]})) == [2, 3, 5]
    assert orders(ask(data, ["order", "at"], filters={"at": {"max": "2026-12-24T00:00:00"}})) == [1, 2]


def test_times_are_sent_with_their_offset(made):
    kinds = lambda answer: [answer["columns"][1]["type"], answer["rows"][0]["at"]]  # noqa: E731
    assert kinds(ask(made(times()), ["order", "at"])) == ["datetime", "2026-12-23T23:59:59"]
    assert kinds(ask(made(times(ZoneInfo("America/New_York"))), ["order", "at"])) == ["datetime", "2026-12-23T23:59:59-05:00"]


def test_a_filter_in_another_zone_is_the_same_moment(made):
    data = made(times(timezone.utc))
    # 05:30 in India is midnight UTC.
    assert orders(ask(data, ["order", "at"], filters={"at": ["2026-12-24T05:30:00+05:30"]})) == [2]
    assert orders(ask(data, ["order", "at"], filters={"at": {"max": "2026-12-24T00:00:00Z"}})) == [1, 2]


def test_a_day_the_clocks_change_is_whole(made):
    zone = ZoneInfo("America/New_York")
    # 25 hours long: 23:30 is more than 24 hours after its midnight.
    data = made([{"order": 1, "at": datetime(2026, 11, 1, 23, 30, tzinfo=zone)}, {"order": 2, "at": datetime(2026, 11, 2, 0, 0, tzinfo=zone)}])
    assert orders(ask(data, ["order", "at"], filters={"at": ["2026-11-01"]})) == [1]


def test_times_that_are_all_midnight_are_dates(made):
    data = made([{"order": 1, "at": datetime(2026, 12, 24)}, {"order": 2, "at": None}])
    answer = ask(data, ["order", "at"])
    assert (answer["columns"][1]["type"], answer["rows"][0]["at"]) == ("date", "2026-12-24")


# ---- The type is the whole column's ----


def test_the_type_does_not_change_from_page_to_page(made):
    rows = [{"order": i, "at": datetime(2026, 1, 1) + timedelta(days=i), "id": i, "x": i} for i in range(20)]
    rows[19] = {"order": 19, "at": datetime(2026, 2, 1, 9, 30), "id": 2**60, "x": "end"}
    data = made(rows)
    first, last = (ask(data, "all", page=page, size=10) for page in (1, 2))
    assert first["columns"] == last["columns"]
    assert [column["type"] for column in first["columns"]] == ["number", "datetime", "text", "text"]
    # One id is too large for JavaScript, so every one is text.
    assert first["rows"][3]["id"] == "3"
    assert last["rows"][9]["id"] == "1152921504606846976"


def test_large_whole_numbers_still_sort_as_numbers(made):
    data = made([{"order": 1, "id": 9}, {"order": 2, "id": 2**60}, {"order": 3, "id": 10}, {"order": 4, "id": -(2**60)}])
    assert orders(ask(data, ["order", "id"], sort="id")) == [4, 1, 3, 2]
    assert orders(ask(data, ["order", "id"], search="11529215")) == [2, 4]
    assert orders(ask(data, ["order", "id"], filters={"id": ["10"]})) == [3]


def test_the_largest_exact_whole_number_is_a_number(made):
    answer = ask(made([{"id": 2**53 - 1}, {"id": 1 - 2**53}]), ["id"])
    assert (answer["columns"][0]["type"], answer["rows"][0]["id"]) == ("number", 9007199254740991)


def test_decimals_are_numbers(made):
    data = made([{"order": 1, "price": Decimal("1.10")}, {"order": 2, "price": Decimal("NaN")}, {"order": 3, "price": Decimal("0.5")}])
    answer = ask(data, ["order", "price"], sort="price")
    assert answer["columns"][1]["type"] == "number"
    assert [row["price"] for row in answer["rows"]] == [0.5, 1.1, None]
    assert orders(ask(data, ["order", "price"], filters={"price": [1.1]})) == [1]


def test_infinity_is_missing(made):
    data = made([{"order": 1, "x": float("inf")}, {"order": 2, "x": 1.5}, {"order": 3, "x": float("nan")}, {"order": 4, "x": float("-inf")}])
    answer = ask(data, ["order", "x"], sort="x")
    assert [(row["order"], row["x"]) for row in answer["rows"]] == [(2, 1.5), (1, None), (3, None), (4, None)]
    assert orders(ask(data, ["order", "x"], filters={"x": [None]})) == [1, 3, 4]
    assert orders(ask(data, ["order", "x"], filters={"x": {"min": 0}})) == [2]


# ---- Only the listed columns ----


@pytest.mark.parametrize("params", [{"sort": "{}"}, {"filters": '{{"{}": ["a"]}}'}])
def test_a_column_that_is_not_listed_answers_as_if_it_were_not_there(made, params):
    said = []
    for name in ("secret", "nothing"):
        with pytest.raises(TableError) as caught:
            table_page(made(ROWS), {key: value.format(name) for key, value in params.items()}, columns=LISTED)
        said.append(str(caught.value).replace(name, "..."))
    assert said[0] == said[1] == 'There is no column called "...".'


def test_a_column_that_is_not_listed_is_never_sent_or_searched(made):
    answer = ask(made(ROWS), ["order"], search="a")
    assert answer["total"] == 0
    assert "secret" not in json.dumps(ask(made(ROWS)))


def test_all_sends_every_column(made):
    assert [column["key"] for column in ask(made(ROWS), "all")["columns"]] == [*LISTED, "secret"]


def test_nothing_from_the_request_is_run(made):
    for text in ("__import__('os').system('x')", "order == 1", "@pd.io", "`order`"):
        with pytest.raises(TableError, match="There is no column"):
            ask(made(ROWS), sort=text)


# ---- What the address says wrong ----


@pytest.mark.parametrize(
    "params, said",
    [
        ({"page": "0"}, "`page` is a whole number from 1"),
        ({"page": "-1"}, "`page` is a whole number from 1"),
        ({"page": "1.5"}, "`page` is a whole number from 1"),
        ({"page": "٣"}, "`page` is a whole number from 1"),
        ({"page": "9" * 5000}, "`page` is a whole number from 1"),
        ({"size": "0"}, "`size` is a whole number from 1"),
        ({"size": "ten"}, "`size` is a whole number from 1"),
        ({"dir": "down", "sort": "order"}, '`dir` is "asc" or "desc"'),
        ({"search": "x" * 201}, "The search is too long"),
        ({"filters": json.dumps({"status": ["x" * 4000]})}, "The filters are too long"),
    ],
)
def test_a_bad_request_says_what_is_wrong(made, params, said):
    with pytest.raises(TableError, match=said) as caught:
        table_page(made(ROWS), params, columns=LISTED)
    assert len(str(caught.value)) < 200


# ---- What the developer got wrong ----


def test_columns_must_be_listed():
    with pytest.raises(TypeError, match="columns"):
        table_page(ROWS, {})
    with pytest.raises(TypeError, match=r"columns=\['order'\]"):
        table_page(ROWS, {}, columns="order")
    with pytest.raises(ValueError, match="empty"):
        table_page(ROWS, {}, columns=[])


def test_columns_that_are_not_right(made):
    data = made(ROWS)
    with pytest.raises(ValueError, match="Did you mean 'total_sales'"):
        table_page(data, {}, columns=["total_sale"])
    with pytest.raises(ValueError, match="listed twice"):
        table_page(data, {}, columns=["order", "order"])
    with pytest.raises(ValueError, match="isn't text"):
        table_page(data, {}, columns=[2024])
    # A mistake of the developer's, not of the request.
    with pytest.raises(ValueError) as caught:
        table_page(data, {}, columns=["nope"])
    assert not isinstance(caught.value, TableError)


def test_a_frame_that_is_not_right():
    data = frame(ROWS)
    with pytest.raises(ValueError, match=r"call `df.reset_index\(\)`"):
        table_page(data.set_index("order"), {}, columns=["order", "status"])
    twice = pd.concat([data[["order"]], data[["order"]]], axis=1)
    with pytest.raises(ValueError, match="two columns called 'order'"):
        table_page(twice, {}, columns=["order"])
    with pytest.raises(ValueError, match="several header levels"):
        table_page(pd.DataFrame([[1, 2]], columns=pd.MultiIndex.from_tuples([("a", "b"), ("a", "c")])), {}, columns="all")
    with pytest.raises(ValueError, match="isn't text"):
        table_page(pd.DataFrame([[1, 2]], columns=[2024, 2025]), {}, columns="all")


@pytest.mark.parametrize("data", [None, 5, "text", [1, 2], {"a": 1}])
def test_data_of_another_kind(data):
    with pytest.raises(TypeError, match="a pandas DataFrame, a list of dicts"):
        table_page(data, {}, columns=["a"])


# ---- pandas' own kinds of column ----


def test_an_index_that_repeats():
    data = frame(ROWS)
    data.index = [0, 0, 0, 1, 1]
    assert orders(ask(data, sort="total_sales")) == [5, 2, 1, 4, 3]
    assert orders(ask(data, filters={"total_sales": {"min": 5}}, search="ada")) == [4]


def test_an_ordered_category_sorts_in_its_own_order():
    sizes = pd.Categorical(["High", "Low", None, "Medium", "Low"], categories=["Low", "Medium", "High"], ordered=True)
    data = pd.DataFrame({"order": range(1, 6), "size": sizes})
    assert orders(ask(data, ["order", "size"], sort="size")) == [2, 5, 4, 1, 3]
    assert orders(ask(data, ["order", "size"], sort="size", dir="desc")) == [1, 4, 2, 5, 3]
    assert orders(ask(data, ["order", "size"], filters={"size": ["Low", None]})) == [2, 3, 5]


def test_an_unordered_category_is_its_values():
    data = pd.DataFrame({"order": [1, 2, 3], "size": pd.Categorical(["b", "a", None]), "n": pd.Categorical([3, 1, 2])})
    answer = ask(data, "all", sort="n")
    assert orders(answer) == [2, 3, 1]
    assert [column["type"] for column in answer["columns"]] == ["number", "text", "number"]
    assert orders(ask(data, "all", search="A")) == [2]


@pytest.mark.parametrize("dtype", ["Int64", "Float64", "boolean", "string"])
def test_columns_with_pandas_own_missing_value(dtype):
    values = {"Int64": [2, None, 1], "Float64": [2.5, None, 1.0], "boolean": [True, None, False], "string": ["b", None, "a"]}[dtype]
    data = pd.DataFrame({"order": [1, 2, 3], "x": pd.array(values, dtype=dtype)})
    answer = ask(data, ["order", "x"], sort="x")
    assert orders(answer) == [3, 1, 2]
    assert [row["x"] for row in answer["rows"]] == [values[2], values[0], None]
    assert orders(ask(data, ["order", "x"], filters={"x": [None, values[0]]})) == [1, 2]


def test_arrows_kinds_of_column():
    pyarrow = pytest.importorskip("pyarrow")
    rows = [
        {"order": 1, "id": 7, "x": 1.5, "paid": True, "name": "Zoë", "at": datetime(2026, 12, 24, 9), "day": date(2026, 12, 24), "price": Decimal("1.10"), "utc": datetime(2026, 12, 24, 9, tzinfo=timezone.utc)},
        {"order": 2, "id": None, "x": None, "paid": None, "name": None, "at": None, "day": None, "price": None, "utc": None},
        {"order": 3, "id": 2**60, "x": float("inf"), "paid": False, "name": "ada", "at": datetime(2026, 12, 25), "day": date(2026, 12, 23), "price": Decimal("0.50"), "utc": datetime(2026, 12, 25, tzinfo=timezone.utc)},
    ]
    data = pyarrow.Table.from_pylist(rows).to_pandas(types_mapper=pd.ArrowDtype)
    asked = [{"search": "ZOË"}] + [{"sort": name, "dir": direction} for name in rows[0] for direction in ("asc", "desc")]
    asked += [
        {"filters": filters}
        for filters in (
            {"at": {"max": "2026-12-24"}},
            {"day": ["2026-12-23", None]},
            {"utc": ["2026-12-24"]},
            {"price": [1.1]},
            {"price": {"min": 1}},
            {"paid": [True, None]},
            {"id": [None, "7"]},
            {"x": {"min": 1}},
            {"name": ["ada"]},
        )
    ]
    for params in asked:
        assert ask(data, "all", **params) == ask(rows, "all", **params), params
        assert read(data, "all", **params) == read(rows, "all", **params), params


@pytest.mark.parametrize("dtype", ["float64", "Float64"])
def test_a_nan_from_a_division_is_missing(dtype):
    # pandas before 3 keeps it in a Float64, where notna() says it's there.
    data = pd.DataFrame({"share": pd.array([0, 1, 5], dtype=dtype) / pd.array([0, 1, 1], dtype=dtype)})
    answer = ask(data, ["share"], filters={"share": [None]})
    assert (answer["rows"], answer["total"]) == ([{"share": None}], 1)
    assert [row["share"] for row in ask(data, ["share"], sort="share", dir="desc")["rows"]] == [5, 1, None]
    assert added(data, ["share"]) == {"share": 6}


def test_a_length_of_time_is_text():
    data = pd.DataFrame({"order": [1, 2], "took": pd.to_timedelta(["1 day", None])})
    answer = ask(data, ["order", "took"])
    assert answer["columns"][1]["type"] == "text"
    assert [row["took"] for row in answer["rows"]] == ["1 days 00:00:00", None]


# ---- Totals ----


def test_totals_are_of_every_matching_row(made):
    data = made(ROWS)
    # Not only of the page, and the missing one is skipped.
    assert added(data, ["order", "total_sales"], LISTED, size=2) == {"order": 15, "total_sales": 43}
    assert added(data, ["total_sales"], LISTED, size=2, page=3, sort="total_sales", dir="desc") == {"total_sales": 43}
    assert added(data, ["total_sales"], LISTED, search="ada") == {"total_sales": 20.5}
    assert added(data, ["total_sales"], LISTED, filters={"status": ["Open"], "paid": [True]}) == {"total_sales": 41}


def test_an_answer_has_totals_only_if_asked(made):
    plain = ask(made(ROWS))
    assert "totals" not in plain
    assert table_page(made(ROWS), {}, columns=LISTED, totals=["order"]) == {**plain, "totals": {"order": 15}}


def test_the_total_of_nothing_is_zero(made):
    data = made(ROWS)
    assert added(data, ["order", "total_sales"], LISTED, search="nobody") == {"order": 0, "total_sales": 0}
    # Row 3, whose total is missing.
    assert added(data, ["total_sales"], LISTED, filters={"status": [None]}) == {"total_sales": 0}


@pytest.mark.parametrize("rows", [[], [{"total": None}], pd.DataFrame(columns=["total"]), pd.DataFrame({"total": [None, None]})])
def test_a_column_with_no_values_yet_adds_up_to_zero(rows):
    # What a query gives for someone who has sold nothing.
    assert added(rows, ["total"]) == {"total": 0}


def test_a_total_has_no_stray_digits(made):
    # pandas gets more than half of these wrong, by ...0000001.
    chance = random.Random(3)
    for _ in range(100):
        # Sales, and refunds.
        cents = [chance.choice([1, 1, -1]) * chance.randrange(1, 99999) for _ in range(chance.randrange(3, 60))]
        assert added(made([{"price": cent / 100} for cent in cents]), ["price"]) == {"price": sum(cents) / 100}


def test_a_total_of_large_numbers(made):
    # Past 2**63, where pandas goes round to a negative number.
    assert added(made([{"n": 2**53 - 1}] * 2000), ["n"]) == {"n": float((2**53 - 1) * 2000)}
    # A column that is sent as text has its total as text, with every digit.
    assert added(made([{"n": 2**53 + 1}, {"n": 2}]), ["n"]) == {"n": "9007199254740995"}
    assert added(made([{"n": 1e308}, {"n": 1e308}]), ["n"]) == {"n": None}


def test_a_total_of_decimals_and_of_a_mix(made):
    assert added(made([{"n": Decimal("0.10")}, {"n": Decimal("0.20")}, {"n": Decimal("NaN")}]), ["n"]) == {"n": 0.3}
    assert added([{"n": Decimal("0.10")}, {"n": 2.5}, {"n": 3}], ["n"]) == {"n": 5.6}
    assert added(made([{"n": float("inf")}, {"n": 1.5}]), ["n"]) == {"n": 1.5}


@pytest.mark.parametrize("dtype", ["int8", "Int64", "UInt64", "float32", "Float64"])
def test_a_total_of_each_kind_of_number(dtype):
    # 100 + 100 is past the end of an int8.
    data = pd.DataFrame({"n": pd.array([100, 100, 5], dtype=dtype)}, index=[7, 7, 7])
    assert added(data, ["n"], sort="n") == {"n": 205}


def test_a_total_isnt_a_way_to_a_private_column(made):
    with pytest.raises(ValueError, match="^`totals` has 'secret', which isn't in `columns`. Add it there too.$"):
        table_page(made(ROWS), {}, columns=LISTED, totals=["secret"])
    # Nothing in the request asks for one.
    assert "totals" not in ask(made(ROWS), totals="order")


@pytest.mark.parametrize("name, value", [("customer", "'Zoë'"), ("paid", "True"), ("day", r"(Timestamp|datetime\.date)\(.*\)")])
def test_only_numbers_add_up(made, name, value):
    with pytest.raises(ValueError, match=f"^`totals` can't add up the column '{name}': {value} isn't a number.$"):
        table_page(made(ROWS), {}, columns=LISTED, totals=["order", name])


def test_mistakes_in_totals(made):
    # One word among the numbers of a file.
    with pytest.raises(ValueError, match="can't add up the column 'n': 'N/A' isn't a number"):
        added(made([{"n": 1}, {"n": "N/A"}]), ["n"])
    with pytest.raises(ValueError, match=r"isn't in `columns`\. Did you mean 'total_sales'\?"):
        added(made(ROWS), ["total_sale"], LISTED)
    with pytest.raises(TypeError, match=r"`totals` is a list of names, such as totals=\['order'\]"):
        added(made(ROWS), "order", LISTED)


# ---- The CSV ----


def read(data, columns=LISTED, **params):
    """The CSV's lines, header and all, as a spreadsheet reads them."""
    file = table_csv(data, {name: json.dumps(value) if name == "filters" else str(value) for name, value in params.items()}, columns=columns)
    assert file.startswith(b"\xef\xbb\xbf")
    return list(csv.reader(io.StringIO(file.decode("utf-8-sig"), newline="")))


def test_the_csv_has_every_matching_row_in_order(made):
    assert read(made(ROWS), sort="total_sales", dir="desc", filters={"total_sales": {"min": 0}}, page=3, size=1) == [
        ["Order", "Customer", "Status", "Total sales", "Paid", "Day"],
        ["1", "Zoë", "Open", "20.5", "True", "2026-12-24"],
        ["4", "Ada (UK)", "Open", "20.5", "True", "2026-01-02"],
        ["2", "Straße 7", "Paid", "5.0", "False", "2026-12-23"],
    ]


def test_missing_values_are_empty_cells(made):
    assert read(made(ROWS), filters={"day": [None]})[1] == ["3", "ada", "", "", "", ""]


def test_the_csv_has_only_the_listed_columns(made):
    file = table_csv(made(ROWS), {}, columns=["order"])
    assert file.decode("utf-8-sig") == "Order\r\n1\r\n2\r\n3\r\n4\r\n5\r\n"
    with pytest.raises(TableError, match="There is no column"):
        table_csv(made(ROWS), {"sort": "secret"}, columns=["order"])


@pytest.mark.parametrize("text", ["=1+1", "+91 98", "-x", "@SUM(A1)", "\t=1", "\r=1", "\n=1", "＝1+1", '=HYPERLINK("http://x","a")'])
def test_text_is_never_a_formula(made, text):
    assert read(made([{"note": text}, {"note": "a"}]), ["note"])[1] == ["'" + text]


def test_numbers_and_dates_are_left_alone(made):
    rows = [{"n": -12.5, "price": Decimal("-1.10"), "id": -(2**60), "at": datetime(2026, 12, 24, 18, 0, 31)}]
    assert read(made(rows), "all")[1] == ["-12.5", "-1.10", "-1152921504606846976", "2026-12-24 18:00:31"]


@pytest.mark.parametrize("text", ['say "hi"', "a,b", "two\nlines", "two\r\nlines", "'", ";", "日本", " x "])
def test_text_comes_back_as_it_was(made, text):
    rows = read(made([{"order": 1, "note": text}, {"order": 2, "note": "end"}]), "all")
    assert rows[1:] == [["1", text], ["2", "end"]]


def test_the_csv_has_a_most():
    rows = [{"order": i} for i in range(30)]
    assert len(read(rows, "all")) == 31
    assert table_csv(rows, {}, columns="all", max_rows=2).decode("utf-8-sig") == "Order\r\n0\r\n1\r\n"


def test_the_csv_of_no_rows_is_its_header(made):
    assert read(made(ROWS), ["order", "status"], search="nobody") == [["Order", "Status"]]
    assert read([], ["order"]) == [["Order"]]


def test_a_page_has_no_download():
    with pytest.raises(TableError, match="no download"):
        ask(ROWS, format="csv")


# ---- Both kinds of data, asked the same ----


@pytest.mark.parametrize("seed", range(8))
def test_a_frame_and_a_list_answer_the_same(seed):
    chance = random.Random(seed)
    some = lambda *values: None if chance.random() < 0.2 else chance.choice(values)  # noqa: E731
    rows = [
        {
            "order": i,
            "name": some("Ada", "ada", "Zoë", "Straße", "(x)", ""),
            "total": some(-1.5, 0.0, 2.25, 10.0, float("inf")),
            "count": chance.randrange(5),
            "paid": some(True, False),
            "at": some(datetime(2026, 1, 1), datetime(2026, 1, 1, 12), datetime(2026, 1, 2, 23, 59, 59)),
        }
        for i in range(60)
    ]
    data = frame(rows)
    data["paid"] = data["paid"].astype("boolean")
    data["at"] = pd.to_datetime(data["at"])
    asked = {
        "name": [["Ada", None], [""], []],
        "total": [[0, None], {"min": 0}, {"max": 2.25}, {"min": -1.5, "max": 9}],
        "count": [[1, 3], {"min": 2.5}],
        "paid": [[True], [None, False]],
        "at": [["2026-01-01"], {"max": "2026-01-01"}, {"min": "2026-01-01T12:00:00"}, [None]],
    }
    for _ in range(60):
        params = {"page": chance.randrange(1, 5), "size": chance.choice([5, 20])}
        if chance.random() < 0.7:
            params.update(sort=chance.choice(list(rows[0])), dir=chance.choice(["asc", "desc"]))
        if chance.random() < 0.3:
            params["search"] = chance.choice(["ADA", "strasse", "(", "z"])
        params["filters"] = {name: chance.choice(asked[name]) for name in chance.sample(list(asked), chance.randrange(3))}
        assert ask(data, "all", **params) == ask(rows, "all", **params), params
        assert read(data, "all", **params) == read(rows, "all", **params), params
        sums = added(data, ["total", "count"], "all", **params)
        assert sums == added(rows, ["total", "count"], "all", **params), params
        # What adding up the rows of every page gives.
        every = ask(rows, "all", **{**params, "page": 1, "size": 60})["rows"]
        assert sums == {name: sum(row[name] or 0 for row in every) for name in sums}, params


def test_without_pandas_a_list_of_dicts_works(monkeypatch):
    # An app that has no pandas: importing it would fail.
    monkeypatch.setitem(sys.modules, "pandas", None)
    monkeypatch.setitem(sys.modules, "numpy", None)
    answer = ask(ROWS, sort="total_sales", search="a", filters={"status": ["Open"]})
    assert orders(answer) == [4]


# ---- Picked rows ----


def test_pick_changes_nothing_when_the_column_tells_the_rows_apart(made):
    assert ask(made(ROWS), pick="order", sort="customer", size=2) == ask(made(ROWS), sort="customer", size=2)


@pytest.mark.parametrize(
    "values",
    [
        ["S-1", "S-2", "s-1", ""],
        [1, 2, 3, -1],
        [0.5, 1.5, 2.0, 1e9],
        [2**60, 2**60 + 1, 1, 2],
        [date(2026, 12, 24), date(2026, 12, 25), date(2025, 12, 24), date(2026, 1, 1)],
        [datetime(2026, 12, 24, 18, 0, second) for second in range(4)],
        pd.Series(["Low", "High", "Mid", "None"], dtype="category").tolist(),
    ],
)
def test_keys_are_the_values_the_rows_are_sent_with(made, values):
    data = made([{"id": value, "n": n} for n, value in enumerate(values)])
    sent = [row["id"] for row in table_page(data, {"pick": "id"}, columns="all")["rows"]]
    assert table_keys(data, {"pick": "id"}, columns="all") == sent
    assert table_keys(data, {"pick": "id", "sort": "n", "dir": "desc"}, columns="all") == sent[::-1]


def test_keys_are_of_every_row_that_matches(made):
    def keys(**params):
        return table_keys(made(ROWS), {"pick": "order", **params}, columns=LISTED)

    assert keys(page="2", size="1") == [1, 2, 3, 4, 5]
    assert keys(filters=json.dumps({"total_sales": {"min": 0}}), sort="total_sales", dir="desc") == [1, 4, 2]
    assert keys(search="ada") == [3, 4]
    assert keys(search="nobody") == []


def test_keys_have_a_most():
    rows = [{"order": i} for i in range(10_005)]
    assert len(table_keys(rows, {"pick": "order"}, columns="all")) == 10_000
    assert table_keys(rows, {"pick": "order", "sort": "order", "dir": "desc"}, columns="all", max_rows=2) == [10_004, 10_003]


@pytest.mark.parametrize(
    ("values", "said"),
    [
        (["S-1", "S-2", "S-1"], 'more than one row has "S-1".'),
        ([7, 8, 8], 'more than one row has "8".'),
        ([Decimal("1.10"), Decimal("1.1"), Decimal("2")], 'more than one row has "1.1".'),
        ([True, False, True], 'more than one row has "true".'),
        ([date(2026, 12, 24), date(2026, 12, 24), date(2026, 12, 25)], 'more than one row has "2026-12-24".'),
        # As text, as they are sent, these two are the same.
        ([1, "1", "x"], 'more than one row has "1".'),
        (["S-1", None, "S-2"], "a row has no value in it."),
        ([1.0, math.nan, 2.0], "a row has no value in it."),
        ([1.0, math.inf, 2.0], "a row has no value in it."),
    ],
)
def test_a_column_that_does_not_tell_the_rows_apart_is_refused(made, values, said):
    data = made([{"id": value} for value in values])
    for asked in (table_page, table_keys):
        with pytest.raises(TableError) as error:
            asked(data, {"pick": "id"}, columns="all")
        assert str(error.value) == '"id" can\'t tell the rows apart: ' + said


def test_the_rows_are_told_apart_among_all_of_them_not_only_those_that_match(made):
    data = made([{"id": 1, "open": "yes"}, {"id": 1, "open": "no"}])
    with pytest.raises(TableError, match="more than one row has"):
        table_page(data, {"pick": "id", "search": "yes"}, columns="all")


def test_other_mistakes_in_pick(made):
    data = made([{"id": 1, "days": [1, 2], "secret": 3}, {"id": 2, "days": [1, 3], "secret": 4}])
    for name, said in [
        ("days", '"days" holds lists of numbers, so it can\'t tell the rows apart.'),
        ("secret", 'There is no column called "secret".'),
        ("nope", 'There is no column called "nope".'),
    ]:
        for asked in (table_page, table_keys):
            with pytest.raises(TableError) as error:
                asked(data, {"pick": name}, columns=["id", "days"])
            assert str(error.value) == said
    with pytest.raises(TableError, match="`pick` is missing"):
        table_keys(data, {}, columns=["id"])


def test_no_rows_to_pick(made):
    assert table_page([], {"pick": "order"}, columns=["order"])["rows"] == []
    assert table_keys([], {"pick": "order"}, columns=["order"]) == []
    assert table_keys(made(ROWS)[:0], {"pick": "order"}, columns=["order"]) == []


# ---- Hidden columns ----


def test_a_search_skips_the_hidden_columns(made):
    assert ask(made(ROWS), search="ada")["total"] == 2
    assert ask(made(ROWS), search="ada", hide="customer")["total"] == 0
    assert ask(made(ROWS), search="ada", hide="status,day")["total"] == 2
    # With no text column left, there is nothing to find.
    assert ask(made(ROWS), search="a", hide="customer,status")["total"] == 0
    assert table_keys(made(ROWS), {"pick": "order", "search": "ada", "hide": "customer"}, columns=LISTED) == []


def test_hiding_a_column_changes_nothing_else(made):
    asked = {"sort": "customer", "dir": "desc", "filters": {"total_sales": {"min": 0}}, "size": 2, "pick": "order"}
    # The rows still have it: the table's own cells may need its value.
    assert ask(made(ROWS), hide="customer,total_sales,order", **asked) == ask(made(ROWS), **asked)


def test_the_totals_are_of_the_rows_a_search_finds_without_the_hidden_columns(made):
    table = _Table(made(ROWS), LISTED, ["total_sales"])
    sums = [table.page({"search": "ada", "hide": hide}, 50, 500)["totals"] for hide in ("", "customer", "status", "")]
    assert sums == [{"total_sales": 20.5}, {"total_sales": 0}, {"total_sales": 20.5}, {"total_sales": 20.5}]


def test_the_csv_leaves_out_the_hidden_columns(made):
    asked = {"sort": "total_sales", "dir": "desc", "filters": {"total_sales": {"min": 0}}}
    assert read(made(ROWS), hide="total_sales,customer,paid", **asked) == [
        ["Order", "Status", "Day"],
        ["1", "Open", "2026-12-24"],
        ["4", "Open", "2026-01-02"],
        ["2", "Paid", "2026-12-23"],
    ]
    assert len(read(made(ROWS), hide="customer", search="ada")) == 1
    with pytest.raises(TableError, match="`hide` has every column"):
        read(made(ROWS), hide=",".join(LISTED))


def test_a_hidden_column_with_a_comma_in_its_name(made):
    data = made([{"Revenue, USD": "a", "Revenue": "b", " USD": "c"}])
    assert read(data, "all", hide="Revenue%2C USD")[0] == ["Revenue", "USD"]
    assert read(data, "all", hide="Revenue, USD")[0] == ["Revenue, USD"]


def test_a_hidden_column_that_is_not_there_is_skipped(made):
    # One the table has but the server doesn't, one that isn't listed, and
    # none at all. None of them says which is which.
    for hide in ("actions", "secret", "", ",", ",,actions,"):
        assert ask(made(ROWS), hide=hide, search="ada") == ask(made(ROWS), search="ada")
        assert read(made(ROWS), hide=hide) == read(made(ROWS))
    assert read([], ["order"], hide="actions") == [["Order"]]
