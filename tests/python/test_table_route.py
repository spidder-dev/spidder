"""spidder.server's table_route, in a FastAPI app, asked as a server would
ask it. Run in CPython with pytest.

    pip install pandas pytest fastapi && python -m pytest tests/python
"""

import asyncio
import json
import sys
import threading
from pathlib import Path
from urllib.parse import quote

import pandas as pd
import pytest

pytest.importorskip("fastapi")
from fastapi import APIRouter, Depends, FastAPI, HTTPException, Request  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))

from spidder.server import table_route  # noqa: E402

ROWS = [{"order": i, "customer": name, "cost": 9} for i, name in enumerate(["Ada", "Zoë", "Lin"], 1)]


def get(app, address, headers=()):
    """The status and the JSON (or text) of a GET, straight from the app."""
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
    body = b"".join(message.get("body", b"") for message in sent)
    try:
        return sent[0]["status"], json.loads(body)
    except ValueError:
        return sent[0]["status"], body.decode()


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
