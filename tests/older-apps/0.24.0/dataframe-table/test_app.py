from spidder.testing import click, fill, mock_fetch, render, wait

from app import Orders

COLUMNS = [
    {"key": "order", "label": "Order", "type": "number"},
    {"key": "placed", "label": "Placed", "type": "date"},
    {"key": "customer", "label": "Customer", "type": "text"},
    {"key": "status", "label": "Status", "type": "text"},
    {"key": "total", "label": "Total", "type": "number"},
]
ADA = {"order": 1001, "placed": "2026-01-01", "customer": "Ada Lovelace", "status": "Paid", "total": 9.5}
ALAN = {"order": 1007, "placed": "2026-08-11", "customer": "Alan Turing", "status": None, "total": 1484.64}


def page_of(rows: list, total: int = 1240) -> dict:
    """One page, as table_route answers with it."""
    return {"rows": rows, "total": total, "page": 1, "size": 8, "columns": COLUMNS, "download": 100000}


def test_shows_a_page_of_orders():
    orders = mock_fetch("/api/orders", json=page_of([ADA, ALAN]))
    screen = render(Orders())
    assert screen.has(text="Ada Lovelace")
    assert screen.has(text="1 Jan 2026")
    assert screen.has(text="$1,484.64")
    assert screen.has(text="–")  # Alan's order has no status
    assert "size=8" in orders.requests[0].url


def test_a_click_on_total_sorts_on_the_server():
    mock_fetch("/api/orders", json=page_of([ADA, ALAN]))
    screen = render(Orders())
    largest = mock_fetch("/api/orders", json=page_of([ALAN, ADA]))
    click(screen.find(role="button", name="Total"))
    click(screen.find(role="button", name="Total"))
    assert "sort=total&dir=desc" in largest.requests[-1].url
    assert "Alan Turing" in screen.find_all(css="tbody tr")[0].text


def test_a_search_asks_once_the_typing_stops():
    mock_fetch("/api/orders", json=page_of([ADA, ALAN]))
    screen = render(Orders())
    found = mock_fetch("/api/orders", json=page_of([ADA], total=1))
    fill(screen.find(role="searchbox"), "ada")
    assert found.requests == []
    wait(0.25)
    assert len(found.requests) == 1
    assert "search=ada" in found.requests[0].url
    assert not screen.has(text="Alan Turing")


def test_view_opens_that_order():
    mock_fetch("/api/orders", json=page_of([ADA, ALAN]))
    screen = render(Orders())
    click(screen.find_all(role="button", name="View")[1])
    dialog = screen.find(role="dialog", name="Order 1007")
    assert "Alan Turing" in dialog.text
    click(dialog.find(role="button", name="Close"))
    assert not screen.has(role="dialog")


def test_a_server_that_is_down_can_be_tried_again():
    mock_fetch("/api/orders", status=503)
    screen = render(Orders())
    assert screen.has(role="alert")
    mock_fetch("/api/orders", json=page_of([ADA]))
    click(screen.find(role="button", name="Try again"))
    assert screen.has(text="Ada Lovelace")
