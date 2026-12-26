"""spidder.server's table_route, in a FastAPI app, asked as a server would
ask it. Run in CPython with pytest.

    pip install pandas pytest fastapi && python -m pytest tests/python
"""

import asyncio
import json
import random
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote, urlencode

import pandas as pd
import pytest

pytest.importorskip("fastapi")
from fastapi import APIRouter, Depends, FastAPI, HTTPException, Request  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))

from spidder.server import _KEPT, _Series, _Table, _Values, table_page, table_route  # noqa: E402

ROWS = [{"order": i, "customer": name, "cost": 9} for i, name in enumerate(["Ada", "Zoë", "Lin"], 1)]


def get(app, address, headers=()):
    """The status and the JSON of a GET, straight from the app."""
    status, _, body = fetch(app, address, headers)
    try:
        return status, json.loads(body)
    except ValueError:
        return status, body.decode()


def count_finds(monkeypatch):
    """A list that grows each time a table sorts, searches or filters."""
    found = []
    find = _Table._find

    def counted(table, params):
        found.append(table)
        return find(table, params)

    monkeypatch.setattr(_Table, "_find", counted)
    return found


def fetch(app, address, headers=()):
    """The status, headers and body of a GET."""
    path, _, query = address.partition("?")
    sent = []
    scope = {
        "type": "http",
        "asgi": {"version": "3.0"},
        "http_version": "1.1",
        "method": "GET",
        "scheme": "http",
        "path": path,
        "raw_path": path.encode(),
        "root_path": "",
        "query_string": query.encode(),
        "headers": [(name.encode(), value.encode()) for name, value in dict(headers).items()],
        "client": ("127.0.0.1", 1),
        "server": ("127.0.0.1", 80),
    }

    async def receive():
        return {"type": "http.request", "body": b"", "more_body": False}

    async def send(message):
        sent.append(message)

    asyncio.run(app(scope, receive, send))
    received = {name.decode(): value.decode() for name, value in sent[0]["headers"]}
    return sent[0]["status"], received, b"".join(message.get("body", b"") for message in sent)


@pytest.mark.parametrize("data", [pd.DataFrame(ROWS), ROWS, lambda: ROWS, lambda: pd.DataFrame(ROWS)])
def test_one_line_answers_pages(data):
    app = FastAPI()
    table_route(app, "/api/sales", data, columns=["order", "customer"])
    status, answer = get(app, "/api/sales?sort=order&dir=desc&size=2")
    assert status == 200
    assert answer["rows"] == [{"order": 3, "customer": "Lin"}, {"order": 2, "customer": "Zoë"}]
    assert (answer["total"], answer["page"], answer["size"]) == (3, 1, 2)
    assert get(app, "/api/sales?search=" + quote("ZOË"))[1]["total"] == 1
    assert get(app, "/api/sales?filters=" + quote('{"order": {"min": 2}}'))[1]["total"] == 2


def test_a_bad_request_is_a_422_that_says_why():
    app = FastAPI()
    table_route(app, "/api/sales", ROWS, columns=["order"])
    assert get(app, "/api/sales?sort=cost") == (422, {"detail": 'There is no column called "cost".'})
    assert get(app, "/api/sales?page=0") == (422, {"detail": '`page` is a whole number from 1, not "0".'})


def test_size_and_max_size():
    app = FastAPI()
    table_route(app, "/api/sales", ROWS, columns=["order"], size=1, max_size=2)
    assert get(app, "/api/sales")[1]["size"] == 1
    assert get(app, "/api/sales?size=100")[1]["size"] == 2


@pytest.mark.parametrize(
    "path, name", [("/api/sales", "sales.csv"), ("/sales/{year}", "sales.csv"), ("/", "table.csv"), ("/api/my sales.v2/", "my-sales-v2.csv")]
)
def test_the_download(path, name):
    app = FastAPI()
    table_route(app, path, ROWS, columns=["order", "customer"])
    status, headers, body = fetch(app, path.replace("{year}", "2026") + "?format=csv&search=" + quote("zoë"))
    assert (status, headers["content-type"]) == (200, "text/csv; charset=utf-8")
    assert headers["content-disposition"] == f'attachment; filename="{name}"'
    assert body.decode("utf-8-sig") == "Order,Customer\r\n2,Zoë\r\n"


