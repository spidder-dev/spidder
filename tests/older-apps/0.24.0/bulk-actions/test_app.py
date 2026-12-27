from spidder.testing import Screen, check, click, render

from app import Inbox


def box(screen: Screen, subject: str):
    return screen.find(label=f"Select “{subject}”")


def select_all(screen: Screen):
    return screen.find(role="checkbox", name="Select all tickets")


def test_picking_shows_the_actions():
    screen = render(Inbox())
    assert not screen.has(role="button", name="Assign to me")
    check(box(screen, "Can't reset my password"))
    check(box(screen, "Export to CSV times out"))
    assert screen.has(text="2 selected")
    assert screen.has(role="button", name="Assign to me")


def test_select_all_is_half_checked_for_some():
    screen = render(Inbox())
    assert select_all(screen).attr("aria-checked") == "false"
    check(box(screen, "Can't reset my password"))
    assert select_all(screen).attr("aria-checked") == "mixed"
    click(select_all(screen))
    assert select_all(screen).attr("aria-checked") == "true"
    assert screen.has(text="6 selected")
    click(select_all(screen))
    assert not screen.has(text="6 selected")
    assert not box(screen, "Can't reset my password").checked


def test_close_applies_to_every_picked_ticket():
    screen = render(Inbox())
    check(box(screen, "Can't reset my password"))
    check(box(screen, "Add a second admin to our plan"))
    click(screen.find(role="button", name="Close"))
    assert screen.has(text="1 open · 2 pending")
    rows = screen.find_all(role="row")
    closed = [row for row in rows if "Closed" in row.text]
    assert len(closed) == 3
    assert not box(screen, "Can't reset my password").checked
    assert screen.find(role="status").has(text="2 tickets closed.")


def test_assign_to_me():
    screen = render(Inbox())
    check(box(screen, "Invoice shows the wrong VAT number"))
    click(screen.find(role="button", name="Assign to me"))
    row = [r for r in screen.find_all(role="row") if "VAT number" in r.text][0]
    assert "You" in row.text
    assert screen.find(role="status").has(text="1 ticket assigned to you.")


def test_delete_asks_first():
    screen = render(Inbox())
    check(box(screen, "Can't reset my password"))
    check(box(screen, "Dark mode on the mobile app?"))
    click(screen.find(role="button", name="Delete"))
    assert screen.find(role="dialog").has(text="Delete 2 tickets?")
    click(screen.find(role="dialog").find(role="button", name="Cancel"))
    assert screen.has(text="Can't reset my password")
    assert screen.has(text="2 selected")


def test_delete_removes_them():
    screen = render(Inbox())
    check(box(screen, "Can't reset my password"))
    click(screen.find(role="button", name="Delete"))
    click(screen.find(role="dialog").find(role="button", name="Delete"))
    assert not screen.has(text="Can't reset my password")
    assert not screen.has(role="dialog")
    assert screen.find(text="Inbox").focused
    assert screen.find(role="status").has(text="1 ticket deleted.")


def test_clear_unpicks_everything():
    screen = render(Inbox())
    click(select_all(screen))
    click(screen.find(role="button", name="Clear"))
    assert not screen.has(role="button", name="Assign to me")
    assert screen.has(text="Inbox")
