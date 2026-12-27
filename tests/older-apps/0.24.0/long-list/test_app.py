from spidder.testing import fill, render, scroll

from app import PEOPLE, Directory


def rows(screen):
    return [row.text for row in screen.find_all(role="listitem")]


def test_builds_only_the_rows_in_view():
    screen = render(Directory())
    assert screen.has(text="5,000 people")
    # 420 px of 56 px rows, and a few below for a quick scroll: not 5,000.
    assert 0 < len(rows(screen)) < 20
    first = screen.find_all(role="listitem")[0]
    assert "Ada Lovelace" in first.text
    # Each row says where it is in the whole list, for screen readers.
    assert first.attr("aria-posinset") == "1" and first.attr("aria-setsize") == "5000"


def test_scrolling_builds_the_rows_it_reaches():
    screen = render(Directory())
    scroll(screen.find(role="list", name="Team"), 4000 * 56)
    assert any(PEOPLE[4000]["name"] in row for row in rows(screen))
    assert not any("Ada Lovelace" in row for row in rows(screen))
    # Still a screenful, now around person 4,000.
    assert len(rows(screen)) < 20


def test_search_narrows_and_counts():
    screen = render(Directory())
    fill(screen.find(label="Search"), "zimmer")
    assert screen.has(text="50 of 5,000 people")
    assert all("Zimmer" in row for row in rows(screen))
    assert screen.find_all(role="listitem")[0].attr("aria-setsize") == "50"


def test_says_when_no_one_matches():
    screen = render(Directory())
    fill(screen.find(label="Search"), "zzz")
    assert screen.has(text="0 of 5,000 people")
    assert screen.has(text="No one matches.")
