from spidder.testing import choose, click, render

from app import CITIES, ShipTo


def offers(select, cities):
    """Whether the select offers exactly these cities, after its "Choose a city". A select's text is its options' text."""
    return select.text == "Choose a city" + "".join(cities)


def test_the_city_waits_for_a_country():
    screen = render(ShipTo())
    city = screen.find(label="City")
    assert city.disabled
    assert offers(city, [])
    choose(screen.find(label="Country"), "Japan")
    assert not city.disabled
    assert offers(city, ["Kyoto", "Osaka", "Tokyo"])


def test_the_cities_follow_the_country():
    screen = render(ShipTo())
    choose(screen.find(label="Country"), "Germany")
    assert offers(screen.find(label="City"), [place["name"] for place in CITIES["Germany"]])
    choose(screen.find(label="Country"), "Belgium")
    assert offers(screen.find(label="City"), ["Antwerp", "Brussels", "Ghent"])


def test_another_country_empties_the_city():
    screen = render(ShipTo())
    choose(screen.find(label="Country"), "France")
    choose(screen.find(label="City"), "Lyon")
    assert screen.has(text="Lyon, France")
    choose(screen.find(label="Country"), "Japan")
    assert screen.find(label="City").value == ""
    assert not screen.has(text="Lyon, France")
    assert screen.has(text="3 cities in Japan. Pick one to see when it arrives.")


def test_a_city_shows_when_it_arrives_and_the_total():
    screen = render(ShipTo())
    choose(screen.find(label="Country"), "France")
    choose(screen.find(label="City"), "Marseille")
    assert screen.has(text="Arrives in 2 to 3 working days")
    assert screen.has(text="€56.40")


def test_continuing_too_early_says_what_is_missing():
    screen = render(ShipTo())
    click(screen.find(role="button", name="Continue to payment"))
    assert screen.has(text="Choose a country.")
    assert screen.find(label="Country").focused
    choose(screen.find(label="Country"), "France")
    click(screen.find(role="button", name="Continue to payment"))
    assert screen.has(text="Choose a city.")
    assert screen.find(label="City").focused


def test_continuing_with_both_picked():
    screen = render(ShipTo())
    choose(screen.find(label="Country"), "United States")
    choose(screen.find(label="City"), "New York")
    click(screen.find(role="button", name="Continue to payment"))
    assert screen.find(role="status").text == "Shipping to New York, United States."
