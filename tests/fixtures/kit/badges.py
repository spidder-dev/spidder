# A module of the package tests/fixtures/kit, which re-exports its names.
from spidder import component, span

from parts.ui import Tag

LEVELS = ["low", "high"]


def shout(text: str) -> str:
    return text.upper() + "!"


@component
def Badge(text: str, level: int = 0):
    return span(f"{text} ({LEVELS[level]})", className="badge")

__all__ = ["Badge", "shout", "LEVELS", "Tag"]
