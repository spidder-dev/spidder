from spidder.testing import Screen, click, render

from app import Appearance


def toggle(screen: Screen):
    return screen.find(role="button", name="Dark theme")


def test_starts_light():
    screen = render(Appearance())
    assert screen.find(role="radio", name="Light").checked
    assert not screen.find(role="radio", name="Dark").checked
    assert toggle(screen).attr("aria-pressed") == "false"
    assert screen.find(role="status").text == "Showing the light theme."


def test_picking_dark_turns_the_page_dark_and_presses_the_button():
    screen = render(Appearance())
    click(screen.find(role="radio", name="Dark"))
    assert screen.find(role="radio", name="Dark").checked
    assert toggle(screen).attr("aria-pressed") == "true"
    assert screen.find(role="status").text == "Showing the dark theme."


def test_the_button_moves_the_picture_picked():
    screen = render(Appearance())
    click(toggle(screen))
    assert screen.find(role="radio", name="Dark").checked
    click(toggle(screen))
    assert screen.find(role="radio", name="Light").checked


def test_a_dark_page_starts_on_dark():
    screen = render(Appearance(), theme="dark")
    assert screen.find(role="radio", name="Dark").checked
    assert screen.find(role="status").text == "Showing the dark theme."
