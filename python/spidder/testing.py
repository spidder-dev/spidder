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
- ``label="Email"``: the form field a label names, or a control such as spidder.ui's ``Switch``;
- ``css=".total"``: any CSS selector, when nothing else fits.

``find`` waits up to a second for exactly one match. Every action waits for
the page to finish updating, and an error inside the app fails the test at the
line that caused it.

No request leaves a test: ``mock_fetch`` says how the server answers, and a
request it does not answer fails the test::

    def test_shows_the_todos():
        mock_fetch("/api/todos", json=[{"id": 1, "text": "Milk"}])
        screen = render(TodoList())
        assert screen.has(text="Milk")

A video, an audio or an image does nothing by itself in a test: ``fire``
says what it did, such as ``fire(video, "ended")``.

``calls()`` is a callback that keeps what it is called with, to check what a
component tells its parent, and ``wait(seconds)`` moves the page's clock on at
once, to test ``after`` and ``every``::

    def test_saves_the_name():
        saved = calls()
        screen = render(NameForm(on_save=saved))
        fill(screen.find(label="Name"), "Ada")
        click(screen.find(role="button", name="Save"))
        assert saved.calls == [["Ada"]]
"""

from __future__ import annotations

from typing import Any, Dict, List, Optional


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
    """Whether a checkbox, radio button or switch is ticked: an element with
    the role of one, such as spidder.ui's ``Switch``, says by
    ``aria-checked``."""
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
    paused: bool
    """Whether a video or an audio is paused. Only a video or an audio has it."""
    current_time: float
    """Where a video or an audio is, in seconds."""
    duration: Optional[float]
    """How long a video or an audio is, in seconds: ``None`` until
    ``fire(video, "loadedmetadata", duration=...)`` says."""
    volume: float
    """A video's or an audio's volume, from 0 to 1."""
    muted: bool
    """Whether a video or an audio is muted."""
    playback_rate: float
    """A video's or an audio's speed, 1 being as recorded."""

    def find(self, *, text: str = None, role: str = None, name: str = None,
             label: str = None, css: str = None) -> "Element":
        """The one element inside this one that matches.

        Only what a person could see is found, and an audio with no
        ``controls``, which is never seen but is what the app's own buttons
        play. Waits up to a second, then fails, listing what is there."""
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

    url: str
    """Where the app is: its path and query, such as ``"/users/42?tab=posts"``."""
    title: str
    """The browser tab's title, as ``page_title()`` set it."""
    copied: Optional[str]
    """The text the app last copied with ``clipboard()``; ``None`` before."""


class FetchRequest:
    """A request the app sent, as ``mock_fetch()`` saw it."""

    method: str
    """``"GET"``, ``"POST"``..."""
    url: str
    """Its path and query on this site; a full URL for another site."""
    json: Any
    """The body sent as JSON, read back; ``None`` for any other body."""
    text: Optional[str]
    """The body sent as text or JSON, as it was sent."""
    form: Optional[Dict[str, Any]]
    """A form's fields, with each file as its name; ``None`` if not a form."""
    files: List[str]
    """The names of the files sent."""
    headers: Dict[str, str]
    """The headers the app set."""


class FetchMock:
    """What ``mock_fetch()`` gives: what the app sent to it."""

    requests: List[FetchRequest]
    """Each request it answered, first to last."""


class Calls:
    """What ``calls()`` gives: a callback that keeps what it is called with."""

    calls: List[List[Any]]
    """The arguments of each call, first to last: ``[["Ada"]]`` after one
    call with ``"Ada"``, ``[[]]`` after one call with none."""

    def __call__(self, *args: Any) -> None:
        raise _declaration_only("calls")


def render(view: Any, *, url: str = "/", theme: str = "light") -> Screen:
    """Put a component on a fresh page: ``render(Counter(start=1))``.

    ``url=`` is the path the app is at, for an app with a ``Router``:
    ``render(App(), url="/users/42")``. ``theme="dark"`` shows the page
    dark, as ``set_theme("dark")`` would; a test starts light otherwise,
    whatever the ``theme`` setting or the machine says. Each test starts
    with its own page and fresh shared state."""
    raise _declaration_only("render")


