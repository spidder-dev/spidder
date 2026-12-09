"""The reactive primitives: `@component` and `state`."""

from __future__ import annotations

from typing import Any, Callable, TypeVar

T = TypeVar("T")
F = TypeVar("F", bound=Callable[..., Any])


def component(func: F) -> F:
    """Mark a function as a UI component.

    The compiler looks for this decorator to find components. Unlike a React
    function component, the body runs exactly once — at construction — to build
    real DOM nodes and wire up effects. It is never re-run, which is why updates
    touch only the nodes that actually changed.
    """
    func.__spidder_component__ = True  # type: ignore[attr-defined]
    return func


def state(initial: T) -> tuple[T, Callable[[T], None]]:
    """Declare a reactive value, returning ``(value, setter)``.

    Must be unpacked into exactly two names::

        count, set_count = state(0)

    Reading ``count`` inside the view subscribes that one DOM node to it, so
    calling ``set_count`` rewrites only those nodes. The compiler discovers
    these subscriptions statically, so there are no dependency arrays.
    """
    raise RuntimeError(
        "spidder.state() is a compile-time declaration and cannot be called at run time. "
        "Compile this file with `spidderc` instead of running it with Python."
    )
