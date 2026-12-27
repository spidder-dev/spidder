from spidder.testing import Screen, click, mock_fetch, render, wait

from app import Activity


def page(number: int, pages: int = 3, count: int = 2, total: int = 5) -> dict:
    items = [
        {"id": f"{number}-{n}", "who": "Ada Lovelace", "did": "closed", "what": f"issue {number}.{n}", "when": "Today"}
        for n in range(1, count + 1)
    ]
    return {"items": items, "page": number, "pages": pages, "size": 2, "total": total}


def events(screen: Screen) -> list:
    """What each event on show is about: the placeholders while a page loads don't count."""
    return [item.find_all(css="p")[0].text.split(" closed ")[1] for item in screen.find_all(css="ul:not([aria-hidden]) > li")]


def test_shows_the_first_page():
    mock_fetch("/api/activity?page=1", json=page(1))
    screen = render(Activity())
    assert events(screen) == ["issue 1.1", "issue 1.2"]
    assert screen.has(text="Showing 2 of 5")
    assert screen.has(role="button", name="Load more")


def test_load_more_adds_the_next_page_below():
    first = mock_fetch("/api/activity?page=1", json=page(1))
    mock_fetch("/api/activity?page=2", json=page(2), delay=0.5)
    screen = render(Activity())
    click(screen.find(role="button", name="Load more"))
    # The first page stays while the second loads, and isn't fetched again.
    assert events(screen) == ["issue 1.1", "issue 1.2"]
    wait(0.5)
    assert events(screen) == ["issue 1.1", "issue 1.2", "issue 2.1", "issue 2.2"]
    assert len(first.requests) == 1
    assert screen.has(text="Showing 4 of 5")


def test_focus_moves_to_the_new_page():
    mock_fetch("/api/activity?page=1", json=page(1))
    mock_fetch("/api/activity?page=2", json=page(2))
    screen = render(Activity())
    click(screen.find(role="button", name="Load more"))
    assert screen.find_all(css="[tabindex='-1']")[1].focused


def test_the_button_goes_at_the_end():
    mock_fetch("/api/activity?page=1", json=page(1, pages=2, total=3))
    mock_fetch("/api/activity?page=2", json=page(2, pages=2, count=1, total=3))
    screen = render(Activity())
    click(screen.find(role="button", name="Load more"))
    assert events(screen) == ["issue 1.1", "issue 1.2", "issue 2.1"]
    assert not screen.has(role="button", name="Load more")
    assert screen.has(text="That's everything since the workspace was made.")
    assert screen.has(text="Showing 3 of 3")


def test_a_failed_page_keeps_the_ones_above_and_tries_again():
    mock_fetch("/api/activity?page=1", json=page(1))
    mock_fetch("/api/activity?page=2", status=503)
    screen = render(Activity())
    click(screen.find(role="button", name="Load more"))
    assert screen.find(role="alert").text == "Couldn't load more (503 Service Unavailable)."
    assert events(screen) == ["issue 1.1", "issue 1.2"]
    mock_fetch("/api/activity?page=2", json=page(2))
    click(screen.find(role="button", name="Try again"))
    assert events(screen)[2:] == ["issue 2.1", "issue 2.2"]


def test_a_failed_first_page_says_so():
    mock_fetch("/api/activity?page=1", status=500)
    screen = render(Activity())
    assert screen.find(role="alert").text == "Couldn't load the activity (500 Internal Server Error)."
