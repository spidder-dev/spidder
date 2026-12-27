from spidder.testing import fill, click, press, render

from app import PEOPLE, PeopleSearch


def names(screen):
    return [item.text for item in screen.find_all(role="listitem")]


def test_shows_everyone_at_first():
    screen = render(PeopleSearch())
    assert len(names(screen)) == len(PEOPLE)
    assert screen.has(text=f"{len(PEOPLE)} people")


def test_narrows_by_name_or_role_ignoring_case():
    screen = render(PeopleSearch())
    fill(screen.find(label="Search people"), "GRACE")
    assert len(names(screen)) == 1
    assert screen.has(text="1 of 10 people")
    fill(screen.find(label="Search people"), "compiler")
    assert len(names(screen)) == 2


def test_marks_the_match():
    screen = render(PeopleSearch())
    fill(screen.find(label="Search people"), "lov")
    assert [m.text for m in screen.find_all(css="mark")] == ["Lov"]


def test_says_when_no_one_matches():
    screen = render(PeopleSearch())
    fill(screen.find(label="Search people"), "zzz")
    assert screen.has(text="No one matches “zzz”.")
    # Clear in the box and the button under the message both clear it: press the one under the message.
    click(screen.find_all(role="button", name="Clear search")[-1])
    assert len(names(screen)) == len(PEOPLE)
    assert screen.find(label="Search people").value == ""


def test_escape_empties_the_box():
    screen = render(PeopleSearch())
    box = screen.find(label="Search people")
    fill(box, "ada")
    press(box, "Escape")
    assert box.value == ""
    assert len(names(screen)) == len(PEOPLE)


def test_spaces_around_the_search_are_ignored():
    screen = render(PeopleSearch())
    fill(screen.find(label="Search people"), "  ada ")
    assert len(names(screen)) == 1
