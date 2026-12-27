from spidder.testing import Screen, click, mock_fetch, render, wait

from app import Invoices


def page_of(numbers: list, page: int = 1, pages: int = 3, total: int = 20) -> dict:
    rows = [
        {"number": f"INV-{n}", "customer": f"Customer {n}", "status": "Paid", "issued": "2026-12-04", "amount": n * 100}
        for n in numbers
    ]
    return {"rows": rows, "page": page, "pages": pages, "total": total}


def customers(screen: Screen) -> list:
    return [row.find_all(css="p")[0].text for row in screen.find_all(css="tbody tr")]


def summary(screen: Screen) -> str:
    return screen.find(css="[aria-live]").text


def test_shows_the_first_page_newest_first():
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", json=page_of([1, 2, 3, 4, 5, 6, 7, 8]))
    screen = render(Invoices())
    assert customers(screen)[:2] == ["Customer 1", "Customer 2"]
    assert screen.has(text="$1.00")
    assert screen.has(text="Dec 4, 2026")
    assert summary(screen) == "1–8 of 20 invoices"
    assert screen.find(css="th[aria-sort=descending]").text == "Issued"


def test_a_page_asks_the_server_for_that_page():
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", json=page_of([1, 2]))
    second = mock_fetch("/api/invoices?status=all&sort=-issued&page=2", json=page_of([9, 10], page=2), delay=0.5)
    screen = render(Invoices())
    click(screen.find(role="button", name="Page 2"))
    assert summary(screen) == "Loading…"
    assert customers(screen) == ["Customer 1", "Customer 2"]
    wait(0.5)
    assert len(second.requests) == 1
    assert customers(screen) == ["Customer 9", "Customer 10"]
    assert summary(screen) == "9–16 of 20 invoices"


def test_a_header_sorts_on_the_server_and_back_to_page_one():
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", json=page_of([1, 2]))
    mock_fetch("/api/invoices?status=all&sort=-issued&page=3", json=page_of([17, 18], page=3))
    mock_fetch("/api/invoices?status=all&sort=amount&page=1", json=page_of([5, 6]))
    mock_fetch("/api/invoices?status=all&sort=-amount&page=1", json=page_of([20, 19]))
    screen = render(Invoices())
    click(screen.find(role="button", name="Page 3"))
    click(screen.find(role="button", name="Amount"))
    assert customers(screen) == ["Customer 5", "Customer 6"]
    assert screen.find(css="th[aria-sort=ascending]").text == "Amount"
    click(screen.find(role="button", name="Amount"))
    assert customers(screen) == ["Customer 20", "Customer 19"]
    assert screen.find(css="th[aria-sort=descending]").text == "Amount"


def test_a_filter_with_nothing_in_it_says_so():
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", json=page_of([1, 2]))
    mock_fetch("/api/invoices?status=draft&sort=-issued&page=1", json={"rows": [], "page": 1, "pages": 1, "total": 0})
    screen = render(Invoices())
    click(screen.find(role="tab", name="Draft"))
    assert screen.has(text="No draft invoices.")
    assert summary(screen) == "No invoices"
    assert not screen.has(role="navigation", name="Invoice pages")


def test_a_failed_page_keeps_the_one_before():
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", json=page_of([1, 2]))
    mock_fetch("/api/invoices?status=all&sort=-issued&page=2", status=404)
    screen = render(Invoices())
    click(screen.find(role="button", name="Page 2"))
    assert screen.find(role="alert").text.startswith("Couldn't load page 2 (404 Not Found).")
    assert customers(screen) == ["Customer 1", "Customer 2"]


def test_a_failed_first_load_offers_to_try_again():
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", status=404)
    screen = render(Invoices())
    assert "Couldn't load the invoices" in screen.find(role="alert").text
    mock_fetch("/api/invoices?status=all&sort=-issued&page=1", json=page_of([1, 2]))
    click(screen.find(role="button", name="Try again"))
    assert customers(screen) == ["Customer 1", "Customer 2"]
