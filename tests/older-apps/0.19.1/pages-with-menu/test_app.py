from spidder.testing import click, render

from app import App


def marked(screen):
    """The sidebar links marked as the page shown, or the section it is in."""
    return [link.text for link in screen.find_all(css="nav[aria-label=Main] a[aria-current]")]


def test_opens_on_the_overview():
    screen = render(App())
    assert screen.has(role="heading", name="Good morning, Ada")
    assert marked(screen) == ["Overview"]


def test_the_sidebar_changes_page_and_mark():
    screen = render(App())
    click(screen.find(role="link", name="Team"))
    assert screen.url == "/team"
    assert screen.has(role="heading", name="Team")
    assert marked(screen) == ["Team"]


def test_a_project_keeps_projects_marked():
    screen = render(App(), url="/projects")
    click(screen.find(role="table").find(role="link", name="Beacon"))
    assert screen.url == "/projects/beacon"
    assert screen.has(role="heading", name="Beacon")
    # Beacon is the page; Projects is the section it sits in.
    assert screen.find(css="nav[aria-label=Main] a[aria-current=page]").text == "Beacon"
    assert screen.find(css="nav[aria-label=Main] a[aria-current=true]").text == "Projects"


def test_the_breadcrumb_leads_back():
    screen = render(App(), url="/projects/apollo")
    click(screen.find(role="navigation", name="Breadcrumb").find(role="link", name="Projects"))
    assert screen.url == "/projects"
    assert screen.has(role="heading", name="Projects")


def test_an_unknown_address_gets_the_404_page():
    screen = render(App(), url="/reports")
    assert screen.has(role="heading", name="Page not found")
    assert screen.has(text="Nothing lives at /reports. It may have moved, or the link has a typo.")
    assert marked(screen) == []
    click(screen.find(role="link", name="Go to the overview"))
    assert screen.url == "/"


def test_an_unknown_project_gets_the_404_page():
    screen = render(App(), url="/projects/zeppelin")
    assert screen.has(role="heading", name="Page not found")
    assert marked(screen) == ["Projects"]


def test_the_change_of_page_is_read_out():
    screen = render(App())
    click(screen.find(role="link", name="Projects"))
    assert screen.find(css="[aria-live]").text == "Projects page"


def test_the_drawer_closes_when_a_link_is_followed():
    screen = render(App())
    click(screen.find(role="button", name="Menu"))
    drawer = screen.find(role="dialog", name="Orbit")
    click(drawer.find(role="link", name="Team"))
    assert screen.url == "/team"
    assert not screen.has(role="dialog")
