from spidder.testing import Screen, click, fill, mock_fetch, render, wait

from app import Login

ADA = {"name": "Ada Lovelace", "email": "ada@example.com", "tasks_due": 3, "unread": 12}


def sign_in(screen: Screen, email="ada@example.com", password="analytical"):
    fill(screen.find(label="Email"), email)
    fill(screen.find(label="Password"), password)
    click(screen.find(role="button", name="Sign in"))


def test_the_demo_button_fills_in_the_account():
    login = mock_fetch("/api/login", method="POST", json=ADA)
    screen = render(Login())
    click(screen.find(role="button", name="Use demo account"))
    assert screen.find(label="Email").value == "ada@example.com"
    assert screen.find(label="Password").value == "analytical"
    sign_in_button = screen.find(role="button", name="Sign in")
    assert sign_in_button.focused
    assert login.requests == []
    click(sign_in_button)
    assert login.requests[0].json == {"email": "ada@example.com", "password": "analytical"}
    assert screen.has(role="heading", name="Welcome back, Ada")


def test_signs_in_and_shows_the_dashboard():
    login = mock_fetch("/api/login", method="POST", json=ADA)
    screen = render(Login())
    sign_in(screen)
    assert login.requests[0].json == {"email": "ada@example.com", "password": "analytical"}
    assert screen.has(role="heading", name="Welcome back, Ada")
    assert screen.has(text="12")


def test_says_signing_in_while_it_waits():
    mock_fetch("/api/login", method="POST", json=ADA, delay=1)
    screen = render(Login())
    sign_in(screen)
    assert screen.has(role="button", name="Signing in…")
    wait(2)
    assert screen.has(role="heading", name="Welcome back, Ada")


def test_a_wrong_password_says_so():
    mock_fetch("/api/login", method="POST", status=401, json={"detail": "no"})
    screen = render(Login())
    sign_in(screen, password="wrong")
    assert screen.find(role="alert").has(text="That email and password don't match. Check them and try again.")
    assert screen.has(role="button", name="Sign in")


def test_too_many_tries_says_to_wait():
    mock_fetch("/api/login", method="POST", status=429, json={"detail": "slow down"})
    screen = render(Login())
    sign_in(screen)
    assert screen.find(role="alert").has(text="Too many tries. Wait a minute, then try again.")


def test_an_empty_form_is_not_sent():
    login = mock_fetch("/api/login", method="POST", json=ADA)
    screen = render(Login())
    click(screen.find(role="button", name="Sign in"))
    assert screen.has(text="Enter the email you signed up with.")
    assert screen.has(text="Enter your password.")
    assert login.requests == []


def test_signing_out_brings_the_form_back_without_the_password():
    mock_fetch("/api/login", method="POST", json=ADA)
    mock_fetch("/api/logout", method="POST", status=204)
    screen = render(Login())
    sign_in(screen)
    click(screen.find(role="button", name="Sign out"))
    assert screen.find(label="Email").value == "ada@example.com"
    assert screen.find(label="Password").value == ""
