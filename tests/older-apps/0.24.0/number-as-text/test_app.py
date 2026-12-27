from spidder.testing import click, render

from app import App


def test_a_number_in_a_text_prop_is_shown():
    screen = render(App())
    assert len(screen.find_all(text="3")) == 2
    click(screen.find(text="Add"))
    assert len(screen.find_all(text="4")) == 2


def test_a_date_in_a_text_prop_is_shown():
    screen = render(App())
    assert screen.find(css="#named").text == "2027-01-05"