def test_the_answer_says_how_many_rows_a_download_has():
    app = FastAPI()
    table_route(app, "/api/sales", ROWS, columns=["order"])
    table_route(app, "/api/few", ROWS, columns=["order"], download=2)
    table_route(app, "/api/none", ROWS, columns=["order"], download=0)
    assert get(app, "/api/sales")[1]["download"] == 100_000
    assert get(app, "/api/few")[1]["download"] == 2
    assert fetch(app, "/api/few?format=csv")[2].decode("utf-8-sig") == "Order\r\n1\r\n2\r\n"
    assert "download" not in get(app, "/api/none")[1]
    assert get(app, "/api/none?format=csv") == (422, {"detail": "There is no download here."})


def test_a_download_that_goes_wrong_is_a_422():
    app = FastAPI()
    table_route(app, "/api/sales", ROWS, columns=["order"])
    assert get(app, "/api/sales?format=csv&sort=cost") == (422, {"detail": 'There is no column called "cost".'})
    assert get(app, "/api/sales?format=xlsx") == (422, {"detail": '`format` is "csv", "keys" or "chart", not "xlsx".'})


def test_mistakes_stop_the_app_as_it_starts():
    app = FastAPI()
    with pytest.raises(TypeError, match="columns"):
        table_route(app, "/api/sales", ROWS)
    with pytest.raises(ValueError, match="no column 'totl'"):
        table_route(app, "/api/sales", ROWS, columns=["totl"])
    # A function's data isn't there yet, but the list of columns is.
    for columns, said in (([], "empty"), (["order", "order"], "listed twice"), ([1], "isn't text")):
        with pytest.raises(ValueError, match=said):
            table_route(app, "/api/sales", lambda: ROWS, columns=columns)
    table_route(app, "/api/sales", lambda: ROWS, columns="all")
    assert get(app, "/api/sales")[1]["rows"][0] == ROWS[0]


def test_a_function_with_a_column_missing_says_so_on_the_first_request():
    app = FastAPI()
    table_route(app, "/api/sales", lambda: ROWS, columns=["totl"])
    with pytest.raises(ValueError, match="no column 'totl'"):
        get(app, "/api/sales")


def test_a_function_is_called_for_each_request_with_what_it_asks_for():
    def user(request: Request):
        return request.headers.get("x-user", "nobody")

    def sales(name: str = Depends(user)):
        return [row for row in ROWS if row["customer"] == name]

    app = FastAPI()
    table_route(app, "/api/sales", sales, columns=["order"])
    assert get(app, "/api/sales", {"x-user": "Ada"})[1]["rows"] == [{"order": 1}]
    assert get(app, "/api/sales", {"x-user": "Lin"})[1]["rows"] == [{"order": 3}]
    assert get(app, "/api/sales")[1]["total"] == 0


def test_an_async_function():
    async def sales():
        return ROWS

    app = FastAPI()
    table_route(app, "/api/sales", sales, columns=["order"])
    assert get(app, "/api/sales")[1]["total"] == 3


def test_a_login_check():
    def signed_in(request: Request):
        if request.headers.get("authorization") != "Bearer right":
            raise HTTPException(401, "Sign in first.")

    app = FastAPI()
    table_route(app, "/api/sales", ROWS, columns=["order"], dependencies=[Depends(signed_in)])
    assert get(app, "/api/sales") == (401, {"detail": "Sign in first."})
    assert get(app, "/api/sales", {"authorization": "Bearer right"})[1]["total"] == 3


def test_a_router_with_a_prefix_and_two_tables():
    router = APIRouter(prefix="/api")
    table_route(router, "/sales", ROWS, columns=["order"])
    table_route(router, "/people", ROWS, columns=["customer"])
    app = FastAPI()
    app.include_router(router)
    assert list(get(app, "/api/sales")[1]["rows"][0]) == ["order"]
    assert list(get(app, "/api/people")[1]["rows"][0]) == ["customer"]
    # /docs, whose names for the two must not be the same.
    names = [path["get"]["operationId"] for path in get(app, "/openapi.json")[1]["paths"].values()]
    assert len(set(names)) == 2


def test_the_sorting_is_done_in_a_worker_thread():
    threads = []

    class Rows(list):
        def __iter__(self):
            threads.append(threading.current_thread())
            return super().__iter__()

    async def sales():
        return Rows(ROWS)

    app = FastAPI()
    table_route(app, "/api/sales", sales, columns=["order"])
    get(app, "/api/sales")
    assert threads and threading.main_thread() not in threads


