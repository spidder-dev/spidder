from spidder.testing import Screen, check, choose, click, render

from app import DEFAULTS, Preferences, clean, load_json, save_json


def on(screen: Screen, name: str) -> bool:
    return screen.find(role="switch", name=name).attr("aria-checked") == "true"


def status(screen: Screen) -> str:
    return screen.find(role="status").text


def test_a_first_visit_uses_the_defaults():
    screen = render(Preferences(store="test.first"))
    assert status(screen) == "Using the defaults."
    assert screen.find(label="Start page").value == "Inbox"
    assert screen.has(text="Nothing yet: change a setting.")
    assert screen.find(role="button", name="Reset to defaults").disabled


def test_a_change_is_saved_at_once():
    screen = render(Preferences(store="test.save"))
    choose(screen.find(label="Start page"), "Calendar")
    assert status(screen) == "Start page saved: Calendar."
    assert load_json("test.save")["start_page"] == "Calendar"


def test_every_save_says_what_was_saved_next_to_it():
    screen = render(Preferences(store="test.feedback"))
    assert "Saved" not in screen.text
    check(screen.find(role="radio", name="Dark"))
    assert status(screen) == "Theme saved: Dark."
    # The mark sits by the section that changed: Appearance's heading, then Calendar and mail's.
    assert screen.text.index("Saved") < screen.text.index("Calendar and mail")
    click(screen.find(role="switch", name="Sounds"))
    assert status(screen) == "Sounds saved: on."
    assert screen.text.index("Saved") > screen.text.index("Calendar and mail")
    click(screen.find(role="switch", name="Sounds"))
    assert status(screen) == "Sounds saved: off."


def test_each_kind_of_control_saves_its_value():
    screen = render(Preferences(store="test.kinds"))
    check(screen.find(role="radio", name="Dark"))
    click(screen.find(role="switch", name="Daily summary"))
    saved = load_json("test.kinds")
    assert saved["theme"] == "dark"
    assert saved["daily_summary"] is False
    assert '"theme": "dark"' in screen.text


def test_it_comes_back_on_the_next_visit():
    screen = render(Preferences(store="test.visit"))
    choose(screen.find(label="Week starts on"), "Sunday")
    click(screen.find(role="switch", name="Sounds"))
    screen = render(Preferences(store="test.visit"))
    assert status(screen) == "Restored from your last visit."
    assert screen.find(label="Week starts on").value == "Sunday"
    assert on(screen, "Sounds")
    assert screen.has(text="Week of Sun 20")


def test_stored_values_that_no_longer_make_sense_are_replaced():
    save_json("test.old", {"theme": "sepia", "text_size": 40, "sounds": True, "layout": "grid"})
    screen = render(Preferences(store="test.old"))
    assert on(screen, "Sounds")
    assert screen.has(text="14 px")
    assert screen.find(role="radio", name="Light").checked


def test_anything_that_isnt_settings_gives_the_defaults():
    assert clean(None) == DEFAULTS
    assert clean({"theme": 3, "start_page": "Home"}) == DEFAULTS
    assert clean({"density": "compact"})["density"] == "compact"


def test_reset_forgets_what_was_stored():
    screen = render(Preferences(store="test.reset"))
    choose(screen.find(label="Start page"), "Projects")
    reset = screen.find(role="button", name="Reset to defaults")
    assert not reset.disabled
    click(reset)
    assert status(screen) == "Back to the defaults."
    assert load_json("test.reset") is None
    assert screen.find(label="Start page").value == "Inbox"
    assert screen.has(text="Nothing yet: change a setting.")
