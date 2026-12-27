from spidder.testing import click, fill, render

from app import Invoice


def lines(screen):
    return screen.find_all(role="group")


def test_the_totals_add_up():
    screen = render(Invoice())
    assert len(lines(screen)) == 3
    assert screen.has(text="$3,714.00")  # 1200 + 24 * 95 + 12 * 19.50
    assert screen.has(text="$297.12")    # 8% tax
    assert len(screen.find_all(text="$4,011.12")) == 2  # the total, and the amount due at the top


def test_typing_updates_the_line_and_the_total():
    screen = render(Invoice())
    fill(screen.find(label="Line 2, quantity"), "30")
    assert screen.find(role="group", name="Line 2").has(text="$2,850.00")
    assert screen.has(text="$4,284.00")


def test_a_half_typed_number_counts_as_nothing():
    screen = render(Invoice())
    fill(screen.find(label="Line 3, price of one"), "abc")
    assert screen.find(role="group", name="Line 3").has(text="$0.00")
    assert screen.has(text="$3,480.00")


def test_adding_a_line_puts_the_cursor_in_it():
    screen = render(Invoice())
    click(screen.find(role="button", name="Add line"))
    assert len(lines(screen)) == 4
    assert screen.find(label="Line 4, description").focused
    fill(screen.find(label="Line 4, price of one"), "250")
    assert screen.has(text="$3,964.00")


def test_removing_a_line_keeps_the_others_as_typed():
    screen = render(Invoice())
    fill(screen.find(label="Line 3, description"), "Hosting, two years")
    click(screen.find(role="button", name="Remove line 2"))
    assert len(lines(screen)) == 2
    # The last line is line 2 now, and keeps what was typed in it.
    assert screen.find(label="Line 2, description").value == "Hosting, two years"
    assert screen.find(role="button", name="Add line").focused


def test_the_last_line_cannot_be_removed():
    screen = render(Invoice())
    click(screen.find(role="button", name="Remove line 1"))
    click(screen.find(role="button", name="Remove line 1"))
    assert screen.find(role="button", name="Remove line 1").disabled


def test_send_asks_for_every_description():
    screen = render(Invoice())
    click(screen.find(role="button", name="Add line"))
    click(screen.find(role="button", name="Send invoice"))
    assert screen.find(role="alert").text == "1 line needs a description."
    assert screen.find(label="Line 4, description").focused
    fill(screen.find(label="Line 4, description"), "Training, half a day")
    click(screen.find(role="button", name="Send invoice"))
    assert screen.has(text="Sent")
