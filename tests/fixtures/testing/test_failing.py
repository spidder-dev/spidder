"""Tests that must fail, each with its own message and line:
tests/browser/testing.html checks each one."""

from spidder.testing import render, click, fill, pick, fire, scroll, mock_fetch, calls, wait
from widgets import Counter, Todos, Broken, RemoteTodos, Pages, Search, NameForm, Ticker, Player, Scroller, ClassScroller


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


def test_fetches_what_no_mock_answers():
    mock_fetch("/api/todos", method="POST", json={})
    render(RemoteTodos())


def test_mocks_a_status_that_is_not_one():
    mock_fetch("/api/todos", status=99)


def test_mocks_pieces_of_two_kinds():
    mock_fetch("/api/chat", pieces=["Hel", {"done": 1}])


def test_cuts_off_what_has_no_pieces():
    mock_fetch("/api/chat", text="Hello", cut_off=True)


def test_renders_at_what_is_not_a_path():
    render(Pages(), url="users/ada")


def test_picks_for_a_button():
    screen = render(Counter())
    pick(screen.find(text="+"), "a.png")


def test_finds_a_label_that_is_not_there():
    screen = render(Todos())
    screen.find(label="Todo")


def test_finds_a_placeholder_by_label():
    screen = render(Search())
    screen.find(label="Search")


def test_waits_less_than_no_time():
    render(Counter())
    wait(-1)


def test_reads_what_calls_does_not_have():
    saved = calls()
    render(NameForm(on_save=saved, on_cancel=saved))
    assert saved.count == 0


def test_waits_through_too_many_timers():
    render(Ticker())
    wait(20000)


def test_fires_on_a_button():
    screen = render(Counter())
    fire(screen.find(text="+"), "ended")


def test_fires_a_handler_name():
    screen = render(Player(src="/talk.mp4"))
    fire(screen.find(css="video"), "on_ended")


def test_fires_a_size_on_a_video():
    screen = render(Player(src="/talk.mp4"))
    fire(screen.find(css="video"), "loadedmetadata", width=640)


def test_reads_paused_on_a_button():
    screen = render(Counter())
    assert screen.find(text="+").paused


def test_scrolls_what_has_nothing_to_scroll():
    screen = render(Counter())
    scroll(screen.find(text="+"), 100)


def test_scrolls_a_box_that_shows_its_overflow():
    screen = render(ClassScroller())
    scroll(screen.find(css=".tall"), 100)


def test_scrolls_up_past_the_top():
    screen = render(Scroller())
    scroll(screen.find(css=".box"), -5)


def test_renders_in_a_theme_that_is_not_one():
    render(Counter(), theme="blue")
