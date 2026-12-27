from spidder.testing import Screen, click, fill, render, submit

from app import Cart, money


def total(screen: Screen) -> str:
    return screen.find(css="[aria-live]").text


def quantity(screen: Screen, name: str):
    return screen.find(role="group", name=f"Quantity of {name}")


def test_money_is_dollars_and_cents():
    assert money(0) == "$0.00"
    assert money(5) == "$0.05"
    assert money(123450) == "$1,234.50"
    assert money(-1495) == "−$14.95"


def test_the_totals_add_up():
    screen = render(Cart())
    assert screen.has(text="4 items")
    assert total(screen) == "$156.45"
    assert screen.has(text="Add $50.50 more for free shipping.")


def test_quantities_change_the_totals():
    screen = render(Cart())
    click(quantity(screen, "Linen notebook").find(role="button", name="One more"))
    assert screen.has(text="5 items")
    assert screen.has(text="$49.00")
    assert total(screen) == "$180.95"


def test_one_is_the_least():
    screen = render(Cart())
    assert quantity(screen, "Linen notebook").find(role="button", name="One fewer").disabled
    click(quantity(screen, "Stoneware mug").find(role="button", name="One fewer"))
    assert quantity(screen, "Stoneware mug").find(role="button", name="One fewer").disabled


def test_a_percent_code_rounds_down_to_whole_cents():
    screen = render(Cart())
    fill(screen.find(label="Discount code"), "welcome10")
    submit(screen.find(label="Discount code"))
    assert screen.has(text="WELCOME10 · 10% off")
    assert screen.has(text="−$14.95")
    assert total(screen) == "$141.50"


def test_free_shipping_code():
    screen = render(Cart())
    fill(screen.find(label="Discount code"), "FREESHIP")
    click(screen.find(role="button", name="Apply"))
    assert screen.has(text="Free")
    assert total(screen) == "$149.50"


def test_a_wrong_code_says_so():
    screen = render(Cart())
    fill(screen.find(label="Discount code"), "SAVE50")
    click(screen.find(role="button", name="Apply"))
    assert screen.has(text="That code isn't valid. Check the spelling, or try WELCOME10.")
    assert total(screen) == "$156.45"


def test_shipping_is_free_from_200_dollars():
    screen = render(Cart())
    click(quantity(screen, "Brass desk lamp").find(role="button", name="One more"))
    assert total(screen) == "$238.50"
    assert not screen.has(text="Add")


def test_removing_everything():
    screen = render(Cart())
    for _ in range(3):
        click(screen.find_all(role="button", name="Remove")[0])
    assert screen.has(text="Your cart is empty.")
    assert total(screen) == "$0.00"
    assert screen.find(role="button", name="Check out").disabled
