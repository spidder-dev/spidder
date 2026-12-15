"""Shared state, imported by tests/fixtures/shared.py."""

from spidder import state

cart, set_cart = state([])
user, set_user = state(None)