def mock_fetch(url: str, *, json: Any = None, text: str = None, status: int = 200,
               method: str = "GET", delay: float = 0, pieces: list = None,
               every: float = 0, cut_off: bool = False) -> FetchMock:
    """How the server answers ``method`` to ``url``: with ``json=``, ``text=``,
    or nothing, and ``status=``. ``delay=`` seconds keeps the app loading,
    until a ``find`` or a ``wait`` has waited that long.

    ``pieces=`` answers a part at a time, for what the app shows as it
    arrives: strings for ``stream="text"``, other values, one JSON line each,
    for ``stream="jsonl"``. The first comes after ``delay=`` and each other
    ``every=`` seconds later; ``cut_off=True`` loses the connection after the
    last::

        mock_fetch("/api/chat", method="POST", pieces=["Hel", "lo"], delay=1, every=0.5)
        click(screen.find(text="Ask"))
        wait(1)      # "Hel"
        wait(0.5)    # "Hello", and it is done

    A URL without a query string answers any query. The newest mock that
    matches answers, so mocking again changes the answer. Set it before the
    app fetches: a request no mock answers fails the test."""
    raise _declaration_only("mock_fetch")


def calls() -> Calls:
    """A callback to give a component, in place of the parent's:
    ``saved = calls()``, then ``render(NameForm(on_save=saved))``.

    It keeps the arguments of each call, in ``saved.calls``, and does nothing
    else."""
    raise _declaration_only("calls")


def wait(seconds: float) -> None:
    """Let ``seconds`` pass on the page's clock, at once: ``wait(3)``.

    Each ``after`` and ``every`` due by then runs, in order, and the page
    settles after each, so a message that goes after 3 seconds has gone, and
    ``every(1, ...)`` has run three times. A ``mock_fetch(delay=)`` answer
    due by then arrives. The test takes no longer."""
    raise _declaration_only("wait")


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
    """Tick a checkbox, radio button or switch, such as spidder.ui's
    ``Switch``; ``check(box, False)`` unticks it."""
    raise _declaration_only("check")


def press(element: Element, key: str) -> None:
    """Press a key on it, such as ``"Enter"`` or ``"Escape"``.

    Enter in a form's text box sends the form."""
    raise _declaration_only("press")


def pick(element: Element, *names: str, type: str = None) -> None:
    """Choose files in a file input, as a person would: ``pick(field, "photo.png")``.

    Each file holds a line of text; its type comes from its name (``.png`` is
    ``image/png``), or ``type=``."""
    raise _declaration_only("pick")


def submit(element: Element) -> None:
    """Send the form this element is in, as its submit button would."""
    raise _declaration_only("submit")


def scroll(element: Element, top: float) -> None:
    """Scroll an element that scrolls to ``top`` pixels down, as a person would
    with the wheel or its scroll bar, so its ``on_scroll`` hears it: ``scroll(box, 400)``.

    Past the bottom, it stops there, as a browser does. An element whose
    content fits in it has nothing to scroll, and fails the test, as does one
    that shows what spills out of it: a test's page has no Tailwind, so give
    the box ``overflow-y: auto`` in ``style=``, not ``overflow-y-auto`` in
    ``className``."""
    raise _declaration_only("scroll")


def fire(element: Element, event: str, *, current_time: float = None, duration: Optional[float] = None,
         volume: float = None, muted: bool = None, playback_rate: float = None,
         width: int = None, height: int = None) -> None:
    """Say that a video, an audio or an image did something by itself.

    In a test no file plays or loads, and nothing a browser's own loading
    would report is heard, so a test gives the same result each time.
    ``fire`` says what happened, having first set what the element reports::

        fire(video, "loadedmetadata", duration=95)
        fire(video, "play")
        fire(video, "timeupdate", current_time=30)
        fire(video, "ended")          # at the end: sends timeupdate and pause too, as a browser does
        fire(video, "error")          # its file wasn't found
        fire(img, "load", width=800, height=600)

    The app's ``paused=``, ``current_time=``, ``volume=`` and
    ``playback_rate=`` set what a video reports, and send the events a
    browser would: ``play``, ``pause``, a seek's ``timeupdate``."""
    raise _declaration_only("fire")


__all__ = [
    "render",
    "click",
    "fill",
    "choose",
    "check",
    "press",
    "pick",
    "submit",
    "scroll",
    "fire",
    "mock_fetch",
    "calls",
    "wait",
    "Screen",
    "Element",
    "FetchMock",
    "FetchRequest",
    "Calls",
]
