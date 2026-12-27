from spidder.testing import click, render

from app import App


def current(screen):
    return screen.find(role="navigation", name="Main").find(css="a[aria-current=page]").text


def test_it_opens_on_the_overview():
    screen = render(App())
    assert screen.has(role="heading", name="Overview")
    assert screen.has(text="+18% on November")
    assert current(screen) == "Overview"


def test_each_page_has_its_address():
    screen = render(App())
    for name, path in [("Reports", "/reports"), ("Billing", "/billing"), ("Settings", "/settings")]:
        click(screen.find(role="navigation", name="Main").find(role="link", name=name))
        assert screen.url == path
        assert screen.has(role="heading", name=name)
        assert current(screen) == name


def test_reports_works_out_its_numbers():
    screen = render(App(), url="/reports")
    assert screen.has(role="img", name="Revenue by month: Jul $18.4k, Aug $21.2k, Sep $19.8k, Oct $24.6k, Nov $27.1k, Dec $31.9k")
    assert screen.has(text="Average $23.8k · median $22.9k")
    assert screen.has(text="Dec")


def test_billing_lists_the_invoices():
    screen = render(App(), url="/billing")
    table = screen.find(role="table", name="Invoices")
    assert len(table.find_all(role="row")) == 5
    assert table.has(text="INV-2207")


def test_a_page_keeps_its_state_until_you_leave():
    screen = render(App(), url="/settings")
    click(screen.find(role="switch", name="Revenue alerts"))
    assert screen.find(role="switch", name="Revenue alerts").attr("aria-checked") == "true"
    click(screen.find(role="link", name="Overview"))
    click(screen.find(role="link", name="Settings"))
    assert screen.find(role="switch", name="Revenue alerts").attr("aria-checked") == "false"


def test_an_unknown_address_gets_the_404_page():
    screen = render(App(), url="/exports")
    assert screen.has(role="heading", name="Page not found")
