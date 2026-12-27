from spidder.testing import click, render, wait

from app import App


def cart_link(screen):
    return screen.find(role="navigation", name="Main").find(css="a[href='/cart']")


def test_the_cart_starts_empty():
    screen = render(App())
    assert cart_link(screen).attr("aria-label") == "Cart, 0 items"
    click(cart_link(screen))
    assert screen.has(text="Your cart is empty")


def test_adding_on_the_shop_updates_the_header():
    screen = render(App())
    click(screen.find(role="button", name="Add", css="li:nth-child(2) button"))
    assert cart_link(screen).attr("aria-label") == "Cart, 1 item"


def test_adding_on_the_shop_says_so():
    screen = render(App())
    click(screen.find(role="button", name="Add", css="li:nth-child(2) button"))
    toast = screen.find(role="status")
    assert toast.has(text="Added to cart")
    assert toast.has(text="Brass pen. 1 in your cart.")


def test_the_next_add_takes_the_toasts_place():
    screen = render(App())
    click(screen.find(role="button", name="Add", css="li:nth-child(2) button"))
    click(screen.find(role="button", name="Add", css="li:nth-child(5) button"))
    assert len(screen.find_all(role="status")) == 1
    assert screen.find(role="status").has(text="Fountain pen ink. 2 in your cart.")


def test_the_toast_goes_by_itself_or_when_closed():
    screen = render(App())
    click(screen.find(role="button", name="Add", css="li:nth-child(1) button"))
    wait(4.5)
    assert not screen.has(role="status")
    click(screen.find(role="button", name="Add", css="li:nth-child(1) button"))
    click(screen.find(role="status").find(role="button", name="Close"))
    assert not screen.has(role="status")


def test_a_product_page_adds_its_quantity():
    screen = render(App(), url="/products/ink")
    click(screen.find(role="button", name="One more"))
    click(screen.find(role="button", name="One more"))
    click(screen.find(role="button", name="Add to cart"))
    assert screen.find(role="status").text == "Added. 3 in your cart. View cart"
    assert cart_link(screen).attr("aria-label") == "Cart, 3 items"


def test_the_cart_outlives_the_pages():
    screen = render(App(), url="/products/brass-pen")
    click(screen.find(role="button", name="Add to cart"))
    click(screen.find(role="link", name="All stationery"))
    click(screen.find(role="link", name="Pencil set"))
    click(screen.find(role="button", name="Add to cart"))
    click(screen.find(role="link", name="View cart"))
    assert screen.url == "/cart"
    assert screen.has(role="link", name="Brass pen")
    assert screen.has(role="link", name="Pencil set")
    assert screen.has(text="$54.00")


def test_adding_the_same_thing_again_adds_to_its_line():
    screen = render(App(), url="/products/desk-pad")
    click(screen.find(role="button", name="Add to cart"))
    click(screen.find(role="button", name="Add to cart"))
    click(cart_link(screen))
    assert len(screen.find_all(role="button", name="Remove Desk pad")) == 1
    assert screen.has(text="$48.00")


def test_changing_and_removing_lines():
    screen = render(App(), url="/products/dot-grid")
    click(screen.find(role="button", name="Add to cart"))
    click(cart_link(screen))
    click(screen.find(role="button", name="One more Dot grid notebook"))
    assert cart_link(screen).attr("aria-label") == "Cart, 2 items"
    click(screen.find(role="button", name="One fewer Dot grid notebook"))
    click(screen.find(role="button", name="One fewer Dot grid notebook"))
    assert screen.has(text="Your cart is empty")
    assert cart_link(screen).attr("aria-label") == "Cart, 0 items"


def test_the_next_product_starts_at_one():
    screen = render(App(), url="/products/ink")
    click(screen.find(role="button", name="One more"))
    click(screen.find(role="button", name="Add to cart"))
    click(screen.find(role="link", name="All stationery"))
    click(screen.find(role="link", name="Brass pen"))
    assert not screen.has(text="Added.", css="[role=status] span")
