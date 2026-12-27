from spidder.testing import Screen, click, mock_fetch, render, wait

from app import Status

OK = {"services": [{"name": "API", "latency": 80, "status": "Operational"}, {"name": "Search", "latency": 95, "status": "Operational"}]}
SLOW = {"services": [{"name": "API", "latency": 80, "status": "Operational"}, {"name": "Search", "latency": 2400, "status": "Degraded"}]}


def note(screen: Screen) -> str:
    return screen.find(css="footer p").text


def test_loads_and_says_when():
    mock_fetch("/api/status", json=OK)
    screen = render(Status())
    assert screen.has(text="All systems operational")
    assert note(screen) == "Updated just now · Next in 30s"
    wait(12)
    assert note(screen) == "Updated 12s ago · Next in 18s"


def test_loads_again_every_30_seconds():
    loads = mock_fetch("/api/status", json=OK)
    screen = render(Status())
    assert screen.has(text="API")
    mock_fetch("/api/status", json=SLOW)
    wait(30)
    assert screen.has(text="1 service affected")
    assert note(screen) == "Updated just now · Next in 30s"
    assert len(loads.requests) == 1


def test_pause_stops_the_loads_but_not_the_clock():
    loads = mock_fetch("/api/status", json=OK)
    screen = render(Status())
    click(screen.find(role="button", name="Pause"))
    wait(90)
    assert len(loads.requests) == 1
    assert note(screen) == "Updated 1 min ago · Paused"
    click(screen.find(role="button", name="Resume"))
    wait(1)
    assert len(loads.requests) == 2


def test_refresh_by_hand_starts_the_count_again():
    loads = mock_fetch("/api/status", json=OK)
    screen = render(Status())
    wait(20)
    click(screen.find(role="button", name="Refresh"))
    assert len(loads.requests) == 2
    wait(29)
    assert len(loads.requests) == 2
    wait(1)
    assert len(loads.requests) == 3


def test_a_failed_refresh_keeps_the_list():
    mock_fetch("/api/status", json=OK)
    screen = render(Status())
    assert screen.has(text="Search")
    mock_fetch("/api/status", status=503)
    wait(30)
    assert note(screen) == "Couldn't refresh (503 Service Unavailable) · Trying again in 30s"
    assert screen.has(text="Search")


def test_a_failed_first_load_says_so():
    mock_fetch("/api/status", status=500)
    screen = render(Status())
    assert screen.find(role="alert").text == "Couldn't load the status (500 Internal Server Error)."
