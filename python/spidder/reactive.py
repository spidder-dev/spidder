"""The reactive primitives: `@component` and `state`."""

from __future__ import annotations

from typing import Any, Callable, Optional, TypeVar

T = TypeVar("T")
F = TypeVar("F", bound=Callable[..., Any])


def component(func: F) -> F:
    """Mark a function as a UI component.

    The compiler looks for this decorator to find components. A component is
    *built once*: unlike a React function component, its body runs exactly one
    time, to create real page elements and the *wires* from each live value to
    the node it writes. It never re-runs, which is why an update touches only
    the nodes that actually changed.

    Parameters are props. Type hints are read by the compiler: ``items: list``
    gives ``items`` Python's list semantics, and a parameter named ``on_*`` or
    annotated ``Callable`` is a callback. A parameter named ``children`` holds
    the elements a caller passes in::

        @component
        def Card(title: str, children=None):
            return div(h2(title), children)
    """
    func.__spidder_component__ = True  # type: ignore[attr-defined]
    return func


def state(initial: T) -> tuple[T, Callable[[T], None]]:
    """Declare a reactive value, returning ``(value, setter)``.

    Must be unpacked into exactly two names::

        count, set_count = state(0)

    ``count`` is a *live value*. Each place the view reads it becomes a *wire*:
    a compiled link to the one text node, class or attribute it writes. Calling
    ``set_count`` writes along those wires and nothing re-runs. The compiler
    finds the wires itself, so there are no dependency lists; run
    ``spidderc explain app.py`` to see them.
    """
    raise RuntimeError(
        "spidder.state() is a compile-time declaration and cannot be called at run time. "
        "Compile this file with `spidderc` instead of running it with Python."
    )


def _declaration_only(name: str) -> RuntimeError:
    return RuntimeError(
        f"spidder.{name}() is a compile-time declaration and cannot be called at run time. "
        "Compile this file with `spidder` instead of running it with Python."
    )


def on_mount(action: Callable[[], Any]) -> None:
    """Run ``action`` once, after the component is on the page::

        on_mount(lambda: set_ready(True))
    """
    raise _declaration_only("on_mount")


def on_cleanup(action: Callable[[], Any]) -> None:
    """Run ``action`` when the component leaves the page: a branch hides it, a
    list removes its row, or the app is unmounted::

        on_cleanup(lambda: on_closed())
    """
    raise _declaration_only("on_cleanup")


def every(seconds: float, action: Callable[[], Any]) -> None:
    """Run ``action`` every ``seconds`` while the component is on the page.

    The timer starts when the component appears and stops by itself when it
    leaves, so it can never outlive it::

        seconds, set_seconds = state(0)
        every(1, lambda: set_seconds(seconds + 1))
    """
    raise _declaration_only("every")


def after(seconds: float, action: Callable[[], Any]) -> None:
    """Run ``action`` once, ``seconds`` after the component appears, unless
    it leaves the page first::

        after(3, lambda: set_toast(None))
    """
    raise _declaration_only("after")


def fetch(url: Optional[str]) -> tuple[Any, bool, Optional[str]]:
    """Fetch ``url`` and unpack what comes back::

        users, loading, error = fetch("/api/users")
        user, loading, error, reload = fetch(f"/api/users/{user_id}")

    ``data`` is the parsed JSON (or text), ``loading`` is True while a request
    is out, and ``error`` is a message when one fails. An optional fourth name
    is a function that fetches again, for a "Reload" button.

    When the URL reads live values, as in the f-string above, a change in
    them fetches again by itself: there is no dependency list. A slow old
    answer never overwrites a newer one, leaving the page cancels the request,
    and a URL of ``None`` fetches nothing.
    """
    raise _declaration_only("fetch")
