"""The file `spidder api` makes (tests/fixtures/parts/backend.py), in CPython,
against the FastAPI app it was made from (tests/fixtures/backend/main.py).

tests/browser/backend.html checks that the same functions, compiled, give
the same addresses.

    pip install pytest fastapi && python -m pytest tests/python
"""

import asyncio
import importlib.util
import json
import sys
import typing
from pathlib import Path
from urllib.parse import unquote

import pytest

pytest.importorskip("fastapi")
if sys.version_info < (3, 11):
    pytest.skip("typing.NotRequired came with Python 3.11", allow_module_level=True)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
ADDRESSES = json.loads((FIXTURES / "data" / "addresses.json").read_text(encoding="utf-8"))
ORDER = "0b9f0c0e-0000-4000-8000-000000000001"


def load(path):
    spec = importlib.util.spec_from_file_location("api_file_" + path.stem, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


api = load(FIXTURES / "parts" / "backend.py")
app = load(FIXTURES / "backend" / "main.py").app


def ask(address, method="GET", body=None, headers=()):
    """The status and the JSON, straight from the app, as uvicorn asks it."""
    path, _, query = address.partition("?")
    sent = []

    async def receive():
        return {"type": "http.request", "body": json.dumps(body).encode()}

    async def send(message):
        sent.append(message)

    scope = {
        "type": "http", "asgi": {"version": "3.0"}, "http_version": "1.1", "method": method, "scheme": "http",
        "path": unquote(path), "raw_path": path.encode(), "query_string": query.encode(), "root_path": "",
        "headers": [(b"content-type", b"application/json"), *headers], "client": ("127.0.0.1", 1), "server": ("127.0.0.1", 80),
    }
    asyncio.run(app(scope, receive, send))
    answer = b"".join(message.get("body", b"") for message in sent)
    return sent[0]["status"], json.loads(answer) if answer else None


@pytest.mark.parametrize("name, given, address", ADDRESSES)
def test_an_address(name, given, address):
    function = getattr(api, name)
    if address is None:
        with pytest.raises(ValueError, match=r"^\w+ can't be '.*' in an address$"):
            function(**given)
    else:
        assert function(**given) == address


@pytest.mark.parametrize("name", [given["name"] for _, given, address in ADDRESSES if address and "name" in given])
def test_a_value_in_the_path_reaches_the_route_as_it_was(name):
    assert ask(api.order_note_url("7", name)) == (200, {"values": {"order_id": "7", "name": name}})


def test_a_slash_in_a_value_is_refused_because_a_server_takes_it_for_its_own():
    # Encoded, `7/notes/a.txt` in place of an order's id is another route.
    assert ask("/api/orders/7%2Fnotes%2Fa.txt") == (200, {"values": {"order_id": "7", "name": "a"}})
    with pytest.raises(ValueError, match="^order_id can't be '7/notes/a' in an address$"):
        api.order_note_url("7/notes/a", "b")


def test_a_number_that_is_text_is_the_backends_to_refuse():
    status, answer = ask(api.get_products_by_id_url("abc"))
    assert (status, answer["detail"][0]["loc"]) == (422, ["path", "id"])


def test_a_default_is_required_only_in_what_the_backend_sends():
    # FastAPI describes the model twice, each with its own `required`.
    sent, received = (typing.get_type_hints(one, include_extras=True) for one in (api.SettingsInput, api.Settings))
    assert received == {"name": str, "theme": str, "logo": typing.Optional[str]}
    assert sent == {"name": str, "theme": typing.NotRequired[str], "logo": typing.NotRequired[typing.Optional[str]]}
    assert ask(api.save_settings_url(), "PUT", {"name": "a"}) == (200, {"name": "a", "theme": "light", "logo": None})


@pytest.mark.parametrize("q", ["a", "a b", "a&limit=9", "a#b", "é€😀", "a+b", "%41", "=?/\\"])
def test_an_option_reaches_the_route_as_it_was(q):
    status, answer = ask(api.list_products_url(q=q, tags=[q, "b"], from_="2026-01-02", limit=3))
    assert status == 200
    assert answer["values"] == {"q": q, "size": None, "tags": [q, "b"], "from": "2026-01-02", "limit": 3}
    assert ask(api.list_products_url(q=q))[1]["values"]["limit"] == 20


def test_true_and_false_reach_the_route():
    for dry in (True, False):
        assert ask(api.pets_batch_url(dry=dry), "POST", [])[1] == {"values": {"pets": 0, "dry": dry}}


def test_a_body_with_the_files_type():
    line: api.LineInput = {"class": "a", "unit-price": 2.5}
    status, answer = ask(api.add_order_url(), "POST", line, [(b"x-token", b"t")])
    assert (status, answer) == (200, {"class": "a", "unit-price": 2.5, "count": 1, "note": None})
    # What the page left out, the backend sends: so the type it reads has it.
    assert api.Line.__required_keys__ - api.LineInput.__required_keys__ == {"count", "note"}
    money = {"amount": "1.10", "at": "2026-01-02T03:04:05", "day": "2026-01-02", "id": ORDER}
    node: api.NodeInput = {"name": "n", "pair": [1, "b"], "kind": 1, "money": money}
    status, answer = ask(api.update_products_by_id_url(1), "PUT", node)
    assert (status, answer["money"]["amount"]) == (200, "1.10")
    assert answer.keys() == typing.get_type_hints(api.Node).keys()


def test_the_types_say_which_keys_may_be_missing():
    assert api.LineInput.__required_keys__ == {"class", "unit-price"}
    assert api.LineInput.__optional_keys__ == {"count", "note"}
    # A default of `None` too, which FastAPI leaves out of its description.
    assert api.Line.__optional_keys__ == set()
    assert typing.get_type_hints(api.NodeInput)["money"] == typing.Optional[api.MoneyInput]
