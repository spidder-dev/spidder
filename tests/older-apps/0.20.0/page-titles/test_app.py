from spidder.testing import click, render

from app import App


def test_the_inbox_names_the_tab_with_its_count():
    screen = render(App())
    assert screen.title == "(2) Inbox · Relay"


def test_a_message_names_the_tab_with_its_subject():
    screen = render(App(), url="/messages/m4")
    assert screen.title == "Numbers for the board deck · Relay"


def test_reading_a_message_counts_down_the_title():
    screen = render(App())
    click(screen.find(role="link", name="Grace Hopper: Launch review moved to Thursday, unread"))
    assert screen.title == "Launch review moved to Thursday · Relay"
    click(screen.find(role="link", name="Inbox, 1 unread"))
    assert screen.title == "(1) Inbox · Relay"
    assert screen.has(text="1 unread")


def test_the_first_page_leaves_the_focus_alone():
    screen = render(App())
    assert not screen.find(role="heading", name="Inbox").focused


def test_a_new_page_takes_the_focus_on_its_heading():
    screen = render(App())
    click(screen.find(role="link", name="Sent"))
    assert screen.title == "Sent · Relay"
    assert screen.find(role="heading", name="Sent").focused


def test_back_and_forward_move_it_too():
    screen = render(App(), url="/starred")
    click(screen.find(role="link", name="Katherine Johnson: Numbers for the board deck"))
    assert screen.find(role="heading", name="Numbers for the board deck").focused
    click(screen.find(role="link", name="Inbox", css="main a"))
    assert screen.url == "/"
    assert screen.find(role="heading", name="Inbox").focused


def test_an_unknown_address_says_so_in_the_tab():
    screen = render(App(), url="/drafts")
    assert screen.title == "Not found · Relay"
    assert screen.has(role="heading", name="Page not found")
