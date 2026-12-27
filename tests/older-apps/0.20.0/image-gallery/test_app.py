from spidder.testing import Element, Screen, click, fire, press, render

from app import ImageGallery


def lightbox(screen: Screen) -> Element:
    return screen.find(role="dialog")


def photo(screen: Screen) -> Element:
    return lightbox(screen).find(css="figure img")


def test_shows_every_thumbnail():
    screen = render(ImageGallery())
    thumbs = screen.find_all(css="ul img")
    assert len(thumbs) == 6
    first = thumbs[0]
    assert first.attr("src").endswith("/dusk-small.jpg")
    assert first.attr("loading") == "lazy"
    assert first.attr("width") == "400" and first.attr("height") == "267"
    assert "/dusk.jpg 1200w" in first.attr("srcset")
    assert not screen.has(role="dialog")


def test_a_thumbnail_opens_the_photo():
    screen = render(ImageGallery())
    click(screen.find(role="button", name="Open Ember"))
    box = lightbox(screen)
    assert box.has(text="Ember")
    assert box.has(text="3 / 6")
    big = photo(screen)
    assert big.attr("src").endswith("/ember.jpg")
    assert big.attr("alt").startswith("A gradient from near-black red")
    # A placeholder until it has loaded, then its size.
    assert box.has(text="Loading…")
    fire(big, "load", width=1200, height=800)
    assert box.has(text="1200 × 800")
    assert not box.has(text="Loading…")


def test_previous_and_next_go_round():
    screen = render(ImageGallery())
    click(screen.find(role="button", name="Open Swirl"))
    assert lightbox(screen).has(text="6 / 6")
    click(screen.find(role="button", name="Next"))
    assert lightbox(screen).has(text="Dusk")
    assert lightbox(screen).has(text="1 / 6")
    click(screen.find(role="button", name="Previous"))
    assert lightbox(screen).has(text="Swirl")


def test_the_arrow_keys_step_through():
    screen = render(ImageGallery())
    click(screen.find(role="button", name="Open Dusk"))
    press(lightbox(screen), "ArrowRight")
    assert lightbox(screen).has(text="Lagoon")
    press(lightbox(screen), "ArrowLeft")
    press(lightbox(screen), "ArrowLeft")
    assert lightbox(screen).has(text="Swirl")


def test_each_photo_loads_afresh():
    screen = render(ImageGallery())
    click(screen.find(role="button", name="Open Dusk"))
    fire(photo(screen), "load", width=1200, height=800)
    assert lightbox(screen).has(text="1200 × 800")
    click(screen.find(role="button", name="Next"))
    # The next photo's own placeholder, not the size of the last one.
    assert lightbox(screen).has(text="Loading…")
    assert photo(screen).attr("src").endswith("/lagoon.jpg")


def test_says_when_a_photo_fails():
    screen = render(ImageGallery())
    click(screen.find(role="button", name="Open Tide"))
    fire(photo(screen), "error")
    assert lightbox(screen).find(role="alert").text == "This photo couldn't be loaded."


def test_closes():
    screen = render(ImageGallery())
    click(screen.find(role="button", name="Open Bloom"))
    click(screen.find(role="button", name="Close"))
    assert not screen.has(role="dialog")
    # The keys do nothing with the lightbox closed.
    press(screen.find(role="button", name="Open Bloom"), "ArrowRight")
    assert not screen.has(role="dialog")
