"""Helpers that read theme(), for widgets.py: a view that shows what one
returns follows the theme, even from another file."""

from spidder import theme

WORDS = {"light": "Day", "dark": "Night"}


def theme_word() -> str:
    return WORDS[theme()]
