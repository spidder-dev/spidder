"""The reactive primitives: `@component` and `state`."""

from __future__ import annotations

from typing import Any, Callable, TypeVar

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
