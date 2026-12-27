from spidder.testing import click, mock_fetch, render, wait

from app import Shop

NOTEBOOK = {"id": 41, "name": "Dot-grid notebook", "kind": "A5", "price": 2400, "mark": "A5"}
PEN = {"id": 42, "name": "Brass rollerball", "kind": "Pen", "price": 4800, "mark": "Br"}


def details(product: dict, after: dict, stock: int = 5) -> dict:
    return {**product, "stock": stock, "description": f"All about the {product['name']}.",
            "details": [["Size", "Small"]], "next": {"id": after["id"], "name": after["name"]}}


def test_the_list_links_to_each_product():
    mock_fetch("/api/products", json=[NOTEBOOK, PEN])
    screen = render(Shop())
    assert screen.find(role="heading", name="All products").tag == "h1"
    assert screen.find(role="link", name="Brass rollerball, $48.00").attr("href") == "/products/42"
    assert screen.title == "All products · Inkwell Supply"


def test_a_product_page_loads_that_product():
    asked = mock_fetch("/api/products/42", json=details(PEN, NOTEBOOK))
    screen = render(Shop(), url="/products/42")
    assert screen.find(css="h1").text == "Brass rollerball"
    assert screen.has(text="All about the Brass rollerball.")
    assert screen.has(text="In stock")
    assert screen.title == "Brass rollerball · Inkwell Supply"
    assert len(asked.requests) == 1


def test_clicking_a_card_opens_its_page_and_back_returns():
    mock_fetch("/api/products", json=[NOTEBOOK, PEN])
    mock_fetch("/api/products/41", json=details(NOTEBOOK, PEN))
    screen = render(Shop())
    click(screen.find(role="link", name="Dot-grid notebook, $24.00"))
    assert screen.url == "/products/41"
    assert screen.find(css="h1").text == "Dot-grid notebook"
    click(screen.find(role="link", name="All products"))
    assert screen.url == "/"
    assert screen.has(role="link", name="Brass rollerball, $48.00")


def test_next_keeps_the_page_and_fetches_the_next_product():
    mock_fetch("/api/products/41", json=details(NOTEBOOK, PEN))
    mock_fetch("/api/products/42", json=details(PEN, NOTEBOOK, stock=0), delay=0.5)
    screen = render(Shop(), url="/products/41")
    click(screen.find(role="link", name="Next: Brass rollerball"))
    assert screen.url == "/products/42"
    # The notebook stays, dimmed, until the pen arrives.
    assert screen.find(css="h1").text == "Dot-grid notebook"
    wait(0.5)
    assert screen.find(css="h1").text == "Brass rollerball"
    assert screen.has(text="Sold out")


def test_an_unknown_product_says_so():
    mock_fetch("/api/products/7", status=404, json={"detail": "No such product"})
    screen = render(Shop(), url="/products/7")
    assert screen.find(css="h1").text == "We couldn't find that product"
    assert screen.find(role="link", name="See all products").attr("href") == "/"


def test_a_failed_load_offers_to_try_again():
    mock_fetch("/api/products/42", status=503)
    screen = render(Shop(), url="/products/42")
    assert "Couldn't load this product" in screen.find(role="alert").text
    mock_fetch("/api/products/42", json=details(PEN, NOTEBOOK))
    click(screen.find(role="button", name="Try again"))
    assert screen.find(css="h1").text == "Brass rollerball"


def test_an_unknown_address_gets_a_page_that_says_so():
    screen = render(Shop(), url="/basket")
    assert screen.find(css="h1").text == "There's no page here"
    assert screen.title == "Page not found · Inkwell Supply"
