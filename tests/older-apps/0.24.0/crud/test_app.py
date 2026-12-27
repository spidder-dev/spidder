from spidder.testing import Screen, click, fill, mock_fetch, render, submit

from app import Contacts

ADA = {"id": 1, "name": "Ada Lovelace", "email": "ada@example.com"}
GRACE = {"id": 2, "name": "Grace Hopper", "email": "grace@example.com"}


def row(screen: Screen, name: str):
    """The list item that shows this name."""
    return [item for item in screen.find_all(role="listitem") if name in item.text][0]


def test_adds_a_contact():
    mock_fetch("/api/contacts", json=[ADA])
    added = mock_fetch("/api/contacts", method="POST", status=201, json=GRACE)
    screen = render(Contacts())
    assert screen.has(text="Ada Lovelace")
    mock_fetch("/api/contacts", json=[ADA, GRACE])
    fill(screen.find(label="Name"), "Grace Hopper")
    fill(screen.find(label="Email"), "grace@example.com")
    click(screen.find(role="button", name="Add contact"))
    assert added.requests[0].json == {"name": "Grace Hopper", "email": "grace@example.com"}
    assert screen.has(text="Grace Hopper")
    assert screen.find(label="Name").value == ""
    toast = screen.find(role="status")
    assert toast.has(text="Contact added")
    assert toast.has(text="Grace Hopper is in your contacts.")


def test_a_refused_contact_says_why_and_nothing_else():
    mock_fetch("/api/contacts", json=[ADA])
    mock_fetch("/api/contacts", method="POST", status=409, json={"detail": "email already used"})
    screen = render(Contacts())
    fill(screen.find(label="Name"), "Ada Again")
    fill(screen.find(label="Email"), "ada@example.com")
    click(screen.find(role="button", name="Add contact"))
    assert screen.has(role="alert")
    assert not screen.has(text="Contact added")


def test_an_incomplete_contact_is_not_sent():
    mock_fetch("/api/contacts", json=[ADA])
    added = mock_fetch("/api/contacts", method="POST", status=201, json=GRACE)
    screen = render(Contacts())
    fill(screen.find(label="Name"), "Grace Hopper")
    click(screen.find(role="button", name="Add contact"))
    assert screen.has(text="Enter an email like ada@example.com.")
    assert added.requests == []


def test_says_when_the_email_is_taken():
    mock_fetch("/api/contacts", json=[ADA])
    mock_fetch("/api/contacts", method="POST", status=409, json={"detail": "taken"})
    screen = render(Contacts())
    fill(screen.find(label="Name"), "Ada Again")
    fill(screen.find(label="Email"), "ada@example.com")
    click(screen.find(role="button", name="Add contact"))
    assert screen.find(role="alert").text == "That email is already on the list."


def test_edits_a_contact_in_place():
    mock_fetch("/api/contacts", json=[ADA])
    saved = mock_fetch("/api/contacts/1", method="PUT", json={**ADA, "name": "Ada King"})
    screen = render(Contacts())
    click(row(screen, "Ada Lovelace").find(role="button", name="Edit"))
    mock_fetch("/api/contacts", json=[{**ADA, "name": "Ada King"}])
    editing = screen.find_all(role="listitem")[0]
    fill(editing.find(label="Name"), "Ada King")
    submit(editing.find(label="Name"))
    assert saved.requests[0].json == {"name": "Ada King", "email": "ada@example.com"}
    assert screen.has(text="Ada King")
    assert row(screen, "Ada King").has(role="button", name="Edit")


def test_deletes_a_contact():
    mock_fetch("/api/contacts", json=[ADA, GRACE])
    gone = mock_fetch("/api/contacts/2", method="DELETE", status=204)
    screen = render(Contacts())
    mock_fetch("/api/contacts", json=[ADA])
    click(row(screen, "Grace Hopper").find(role="button", name="Delete"))
    assert len(gone.requests) == 1
    assert not screen.has(text="Grace Hopper")


def test_an_open_edit_stays_with_its_contact():
    mock_fetch("/api/contacts", json=[ADA, GRACE])
    mock_fetch("/api/contacts/1", method="DELETE", status=204)
    screen = render(Contacts())
    click(row(screen, "Grace Hopper").find(role="button", name="Edit"))
    fill(screen.find_all(label="Name")[1], "Grace B. Hopper")
    mock_fetch("/api/contacts", json=[GRACE])
    click(row(screen, "Ada Lovelace").find(role="button", name="Delete"))
    assert not screen.has(text="Ada Lovelace")
    assert screen.find_all(label="Name")[1].value == "Grace B. Hopper"
