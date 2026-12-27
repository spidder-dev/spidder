from spidder.testing import click, fill, render

from app import App


def sign_in(screen, password="ledger"):
    fill(screen.find(label="Email"), "ada@ledger.app")
    fill(screen.find(label="Password"), password)
    click(screen.find(role="button", name="Sign in"))


def test_public_pages_need_no_account():
    screen = render(App(), url="/pricing")
    assert screen.url == "/pricing"
    assert screen.has(role="heading", name="Pricing")
    assert screen.has(role="link", name="Sign in")


def test_a_private_page_sends_you_to_sign_in():
    screen = render(App(), url="/invoices")
    assert screen.url == "/login?next=%2Finvoices"
    assert screen.has(role="heading", name="Sign in to Ledger")
    assert screen.has(text="Sign in to see that page.")


def test_signing_in_brings_you_back():
    screen = render(App(), url="/invoices/INV-1043")
    sign_in(screen)
    assert screen.url == "/invoices/INV-1043"
    assert screen.has(role="heading", name="Difference & Co")


def test_the_query_comes_back_too():
    screen = render(App(), url="/settings?tab=email")
    assert screen.url == "/login?next=%2Fsettings%3Ftab%3Demail"
    sign_in(screen)
    assert screen.url == "/settings?tab=email"


def test_the_demo_button_fills_in_the_account():
    screen = render(App(), url="/invoices")
    fill(screen.find(label="Password"), "lovelace")
    click(screen.find(role="button", name="Sign in"))
    assert screen.has(role="alert")
    click(screen.find(role="button", name="Use demo account"))
    assert screen.find(label="Email").value == "ada@ledger.app"
    assert screen.find(label="Password").value == "ledger"
    assert not screen.has(role="alert")
    sign_in_button = screen.find(role="button", name="Sign in")
    assert sign_in_button.focused
    click(sign_in_button)
    assert screen.url == "/invoices"


def test_a_wrong_password_stays_on_the_page():
    screen = render(App(), url="/invoices")
    sign_in(screen, password="lovelace")
    assert screen.url == "/login?next=%2Finvoices"
    assert screen.has(role="alert")


def test_signing_in_from_the_header_goes_to_the_invoices():
    screen = render(App())
    click(screen.find(role="link", name="Sign in"))
    sign_in(screen)
    assert screen.url == "/invoices"
    assert screen.has(text="$6,050.00 outstanding across 5 invoices.")


def test_a_link_to_another_site_is_not_followed():
    screen = render(App(), url="/login?next=//evil.example/invoices")
    sign_in(screen)
    assert screen.url == "/invoices"


def test_signing_out_closes_the_private_pages():
    screen = render(App(), url="/invoices")
    sign_in(screen)
    click(screen.find(role="button", name="Sign out"))
    assert screen.url == "/"
    click(screen.find(role="link", name="Settings"))
    assert screen.url == "/login?next=%2Fsettings"