@pytest.mark.parametrize("data", [pd.DataFrame(ROWS), ROWS])
def test_the_next_page_isnt_sorted_or_searched_again(data, monkeypatch):
    found = count_finds(monkeypatch)
    app = FastAPI()
    table_route(app, "/api/orders", data, columns=["order", "customer"], size=1)
    pages = [get(app, f"/api/orders?sort=customer&dir=desc&page={page}")[1] for page in (1, 2, 3)]
    assert [page["rows"][0]["customer"] for page in pages] == ["Zoë", "Lin", "Ada"]
    # Nor is the download, which has the same order.
    assert fetch(app, "/api/orders?sort=customer&dir=desc&format=csv")[0] == 200
    assert len(found) == 1
    # Another order, search or filter is another question.
    for query in ("sort=customer", "sort=order&dir=desc", "sort=customer&dir=desc&search=a", "sort=customer&dir=desc&filters=" + quote('{"order": [2]}')):
        assert get(app, f"/api/orders?{query}")[0] == 200
    assert len(found) == 5


@pytest.mark.parametrize("data", [ROWS, pd.DataFrame(ROWS)], ids=["list", "frame"])
def test_hiding_a_column_sorts_nothing_again_unless_it_changes_a_search(data, monkeypatch):
    found = count_finds(monkeypatch)
    app = FastAPI()
    table_route(app, "/api/orders", data, columns=["order", "customer"])
    for hide in ("", "customer", "order", "order,customer"):
        assert [row["order"] for row in get(app, f"/api/orders?sort=customer&hide={hide}")[1]["rows"]] == [1, 3, 2]
    assert len(found) == 1
    totals = [get(app, f"/api/orders?search=ada&hide={hide}")[1]["total"] for hide in ("", "customer", "order", "", "customer", "nope")]
    assert totals == [1, 0, 1, 1, 0, 1]
    assert len(found) == 4
    status, headers, body = fetch(app, "/api/orders?format=csv&hide=customer")
    assert (status, body.decode("utf-8-sig")) == (200, "Order\r\n1\r\n2\r\n3\r\n")
    assert get(app, "/api/orders?format=csv&hide=customer,order")[0] == 422


def test_a_mistake_isnt_remembered_as_an_answer():
    app = FastAPI()
    table_route(app, "/api/orders", ROWS, columns=["order", "customer"])
    for _ in range(2):
        assert get(app, "/api/orders?sort=cost") == (422, {"detail": 'There is no column called "cost".'})


def test_a_functions_data_is_sorted_for_each_request(monkeypatch):
    found = count_finds(monkeypatch)
    names = iter([["Ada", "Zoë"], ["Lin", "Bo"]])
    app = FastAPI()
    table_route(app, "/api/orders", lambda: [{"customer": name} for name in next(names)], columns=["customer"])
    assert [row["customer"] for row in get(app, "/api/orders?sort=customer")[1]["rows"]] == ["Ada", "Zoë"]
    assert [row["customer"] for row in get(app, "/api/orders?sort=customer")[1]["rows"]] == ["Bo", "Lin"]
    assert len(found) == 2


def test_only_the_last_few_orders_are_kept(monkeypatch):
    found = count_finds(monkeypatch)
    app = FastAPI()
    table_route(app, "/api/orders", pd.DataFrame(ROWS), columns=["order", "customer"])
    for i in range(50):
        get(app, f"/api/orders?search=a{i}")
        get(app, "/api/orders?sort=customer")
    # The one that is asked for again and again stays; the rest make way.
    assert len(found) == 51
    assert {len(table.kept) for table in found} == {_KEPT}


@pytest.mark.parametrize("data", [pd.DataFrame(ROWS * 40), ROWS * 40])
def test_what_is_kept_is_what_would_be_found(data):
    """Many questions, in many threads, answered as a new table answers."""
    app = FastAPI()
    table_route(app, "/api/orders", data, columns=["order", "customer"], size=7, download=0, totals=["order"])
    choose = random.Random(4)
    asked = [
        {
            "sort": choose.choice(["", "order", "customer"]),
            "dir": choose.choice(["", "asc", "desc"]),
            "search": choose.choice(["", "a", "Z", "nobody"]),
            "filters": choose.choice(["", '{"order": {"min": 2}}', '{"customer": ["Lin", null]}']),
            "page": str(choose.randint(1, 20)),
        }
        for _ in range(400)
    ]
    with ThreadPoolExecutor(8) as threads:
        answers = threads.map(lambda params: get(app, "/api/orders?" + urlencode(params)), asked)
        for params, answer in zip(asked, answers):
            assert answer == (200, table_page(data, params, columns=["order", "customer"], size=7, totals=["order"])), params


