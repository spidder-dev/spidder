from spidder.testing import choose, click, fill, render

from app import App


def titles(screen):
    return [item.find(css="h2").text for item in screen.find_all(role="listitem")]


def test_opens_on_the_open_issues_newest_first():
    screen = render(App())
    assert len(titles(screen)) == 8
    assert titles(screen)[0] == "Export to CSV drops the last row"
    assert screen.find(role="link", name="Open, 8").attr("aria-current") == "page"


def test_a_shared_link_opens_the_same_list():
    screen = render(App(), url="/?q=export&state=all&sort=comments")
    assert screen.find(label="Search issues").value == "export"
    assert titles(screen) == ["Export a whole workspace at once", "Export to CSV drops the last row", "Document the export options"]
    assert screen.find(label="Order").value == "Most discussed"


def test_typing_puts_the_search_in_the_address():
    screen = render(App())
    fill(screen.find(label="Search issues"), "date & time")
    assert screen.url == "/?q=date+%26+time"
    fill(screen.find(label="Search issues"), "date")
    assert screen.url == "/?q=date"
    assert titles(screen) == ["Date picker opens behind the dialog"]


def test_filters_keep_each_other_and_defaults_stay_out():
    screen = render(App(), url="/?q=export")
    click(screen.find(role="link", name="Closed, 0"))
    assert screen.url == "/?q=export&state=closed"
    assert screen.has(text="No issues match.")
    click(screen.find(role="link", name="Open, 3"))
    assert screen.url == "/?q=export"
    choose(screen.find(label="Label"), "Bug")
    assert screen.url == "/?q=export&label=bug"
    assert titles(screen) == ["Export to CSV drops the last row"]


def test_an_address_it_doesnt_understand_falls_back():
    screen = render(App(), url="/?state=maybe&sort=random&label=nope")
    assert len(titles(screen)) == 8
    assert screen.find(label="Order").value == "Newest first"


def test_clear_filters_goes_back_to_the_plain_address():
    screen = render(App(), url="/?q=crash&state=closed")
    assert titles(screen) == ["Crash when a project has no owner"]
    click(screen.find(role="link", name="Clear filters"))
    assert screen.url == "/"
    assert screen.find(label="Search issues").value == ""
    assert not screen.has(role="link", name="Clear filters")
