from spidder.testing import Screen, click, mock_fetch, pick, render

from app import Settings

ADA = {"name": "Ada Lovelace", "email": "ada@orbit.dev", "picture": None}


def pictures(screen: Screen) -> list:
    """Every place the picture shows, by its src."""
    return [image.attr("src") for image in screen.find_all(css="img.rounded-full")]


def test_shows_initials_until_there_is_a_picture():
    mock_fetch("/api/me", json=ADA)
    screen = render(Settings())
    assert pictures(screen) == []
    assert screen.find_all(text="AL")[0].tag == "span"
    assert not screen.has(role="button", name="Save picture")


def test_a_picked_picture_shows_before_it_is_saved():
    mock_fetch("/api/me", json=ADA)
    screen = render(Settings())
    pick(screen.find(label="New picture"), "me.png")
    assert screen.has(text="Preview")
    # Only the preview: the top bar and the comments wait for the server.
    assert len(pictures(screen)) == 1
    assert screen.has(role="button", name="Save picture")


def test_saving_uploads_it_and_shows_it_everywhere():
    mock_fetch("/api/me", json=ADA)
    sent = mock_fetch("/api/me/picture", method="POST", json={"picture": "/api/pictures/2"})
    screen = render(Settings())
    pick(screen.find(label="New picture"), "me.png")
    mock_fetch("/api/me", json={**ADA, "picture": "/api/pictures/2"})
    click(screen.find(role="button", name="Save picture"))
    assert sent.requests[0].files == ["me.png"]
    # The top bar, the settings card and both comments.
    assert pictures(screen) == ["/api/pictures/2"] * 4
    assert screen.find(role="status").has(text="Picture saved")
    assert screen.has(text="Current")
    assert screen.has(role="button", name="Remove picture")


def test_the_server_turning_it_down_says_why():
    mock_fetch("/api/me", json=ADA)
    mock_fetch("/api/me/picture", method="POST", status=415, json={"detail": "That file isn't a picture"})
    screen = render(Settings())
    pick(screen.find(label="New picture"), "me.png")
    click(screen.find(role="button", name="Save picture"))
    assert screen.has(text="That file isn't a PNG, JPG or WebP picture.")
    assert screen.has(role="button", name="Save picture")
    assert not screen.has(text="Picture saved")


def test_the_wrong_type_is_turned_away_before_it_goes():
    mock_fetch("/api/me", json=ADA)
    screen = render(Settings())
    pick(screen.find(label="New picture"), "notes.pdf")
    assert not screen.has(role="button", name="Save picture")
    assert pictures(screen) == []


def test_cancel_puts_the_current_picture_back():
    mock_fetch("/api/me", json={**ADA, "picture": "/api/pictures/1"})
    screen = render(Settings())
    pick(screen.find(label="New picture"), "me.png")
    click(screen.find(role="button", name="Cancel"))
    assert pictures(screen) == ["/api/pictures/1"] * 4
    assert screen.has(text="Current")


def test_removing_goes_back_to_initials():
    mock_fetch("/api/me", json={**ADA, "picture": "/api/pictures/1"})
    gone = mock_fetch("/api/me/picture", method="DELETE", status=204)
    screen = render(Settings())
    mock_fetch("/api/me", json=ADA)
    click(screen.find(role="button", name="Remove picture"))
    assert len(gone.requests) == 1
    assert pictures(screen) == []


def test_a_profile_that_fails_to_load_can_be_tried_again():
    mock_fetch("/api/me", status=503)
    screen = render(Settings())
    assert screen.has(role="alert")
    assert screen.has(text="Couldn't load your profile (503 Service Unavailable).")
    mock_fetch("/api/me", json=ADA)
    click(screen.find(role="button", name="Try again"))
    assert not screen.has(role="alert")
    assert screen.has(text="Ada Lovelace")
