"""Helpers only, imported by tests/fixtures/python.py."""

SEP = " · "


def money(amount, places=2):
    """`money(1234.5)` is "$1,234.50"."""
    rounded = round(amount, places)
    return "$" + f"{rounded:,.2f}"
