from spidder.testing import click, render

from app import RANGES, Revenue, change, describe, money


def chart_label(screen) -> str:
    return screen.find(role="img").attr("aria-label")


def test_totals_are_dollars_and_changes_are_percent():
    assert money(134120) == "$134,120"
    assert change([110], [100]) == 10.0
    assert change([60, 30], [100]) == -10.0
    assert change(RANGES["30 days"]["current"], RANGES["30 days"]["previous"]) == 20.2


def test_the_chart_is_also_said_in_words():
    screen = render(Revenue())
    assert chart_label(screen) == (
        "Revenue, Nov 22 – Dec 21: $134,120, up 20.2% on the 30 days before. Highest on Nov 27, $5,410."
    )


def test_picking_a_range_shows_its_numbers():
    screen = render(Revenue())
    click(screen.find(role="tab", name="7 days"))
    assert screen.find(role="tab", name="7 days").attr("aria-selected") == "true"
    assert "$32,670" in screen.text
    assert "+3.4%" in screen.text
    assert chart_label(screen).startswith("Revenue, Dec 15 – 21: $32,670, up 3.4%")


def test_months_are_said_as_months():
    screen = render(Revenue())
    click(screen.find(role="tab", name="12 months"))
    assert "Best month" in screen.text
    assert "in Nov" in screen.text
    assert chart_label(screen).endswith("Highest in Nov, $128,500.")


def test_a_fall_is_said_as_down():
    worse = {**RANGES["7 days"], "previous": [5000] * 7}
    assert "$32,670, down 6.7% on the week before" in describe(worse)


def test_comparing_adds_the_period_before():
    screen = render(Revenue())
    assert "Period before" not in screen.text
    compare = screen.find(role="switch", name="Compare with the period before")
    click(compare)
    assert compare.attr("aria-checked") == "true"
    assert "Period before" in screen.text


def test_the_table_shows_the_same_numbers_in_place_of_the_chart():
    screen = render(Revenue())
    click(screen.find(role="button", name="Show as a table"))
    assert screen.find_all(role="img") == []
    rows = screen.find_all(role="row")
    # The header, then the first five of the 30 days.
    assert len(rows) == 6
    assert rows[1].text == "Nov 22$4,240"
    assert "Period before" not in rows[0].text
    click(screen.find(role="switch", name="Compare with the period before"))
    assert screen.find_all(role="row")[1].text == "Nov 22$4,240$3,690"
    click(screen.find(role="button", name="Show as a chart"))
    assert screen.find_all(role="row") == []
    assert screen.has(role="img")