def test_totals():
    app = FastAPI()
    rows = [{**row, "cost": row["order"] * 1.5} for row in ROWS]
    table_route(app, "/api/orders", pd.DataFrame(rows), columns=["order", "customer", "cost"], size=1, totals=["cost"])
    assert get(app, "/api/orders")[1]["totals"] == {"cost": 9}
    assert get(app, "/api/orders?page=2&search=n")[1]["totals"] == {"cost": 4.5}
    # Only rows, so a sheet can sort them and add them up.
    assert fetch(app, "/api/orders?format=csv")[2].decode("utf-8-sig").splitlines()[-1] == "3,Lin,4.5"


@pytest.mark.parametrize("data", [ROWS, lambda: ROWS])
def test_a_total_that_isnt_listed_stops_the_app_as_it_starts(data):
    with pytest.raises(ValueError, match="`totals` has 'cost', which isn't in `columns`"):
        table_route(FastAPI(), "/api/orders", data, columns=["order"], totals=["cost"])


def test_a_functions_totals_are_of_its_own_rows():
    def mine(who: str):
        return [{"cost": 2}, {"cost": 3}] if who == "ada" else []

    app = FastAPI()
    table_route(app, "/api/orders", mine, columns=["cost"], totals=["cost"])
    assert get(app, "/api/orders?who=ada")[1]["totals"] == {"cost": 5}
    assert get(app, "/api/orders?who=lin")[1]["totals"] == {"cost": 0}


def test_turning_the_page_doesnt_add_up_again(monkeypatch):
    summed = []
    sum_of = _Series.sum
    monkeypatch.setattr(_Series, "sum", lambda column, rows: summed.append(len(rows)) or sum_of(column, rows))
    app = FastAPI()
    table_route(app, "/api/orders", pd.DataFrame(ROWS), columns=["order", "customer"], size=1, totals=["order"])
    for query in ("page=1", "page=2", "sort=customer", "sort=customer&dir=desc&page=3"):
        assert get(app, f"/api/orders?{query}")[1]["totals"] == {"order": 6}
    assert summed == [3]
    for query in ("search=ada", "search=ada&page=2", "search=ada&sort=order"):
        assert get(app, f"/api/orders?{query}")[1]["totals"] == {"order": 1}
    assert summed == [3, 1]
    for i in range(20):
        get(app, f"/api/orders?search=n{i}")
    assert len(summed) == 22


@pytest.mark.parametrize("data", [pd.DataFrame(ROWS), ROWS, lambda: ROWS, lambda: pd.DataFrame(ROWS)])
def test_every_matching_row_can_be_picked(data):
    app = FastAPI()
    table_route(app, "/api/orders", data, columns=["order", "customer"], pick_all=2)
    assert get(app, "/api/orders?format=keys&pick=order&sort=order&dir=desc") == (200, {"keys": [3, 2]})
    assert get(app, "/api/orders?format=keys&pick=customer&search=ad") == (200, {"keys": ["Ada"]})
    assert get(app, "/api/orders?format=keys&pick=cost") == (422, {"detail": 'There is no column called "cost".'})
    assert get(app, "/api/orders?format=keys")[0] == 422


def test_the_answer_says_how_many_rows_can_be_picked_at_once():
    app = FastAPI()
    table_route(app, "/a", ROWS, columns=["order"])
    table_route(app, "/b", ROWS, columns=["order"], pick_all=0)
    assert get(app, "/a?pick=order")[1]["pick_all"] == 10_000
    # Only a table whose rows are picked asks.
    assert "pick_all" not in get(app, "/a")[1]
    assert "pick_all" not in get(app, "/b?pick=order")[1]
    assert get(app, "/b?format=keys&pick=order") == (422, {"detail": "Rows are picked by hand here."})


