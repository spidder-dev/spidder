# download() under spidder.testing: mock_fetch answers it, and nothing is
# saved to the disk. Run by tests/browser/testing.html.
from spidder.testing import render, click, mock_fetch, wait
from files import Report


def test_saves_what_a_mock_answers():
    asked = mock_fetch("/files/report%202026.csv", text="name\nAda\n")
    screen = render(Report())
    assert asked.requests == []
    click(screen.find(text="Save"))
    assert screen.find(css=".saved").text == "report 2026.csv"
    assert asked.requests[0].method == "GET"
    assert asked.requests[0].headers["X-Team"] == "sales"


def test_waits_for_a_slow_file():
    mock_fetch("/files/report%202026.csv", text="name\n", delay=2)
    screen = render(Report())
    click(screen.find(text="Save"))
    assert screen.find(text="Save").disabled
    wait(2)
    assert not screen.find(text="Save").disabled
    assert screen.find(css=".saved").text == "report 2026.csv"


def test_says_why_a_file_did_not_come():
    mock_fetch("/files/report%202026.csv", status=403, json={"detail": "Ask an admin."})
    screen = render(Report())
    click(screen.find(text="Save"))
    # By its text, so find waits for it: a browser may read an error a task later.
    assert screen.find(text="403 Forbidden: Ask an admin.")
