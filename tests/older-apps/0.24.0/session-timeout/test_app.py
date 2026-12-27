from spidder.testing import click, press, render, wait

from app import App


def test_warns_a_minute_before():
    screen = render(App())
    wait(29)
    assert not screen.has(role="dialog")
    wait(1)
    dialog = screen.find(role="dialog")
    assert dialog.has(text="Still there?")
    assert dialog.has(text="For your security, you'll be signed out in 1:00.")


def test_the_warning_counts_down():
    screen = render(App())
    wait(45)
    assert screen.find(role="dialog").has(text="For your security, you'll be signed out in 0:45.")


def test_signs_out_when_the_time_is_up():
    screen = render(App())
    wait(90)
    assert not screen.has(role="dialog")
    assert screen.has(text="You've been signed out")


def test_stay_signed_in_starts_again():
    screen = render(App())
    wait(40)
    click(screen.find(role="button", name="Stay signed in"))
    assert not screen.has(role="dialog")
    wait(80)
    assert screen.has(text="Payroll")
    wait(10)
    assert screen.has(text="You've been signed out")


def test_activity_keeps_you_signed_in():
    screen = render(App())
    wait(25)
    click(screen.find_all(role="button", name="Approve")[0])
    wait(25)
    assert not screen.has(role="dialog")
    assert screen.has(text="Approved")


def test_once_warned_only_an_answer_counts():
    screen = render(App())
    wait(35)
    press(screen.find(role="dialog"), "Tab")
    wait(55)
    assert screen.has(text="You've been signed out")


def test_signing_out_by_hand_says_so():
    screen = render(App())
    click(screen.find(role="button", name="Sign out"))
    assert screen.has(text="Signed out")
    assert not screen.has(text="You've been signed out")


def test_signing_in_again_gives_a_fresh_session():
    screen = render(App())
    wait(90)
    click(screen.find(role="button", name="Sign in again"))
    wait(29)
    assert not screen.has(role="dialog")
    assert screen.has(text="Payroll")
