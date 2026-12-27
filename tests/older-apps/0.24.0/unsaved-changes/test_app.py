from spidder.testing import Screen, choose, click, fill, press, render, wait

from app import Settings


def bar(screen: Screen):
    return screen.find(role="region", name="Unsaved changes")


def test_no_bar_until_something_changes():
    screen = render(Settings())
    assert not screen.has(role="region", name="Unsaved changes")
    fill(screen.find(label="Workspace name"), "Orbit")
    assert bar(screen).text.startswith("1 unsaved change")


def test_counts_each_field_that_differs():
    screen = render(Settings())
    fill(screen.find(label="Workspace name"), "Orbit")
    choose(screen.find(label="Time zone"), "Asia/Tokyo")
    click(screen.find(role="switch", name="Weekly digest"))
    assert bar(screen).text.startswith("3 unsaved changes")


def test_changing_a_field_back_hides_the_bar():
    screen = render(Settings())
    click(screen.find(role="switch", name="Weekly digest"))
    assert screen.has(role="region", name="Unsaved changes")
    click(screen.find(role="switch", name="Weekly digest"))
    assert not screen.has(role="region", name="Unsaved changes")


def test_discard_goes_back_to_what_was_saved():
    screen = render(Settings())
    fill(screen.find(label="Workspace name"), "Orbit")
    click(screen.find(role="button", name="Discard"))
    assert screen.find(label="Workspace name").value == "Orbit Labs"
    assert screen.find(label="Workspace name").focused
    assert not screen.has(role="region", name="Unsaved changes")


def test_save_keeps_the_changes_and_hides_the_bar():
    screen = render(Settings())
    fill(screen.find(label="Workspace name"), "Orbit")
    click(screen.find(role="button", name="Save changes"))
    assert not screen.has(role="region", name="Unsaved changes")
    assert screen.has(text="Your settings are saved.")
    fill(screen.find(label="Workspace name"), "Orbit Labs")
    assert bar(screen).text.startswith("1 unsaved change")


def test_escape_discards():
    screen = render(Settings())
    fill(screen.find(label="Address"), "orbit")
    press(screen.find(label="Address"), "Escape")
    assert screen.find(label="Address").value == "orbit-labs"


def test_an_empty_name_is_not_saved():
    screen = render(Settings())
    fill(screen.find(label="Workspace name"), "")
    click(screen.find(role="button", name="Save changes"))
    assert screen.has(text="Give the workspace a name.")
    assert screen.has(role="region", name="Unsaved changes")


def test_the_toast_goes_by_itself():
    screen = render(Settings())
    click(screen.find(role="switch", name="Mentions"))
    click(screen.find(role="button", name="Save changes"))
    wait(3.1)
    assert not screen.has(text="Your settings are saved.")
