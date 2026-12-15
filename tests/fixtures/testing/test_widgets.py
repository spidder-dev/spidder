"""Tests that must pass: tests/browser/testing.html runs them."""

from spidder.testing import render, click, fill, choose, check, press, submit, Screen, Element
from widgets import Counter, Visits, Todos, Settings, Later


def money(cents):
    return f"${cents / 100:.2f}"


# Helpers that act on the page wait too, so a test can share its steps.
def plus(screen: Screen) -> Element:
    return screen.find(role="button", name="+")


def add(screen, text):
    fill(screen.find(label="New todo"), text)
    submit(screen.find(text="Add"))


def add_all(screen, texts):
    for text in texts:
        add(screen, text)


def names(screen):
    return [item.text for item in screen.find_all(role="listitem")]


def expect_left(screen, n):
    assert screen.find(css=".left").text == f"{n} left"


def test_counts_up():
    screen = render(Counter(start=1))
    click(screen.find(text="+"))
    click(screen.find(role="button", name="+"))
    assert screen.find(role="status").text == "3"


def test_reads_what_the_page_shows():
    screen = render(Counter())
    minus = screen.find(text="-")
    assert minus.disabled
    assert minus.tag == "button"
    assert not screen.find(text="+").disabled
    assert screen.has(text="+") and not screen.has(text="Nothing like this")
    assert len(screen.find_all(role="button")) == 2
    assert screen.find(text="0") == screen.find(role="status")
    assert screen.find(text="+") != minus


def test_shared_state_starts_fresh():
    screen = render(Visits())
    click(screen.find(role="button"))
    click(screen.find(role="button"))
    assert screen.find(role="button").text == "Visits: 2"


def test_shared_state_starts_fresh_again():
    screen = render(Visits())
    assert screen.find(role="button").text == "Visits: 0"


def test_fills_and_sends_a_form():
    screen = render(Todos(start=["Milk"]))
    fill(screen.find(label="New todo"), "Eggs")
    press(screen.find(label="New todo"), "Enter")
    fill(screen.find(role="textbox"), "Tea")
    submit(screen.find(text="Add"))
    items = screen.find_all(role="listitem")
    assert [item.find(css="button").attr("aria-label") for item in items] == ["Remove Milk", "Remove Eggs", "Remove Tea"]
    assert screen.find(css=".left").text == "3 left"
    assert screen.find(label="New todo").value == ""


def test_finds_inside_an_element():
    screen = render(Todos(start=["Milk", "Eggs"]))
    eggs = screen.find(text="Eggs")
    assert eggs.tag == "li"
    click(eggs.find(role="button"))
    assert not screen.has(text="Eggs")
    assert screen.find(role="list").text == "Milk×"


def test_chooses_and_checks():
    screen = render(Settings())
    choose(screen.find(label="Size"), "Large")
    check(screen.find(label="Send news"))
    assert screen.find(css=".summary").text == "size=l news=True"
    check(screen.find(label="Send news"), False)
    choose(screen.find(label="Size"), "s")
    assert screen.find(css=".summary").text == "size=s news=False"
    assert screen.find(label="Send news").checked == False
    assert screen.find(text="Help").classes == ["help", "small"]
    assert screen.find(text="Help").attr("title") == "help"
    assert screen.find(text="Help").attr("lang") is None


def test_waits_for_what_comes_later():
    screen = render(Later())
    assert screen.find(text="Saved").tag == "p"


def test_plain_python():
    total = 0
    for cents in [150, 250]:
        total += cents
    assert money(total) == "$4.00"
    assert {"a": [1, 2]} == {"a": [1, 2]}
    assert 3 in [1, 2, 3]


def test_shares_steps_in_helpers():
    screen = render(Todos(start=[]))
    add_all(screen, ["Milk", "Eggs"])
    expect_left(screen, 2)
    assert names(screen) == ["Milk×", "Eggs×"]
    assert [money(cents) for cents in [5, 10]] == ["$0.05", "$0.10"]
    click(plus(render(Counter())))
