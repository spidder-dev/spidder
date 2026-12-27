from spidder.testing import Screen, click, render, wait

from app import Files


def names(screen: Screen) -> list:
    return [item.find_all(css="p")[0].text for item in screen.find_all(role="listitem")]


def message(screen: Screen) -> str:
    return screen.find(role="status").find(css="p").text


def delete(screen: Screen, name: str):
    click(screen.find(role="button", name=f"Delete {name}"))


def test_delete_takes_the_row_away_at_once():
    screen = render(Files())
    delete(screen, "Brand guidelines.pdf")
    assert "Brand guidelines.pdf" not in names(screen)
    assert message(screen) == "Deleted Brand guidelines.pdf"


def test_undo_puts_it_back_where_it_was():
    screen = render(Files())
    delete(screen, "Brand guidelines.pdf")
    click(screen.find(role="button", name="Undo"))
    assert names(screen)[2] == "Brand guidelines.pdf"
    assert not screen.has(role="status")


def test_after_five_seconds_it_is_final():
    screen = render(Files())
    delete(screen, "Q4 board deck.pdf")
    wait(4.9)
    assert screen.has(role="button", name="Undo")
    wait(0.2)
    assert not screen.has(role="button", name="Undo")
    assert screen.has(text="4 files · 1 deleted")


def test_a_second_delete_makes_the_first_final():
    screen = render(Files())
    delete(screen, "Q4 board deck.pdf")
    wait(3)
    delete(screen, "Hiring plan 2027.xlsx")
    assert message(screen) == "Deleted Hiring plan 2027.xlsx"
    assert screen.has(text="3 files · 1 deleted")
    click(screen.find(role="button", name="Undo"))
    assert names(screen)[0] == "Hiring plan 2027.xlsx"
    assert "Q4 board deck.pdf" not in names(screen)


def test_the_new_bar_gets_its_own_five_seconds():
    screen = render(Files())
    delete(screen, "Q4 board deck.pdf")
    wait(3)
    delete(screen, "Hiring plan 2027.xlsx")
    wait(3)
    assert screen.has(role="button", name="Undo")
    wait(2.1)
    assert not screen.has(role="button", name="Undo")


def test_focus_stays_in_the_list():
    screen = render(Files())
    delete(screen, "Brand guidelines.pdf")
    assert screen.find(role="button", name="Delete Launch checklist.docx").focused
    click(screen.find(role="button", name="Undo"))
    assert screen.find(role="button", name="Delete Brand guidelines.pdf").focused


def test_dismiss_makes_it_final_now():
    screen = render(Files())
    delete(screen, "Office floor plan.png")
    click(screen.find(role="button", name="Dismiss"))
    assert not screen.has(role="status")
    assert screen.has(text="4 files · 1 deleted")


def test_deleting_everything_says_so():
    screen = render(Files())
    for name in names(screen):
        delete(screen, name)
    assert screen.has(text="No files left")
