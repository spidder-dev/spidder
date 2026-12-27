from spidder.testing import click, fill, render

from app import App


def go_to(screen, number):
    fill(screen.find(label="Go to order"), number)
    click(screen.find(role="button", name="Open"))


def test_the_orders_open_as_usual():
    screen = render(App())
    click(screen.find(role="link", name="Order #1046, Katherine Johnson, Shipped"))
    assert screen.url == "/orders/1046"
    assert screen.has(role="heading", name="Order #1046")
    assert screen.has(text="$258.00")


def test_a_damaged_order_gets_the_error_page():
    screen = render(App())
    # The error is still reported: in a test it raises at the step that caused it. Catch it, then look at the page.
    try:
        click(screen.find(role="link", name="Order #1047, Alan Turing, Processing"))
        raised = ""
    except KeyError as error:
        raised = str(error)
    assert raised == "'price'"
    assert screen.has(role="alert")
    assert screen.has(role="heading", name="This page didn't load")
    click(screen.find(text="Technical details"))
    assert screen.find(css="pre").text == "/orders/1047 KeyError: 'price'"


def test_a_number_that_isnt_one_is_an_error_too():
    screen = render(App())
    try:
        go_to(screen, "abc")
    except ValueError:
        pass
    assert screen.url == "/orders/abc"
    click(screen.find(text="Technical details"))
    assert screen.find(css="pre").text == "/orders/abc ValueError: invalid literal for int() with base 10: 'abc'"


def test_an_order_that_doesnt_exist_is_not_found_not_broken():
    screen = render(App(), url="/orders/9999")
    assert screen.has(role="heading", name="Nothing here")
    assert not screen.has(role="alert")


def test_the_rest_of_the_app_keeps_working():
    screen = render(App())
    try:
        go_to(screen, "1047")
    except KeyError:
        pass
    click(screen.find(role="link", name="Back to orders"))
    assert screen.url == "/"
    click(screen.find(role="link", name="Order #1048, Grace Hopper, Processing"))
    assert screen.has(role="heading", name="Order #1048")


def test_the_report_link_carries_the_error():
    screen = render(App())
    try:
        go_to(screen, "#1047")
    except KeyError:
        pass
    assert screen.find(role="link", name="Report it").attr("href") == (
        "mailto:support@dispatch.dev?subject=Error%20on%20/orders/1047&body=KeyError%3A%20%27price%27"
    )
