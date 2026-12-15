"""Tests that must fail, each with its own message and line:
tests/browser/testing.html checks each one."""

from spidder.testing import render, click, fill
from widgets import Counter, Todos, Broken


def expect_left(screen, n):
    assert screen.find(css=".left").text == f"{n} left"


def test_compares():
    screen = render(Counter(start=2))
    assert screen.find(role="status").text == "3"


def test_asserts_a_value():
    screen = render(Counter())
    assert screen.has(text="Nothing like this")


def test_says_why():
    assert 1 + 1 == 3, "arithmetic"


def test_finds_nothing():
    screen = render(Counter())
    screen.find(text="Add")


def test_finds_nothing_by_role():
    screen = render(Counter())
    screen.find(role="button", name="Add")


def test_finds_too_many():
    screen = render(Counter())
    screen.find(role="button")


def test_clicks_a_disabled_button():
    screen = render(Counter())
    click(screen.find(text="-"))


def test_fills_a_button():
    screen = render(Todos())
    fill(screen.find(text="Add"), "x")


def test_reports_an_app_error():
    screen = render(Broken())
    click(screen.find(role="button"))


def test_raises():
    raise ValueError("on purpose")


def test_reads_an_unknown_attribute():
    screen = render(Counter())
    assert screen.find(role="status").colour == "red"


def test_fails_in_a_helper():
    screen = render(Todos(start=["Milk"]))
    expect_left(screen, 5)
