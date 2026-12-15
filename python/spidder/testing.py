"""spidder.testing: test your components in a real browser.

A test file is named ``test_*.py`` or ``*_test.py``. Each ``def test_...():``
in it is a test::

    from spidder.testing import render, click
    from counter import Counter

    def test_counts_up():
        screen = render(Counter())
        click(screen.find(role="button", name="+"))
        assert screen.find(role="status").text == "1"

Like the rest of spidder, these names are *declarations*: the compiler turns a
test file into JavaScript, and the test runs in a browser against the real
page. Calling them from Python raises an error.

Find elements the way a person sees them:

- ``text="Save"``: the text it shows;
- ``role="button"``, with ``name="Save"``: what it is, and its accessible name;
- ``label="Email"``: the form field a label names;
- ``css=".total"``: any CSS selector, when nothing else fits.

``find`` waits up to a second for exactly one match. Every action waits for
the page to finish updating, and an error inside the app fails the test at the
line that caused it.
"""

from __future__ import annotations

from typing import Any, List


def _declaration_only(name: str) -> RuntimeError:
    return RuntimeError(
        f"spidder.testing.{name}() runs in a browser, not in Python. "
        "Run your tests with `spidder test`."
    )


class Element:
    """One element on the page. Two handles to the same element are ``==``."""

    text: str
    """The text it shows, with spaces tidied."""
    value: str
    """What a text box or select holds."""
    checked: bool
    """Whether a checkbox or radio button is ticked."""
    disabled: bool
    """Whether it is disabled."""
    tag: str
    """Its tag name, such as ``"button"``."""
    classes: List[str]
    """Its CSS classes."""
    focused: bool
    """Whether it has the keyboard focus."""
    visible: bool
    """Whether a person could see it."""

    def find(self, *, text: str = None, role: str = None, name: str = None,
             label: str = None, css: str = None) -> "Element":
        """The one element inside this one that matches.

        Waits up to a second, then fails, listing what is there."""
        raise _declaration_only("find")

    def find_all(self, *, text: str = None, role: str = None, name: str = None,
                 label: str = None, css: str = None) -> List["Element"]:
        """Every element inside this one that matches, in page order."""
        raise _declaration_only("find_all")

    def has(self, *, text: str = None, role: str = None, name: str = None,
            label: str = None, css: str = None) -> bool:
        """Whether anything inside this one matches."""
        raise _declaration_only("has")

    def attr(self, name: str) -> Any:
        """An HTML attribute, such as ``"href"``; ``None`` if it has none."""
        raise _declaration_only("attr")


class Screen(Element):
    """What ``render()`` put on the page."""


def render(view: Any) -> Screen:
    """Put a component on a fresh page: ``render(Counter(start=1))``.

    Each test starts with its own page and fresh shared state."""
    raise _declaration_only("render")


def click(element: Element) -> None:
    """Click it, as a person would. A disabled element fails the test."""
    raise _declaration_only("click")


def fill(element: Element, text: str) -> None:
    """Type ``text`` into a text box, replacing what it held."""
    raise _declaration_only("fill")


def choose(element: Element, option: str) -> None:
    """Pick the option of a select, by the text it shows or by its value."""
    raise _declaration_only("choose")


def check(element: Element, on: bool = True) -> None:
    """Tick a checkbox or radio button; ``check(box, False)`` unticks it."""
    raise _declaration_only("check")


def press(element: Element, key: str) -> None:
    """Press a key on it, such as ``"Enter"`` or ``"Escape"``.

    Enter in a form's text box sends the form."""
    raise _declaration_only("press")


def submit(element: Element) -> None:
    """Send the form this element is in, as its submit button would."""
    raise _declaration_only("submit")


__all__ = ["render", "click", "fill", "choose", "check", "press", "submit", "Screen", "Element"]