@pytest.mark.parametrize("data", [pd.DataFrame(ROWS), ROWS])
def test_a_column_is_checked_once_and_refused_every_time(data, monkeypatch):
    checked = []
    for kind in (_Series, _Values):
        twin = kind.twin
        monkeypatch.setattr(kind, "twin", lambda column, twin=twin: (checked.append(column.name), twin(column))[1])
    app = FastAPI()
    table_route(app, "/api/orders", data, columns=["order", "cost"])
    for page in (1, 2, 3):
        assert get(app, f"/api/orders?pick=order&page={page}")[0] == 200
    assert checked == ["order"]
    for _ in range(2):
        assert get(app, "/api/orders?pick=cost") == (422, {"detail": '"cost" can\'t tell the rows apart: more than one row has "9".'})


def test_a_functions_rows_are_checked_each_time():
    rows = [{"order": 1}, {"order": 2}]
    app = FastAPI()
    table_route(app, "/api/orders", lambda: rows, columns=["order"])
    assert get(app, "/api/orders?pick=order")[0] == 200
    rows.append({"order": 2})
    assert get(app, "/api/orders?pick=order")[0] == 422


# ---- A chart ----


def test_a_chart_of_the_same_rows():
    app = FastAPI()
    table_route(app, "/api/orders", ROWS * 2, columns=["customer", "order"], max_size=2)
    status, answer = get(app, "/api/orders?format=chart&x=customer&y=order")
    assert (status, answer["rows"], answer["total"]) == (200, [{"x": "Lin", "y": 6}, {"x": "Zoë", "y": 4}], 3)
    # As a page sends a link's words: names and values coded, then the whole again.
    view = quote(urlencode({"customer": "Zoë,Ada", "search": "a"}), safe="")
    assert get(app, f"/api/orders?format=chart&x=order&view={view}")[1]["rows"] == [{"x": 1, "y": 2}]
    assert get(app, "/api/orders?format=chart&x=cost") == (422, {"detail": 'There is no column called "cost".'})
    assert get(app, "/api/orders?format=chart&x=customer&y=customer")[0] == 422
    assert get(app, "/api/orders?format=chart")[0] == 422


def test_a_chart_for_whoever_is_signed_in():
    def mine(request: Request):
        if "user" not in request.query_params:
            raise HTTPException(401, "Sign in")
        return [row for row in ROWS if row["customer"] == request.query_params["user"]]

    app = FastAPI()
    table_route(app, "/api/mine", mine, columns=["customer", "order"])
    assert get(app, "/api/mine?format=chart&x=customer&user=Ada")[1]["rows"] == [{"x": "Ada", "y": 1}]
    assert get(app, "/api/mine?format=chart&x=customer&user=Zo%C3%AB")[1]["rows"] == [{"x": "Zoë", "y": 1}]
    assert get(app, "/api/mine?format=chart&x=customer&user=nobody")[1]["rows"] == []
    assert get(app, "/api/mine?format=chart&x=customer") == (401, {"detail": "Sign in"})


def test_a_chart_is_remembered(monkeypatch):
    app = FastAPI()
    table_route(app, "/api/orders", ROWS, columns=["customer", "order", "cost"])
    found = count_finds(monkeypatch)
    first = get(app, "/api/orders?format=chart&x=customer&y=order&view=cost%3D9")
    assert (get(app, "/api/orders?format=chart&x=customer&y=order&view=cost%3D9"), len(found)) == (first, 1)
    # A sort or a page of the table changes nothing in a chart.
    assert (get(app, "/api/orders?format=chart&x=customer&y=order&view=cost%3D9%26sort%3Dorder%26page%3D2"), len(found)) == (first, 1)
    for i in range(200):
        assert get(app, f"/api/orders?format=chart&x=customer&y=order&view=cost%3D{i}")[0] == 200
    assert len(found) == 200


def test_charts_asked_for_at_once():
    rows = [{"shop": f"Shop {i % 7}", "day": f"{i % 5}", "cost": i / 100} for i in range(700)]
    for data in (rows, pd.DataFrame(rows)):
        table = _Table(data, "all")
        asks = [{"x": x, "y": y, "view": view} for x in ("shop", "day") for y in ("cost", "") for view in ("", "shop=Shop 1", "day=2", "search=3")]
        alone = [_Table(data, "all").chart(ask, 500) for ask in asks]
        with ThreadPoolExecutor(8) as pool:
            assert list(pool.map(lambda i: table.chart(asks[i % len(asks)], 500) == alone[i % len(asks)], range(320))) == [True] * 320
