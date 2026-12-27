from spidder.testing import Screen, check, click, fill, render

from app import SignupForm


def fill_in(screen: Screen, name: str, email: str, password: str):
    fill(screen.find(label="Full name"), name)
    fill(screen.find(label="Email"), email)
    fill(screen.find(label="Password"), password)


def test_shows_no_errors_before_you_start():
    screen = render(SignupForm())
    assert not screen.has(role="alert")
    assert screen.has(text="First and last name.")


def test_submitting_too_early_lists_what_to_fix():
    screen = render(SignupForm())
    click(screen.find(role="button", name="Create account"))
    assert "4 fields need your attention." in screen.find(role="alert").text
    assert screen.has(text="Enter your name.")
    assert screen.has(text="Accept the terms to continue.")


def test_explains_a_wrong_email():
    screen = render(SignupForm())
    fill_in(screen, "Ada Lovelace", "ada@example", "analytic1")
    click(screen.find(role="button", name="Create account"))
    assert screen.has(text="Enter an email like ada@example.com.")
    assert "2 fields need your attention." in screen.find(role="alert").text


def test_a_complete_form_welcomes_you():
    screen = render(SignupForm())
    fill_in(screen, "Ada Lovelace", "ada@example.com", "analytic1")
    check(screen.find(label="I agree to the terms and privacy policy"))
    click(screen.find(role="button", name="Create account"))
    assert screen.find(text="Welcome aboard, Ada!").tag == "p"
    click(screen.find(role="button", name="Start over"))
    assert screen.find(label="Full name").value == ""
