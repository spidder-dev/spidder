from spidder.testing import check, choose, click, fill, press, render

from app import NewWorkspace


def next_step(screen):
    click(screen.find(role="button", name="Next"))


def heading(screen):
    return screen.find(css="h2").text


def fill_first_step(screen):
    fill(screen.find(label="Workspace name"), "Acme Inc.")
    next_step(screen)


def test_the_address_follows_the_name_until_you_change_it():
    screen = render(NewWorkspace())
    fill(screen.find(label="Workspace name"), "Acme Inc.")
    assert screen.find(label="Web address").value == "acme-inc"
    fill(screen.find(label="Web address"), "acme")
    fill(screen.find(label="Workspace name"), "Acme Rockets")
    assert screen.find(label="Web address").value == "acme"


def test_next_checks_the_step_first():
    screen = render(NewWorkspace())
    assert not screen.has(text="Give your workspace a name.")
    next_step(screen)
    assert screen.has(text="Give your workspace a name.")
    assert heading(screen) == "Name your workspace"
    assert screen.find(label="Workspace name").focused
    fill_first_step(screen)
    assert heading(screen) == "Pick a plan"
    assert screen.find(css="h2").focused


def test_back_keeps_what_you_typed():
    screen = render(NewWorkspace())
    choose(screen.find(label="How many people will use it?"), "6 to 20")
    fill_first_step(screen)
    check(screen.find(label="Business"))
    click(screen.find(role="button", name="Back"))
    assert screen.find(label="Workspace name").value == "Acme Inc."
    assert screen.find(label="How many people will use it?").value == "6 to 20"
    next_step(screen)
    assert screen.find(label="Business").checked


def test_a_rule_across_two_steps():
    screen = render(NewWorkspace())
    choose(screen.find(label="How many people will use it?"), "21 to 100")
    fill_first_step(screen)
    check(screen.find(label="Starter"))
    next_step(screen)
    assert "Starter is for up to 5 people, and you said 21 to 100." in screen.find(role="alert").text
    assert heading(screen) == "Pick a plan"
    check(screen.find(label="Team"))
    next_step(screen)
    assert heading(screen) == "Check and create"


def test_the_review_shows_every_answer_and_edits_them():
    screen = render(NewWorkspace())
    fill_first_step(screen)
    click(screen.find(role="button", name="Yearly"))
    next_step(screen)
    review = screen.find(css="dl")
    assert review.has(text="orbit.app/acme-inc")
    assert review.has(text="$80 a person each year, two months free")
    click(screen.find(role="button", name="Edit workspace name"))
    assert heading(screen) == "Name your workspace"
    assert screen.find(label="Workspace name").value == "Acme Inc."


def test_creating_it_and_starting_over():
    screen = render(NewWorkspace())
    fill_first_step(screen)
    next_step(screen)
    click(screen.find(role="button", name="Create workspace"))
    assert screen.has(text="Acme Inc. is ready")
    click(screen.find(role="button", name="Set up another"))
    assert heading(screen) == "Name your workspace"
    assert screen.find(label="Workspace name").value == ""


def test_enter_in_a_field_goes_on():
    screen = render(NewWorkspace())
    box = screen.find(label="Workspace name")
    fill(box, "Acme")
    press(box, "Enter")
    assert heading(screen) == "Pick a plan"
