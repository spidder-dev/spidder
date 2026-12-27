from spidder.testing import Screen, click, render, wait

from app import ApiKeys, masked


def copy_button(screen: Screen, n: int):
    return screen.find_all(role="listitem")[n].find(role="button")


def test_a_key_shows_its_kind_and_last_four():
    assert masked("orb_live_51Hc8RtLq2xZ9wVb3fA0kE7m") == "orb_live_" + "•" * 12 + "kE7m"
    assert masked("orb_hook_8sJ2kQ0mVb7nX4cP1tL9yR3") == "orb_hook_" + "•" * 12 + "9yR3"


def test_copy_says_copied_then_goes_back_after_two_seconds():
    screen = render(ApiKeys(clipboard="allow"))
    click(copy_button(screen, 0))
    assert copy_button(screen, 0).text == "Copied!"
    assert screen.find(role="status").text == "Copied the Production key."
    wait(1.9)
    assert copy_button(screen, 0).text == "Copied!"
    wait(0.2)
    assert copy_button(screen, 0).text == "Copy"
    assert screen.find(role="status").text == ""


def test_copying_again_starts_the_two_seconds_over():
    screen = render(ApiKeys(clipboard="allow"))
    click(copy_button(screen, 0))
    wait(1.5)
    click(copy_button(screen, 0))
    wait(1.5)
    assert copy_button(screen, 0).text == "Copied!"
    wait(0.6)
    assert copy_button(screen, 0).text == "Copy"


def test_only_the_last_key_copied_says_so():
    screen = render(ApiKeys(clipboard="allow"))
    click(copy_button(screen, 0))
    click(copy_button(screen, 2))
    assert copy_button(screen, 0).text == "Copy"
    assert copy_button(screen, 2).text == "Copied!"
    assert screen.find(role="status").text == "Copied the Webhook signing secret key."


def test_a_refusal_shows_the_whole_key_to_copy_by_hand():
    screen = render(ApiKeys(clipboard="refuse"))
    click(copy_button(screen, 1))
    assert copy_button(screen, 1).text == "Copy"
    assert screen.has(text="Your browser didn't let the page copy")
    assert screen.find(label="Testing key").value == "orb_test_4eC39HqLyjWDarjtT1zdp7dc"


def test_the_key_itself_is_never_on_the_page_until_it_is_needed():
    screen = render(ApiKeys(clipboard="allow"))
    assert "orb_live_51Hc8RtLq2xZ9wVb3fA0kE7m" not in screen.text
    assert "orb_live_••••••••••••kE7m" in screen.text
