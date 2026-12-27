from spidder.testing import Screen, click, mock_fetch, render, wait

from app import Orders

ORDERS = [
    {"id": 2, "customer": "Grace Hopper", "total": 4850, "status": "Pending", "placed": "Today"},
    {"id": 1, "customer": "Ada Lovelace", "total": 129000, "status": "Paid", "placed": "Yesterday"},
]


def status(screen: Screen) -> str:
    return screen.find(css="[aria-live]").text


def test_shows_placeholders_then_the_orders():
    mock_fetch("/api/orders", json=ORDERS, delay=0.2)
    screen = render(Orders())
    assert status(screen) == "Loading orders…"
    wait(0.2)
    assert screen.find(text="Grace Hopper").tag == "p"
    assert screen.has(text="$1,290.00")
    assert status(screen) == "2 orders"


def test_a_failed_load_offers_to_try_again():
    mock_fetch("/api/orders", status=404)
    screen = render(Orders())
    assert "Couldn't load the orders" in screen.find(role="alert").text
    mock_fetch("/api/orders", json=ORDERS)
    click(screen.find(role="button", name="Try again"))
    assert screen.has(text="Ada Lovelace")


def test_a_failed_refresh_keeps_the_list():
    mock_fetch("/api/orders", json=ORDERS)
    screen = render(Orders())
    assert screen.has(text="Ada Lovelace")
    mock_fetch("/api/orders", status=404)
    click(screen.find(role="button", name="Refresh"))
    assert status(screen) == "Couldn't refresh (404 Not Found). Showing the list from before."
    assert screen.has(text="Ada Lovelace")


def test_an_empty_list_says_so():
    mock_fetch("/api/orders", json=[])
    screen = render(Orders())
    assert screen.has(text="No orders yet.")


def test_a_busy_server_is_tried_three_times():
    busy = mock_fetch("/api/orders", status=503)
    screen = render(Orders())
    wait(2)
    assert len(busy.requests) == 3
    assert "503 Service Unavailable" in screen.find(role="alert").text
