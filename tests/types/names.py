"""What Pyright knows of each name `fetch` and a sender give. mypy can't: it
has no type for a tuple of three names or more. See uses.py."""

from spidder import fetch, post

rows, loading = fetch("/api/rows")  # type: ignore
more, more_loading, more_error, reload = fetch("/api/more")
more_loading.upper()  # type: ignore
more_error.upper()  # type: ignore
reload("now")  # type: ignore
send, sending, send_error = post("/api/rows")
send.cancle()  # type: ignore
