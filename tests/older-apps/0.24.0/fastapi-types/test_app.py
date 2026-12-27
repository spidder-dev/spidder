from spidder.testing import click, fill, mock_fetch, render

from api import Product, list_products_url, move_stock_url
from app import StockRoom

PEN: Product = {"id": 2, "name": "Brass rollerball", "shelf": "A3", "in_stock": 6, "reorder_at": 8, "supplier": "Halden Works"}
MUG: Product = {"id": 5, "name": "Ceramic mug", "shelf": "C1", "in_stock": 0, "reorder_at": 6, "supplier": None}
TOTE: Product = {"id": 6, "name": "Linen tote", "shelf": "C2", "in_stock": 21, "reorder_at": 10, "supplier": "Northfold Paper"}


def test_shows_each_product_and_what_is_low():
    mock_fetch(list_products_url(), json=[PEN, MUG, TOTE])
    screen = render(StockRoom())
    rows = screen.find_all(css="li")
    assert [row.find(css="[role=status]").text for row in rows] == ["6", "0", "21"]
    assert "Low" in rows[0].text
    assert "Sold out" in rows[1].text
    assert "Low" not in rows[2].text


def test_a_product_without_a_supplier_says_so():
    mock_fetch(list_products_url(), json=[PEN, MUG, TOTE])
    screen = render(StockRoom())
    assert screen.has(text="Shelf A3 · Halden Works")
    assert screen.has(text="Shelf C1 · No supplier yet")


def test_the_search_and_the_switch_go_to_the_server():
    mock_fetch(list_products_url(), json=[PEN, MUG, TOTE])
    found = mock_fetch(list_products_url(search="mug"), json=[MUG])
    low = mock_fetch(list_products_url(search="mug", low=True), json=[])
    screen = render(StockRoom())
    fill(screen.find(label="Search"), "mug")
    assert len(screen.find_all(css="li")) == 1
    click(screen.find(role="switch", name="Low stock only"))
    assert screen.has(text="Nothing here matches.")
    assert len(found.requests) == 1
    assert len(low.requests) == 1


def test_a_move_is_sent_and_the_list_comes_again():
    listed = mock_fetch(list_products_url(), json=[PEN])
    moved = mock_fetch(move_stock_url(2), method="POST", json={**PEN, "in_stock": 7})
    screen = render(StockRoom())
    click(screen.find(role="button", name="Add one Brass rollerball"))
    assert moved.requests[0].json == {"by": 1}
    assert len(listed.requests) == 2


def test_a_move_the_server_refuses_says_why():
    mock_fetch(list_products_url(), json=[PEN])
    mock_fetch(move_stock_url(2), method="POST", status=409, json={"detail": "Only 0 left on the shelf."})
    screen = render(StockRoom())
    click(screen.find(role="button", name="Take one Brass rollerball"))
    assert screen.find(role="alert").text == "Not saved. 409 Conflict: Only 0 left on the shelf."


def test_a_server_that_is_down_offers_to_try_again():
    mock_fetch(list_products_url(), status=503)
    screen = render(StockRoom())
    assert screen.has(text="Couldn't load the stock")
    mock_fetch(list_products_url(), json=[PEN])
    click(screen.find(role="button", name="Try again"))
    assert screen.has(text="Brass rollerball")
