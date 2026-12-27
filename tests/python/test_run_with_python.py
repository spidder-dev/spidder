"""A component run with Python instead of spidder: the error names the
commands people have.

    pip install pytest && python -m pytest tests/python
"""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))

import spidder  # noqa: E402


@pytest.mark.parametrize(
    "name, call",
    [
        ("state", lambda: spidder.state(0)),
        ("on_mount", lambda: spidder.on_mount(lambda: None)),
        ("div", lambda: spidder.div("text")),
        ("div", lambda: spidder.div["p-4"]("text")),
    ],
)
def test_the_error_says_how_to_run_the_app(name, call):
    with pytest.raises(RuntimeError) as raised:
        call()
    assert str(raised.value) == (
        f"spidder.{name}() is a compile-time declaration and cannot be called at run time. "
        "Run the app with `spidder dev`, or build it with `spidder build`, instead of "
        "running it with Python."
    )
