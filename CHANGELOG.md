# Changelog

What changed in each release of spidder on
[PyPI](https://pypi.org/project/spidder/). Install or upgrade with
`pip install -U spidder`.

## 0.2.0

Apps that talk to the world: run code over a component's lifetime, and load
data from a server. Neither needs a dependency list.

### Added

- **Lifetime functions**, as statements in a component body:
  - `on_mount(lambda: ...)` runs once the component is on the page.
  - `on_cleanup(lambda: ...)` runs when it leaves: hidden, its list row
    removed, or the app unmounted.
  - `every(seconds, lambda: ...)` and `after(seconds, lambda: ...)` are timers
    that start with their component and stop by themselves when it leaves.
- **`fetch(url)`**, unpacked into `data, loading, error`, plus an optional
  `reload` function:
  ```python
  user, loading, error = fetch(f"/api/users/{user_id}")
  ```
  When the URL reads state, changing that state fetches again. A superseded
  request is cancelled and a late answer to it ignored, leaving the page
  cancels the request, and a URL of `None` fetches nothing.
- **Three components in `spidder.ui`:**
  - `Spinner(label)` shows that something is loading, with an accessible
    status.
  - `Toast(message, on_close, seconds, tone)` is a message that closes itself.
  - `AsyncView(loading, error, children)` shows a Spinner while loading, an
    Alert on error, and the content once it has arrived: the three values
    `fetch` gives.
- **A list of elements passed positionally**, `ul([li("a"), li("b")])`, now
  works like `children=[...]`.
- `spidder explain` labels fetched values and shows what triggers a refetch.
- Example: `examples/team.py`, a list from a server, a clock, and details on
  click.

### Changed

- `spidder.ui`'s `Button` takes the width of its label instead of stretching
  across a column.

### Fixed

- Using an element as a value (`len(li("x"))`) said `li()` was an unsupported
  builtin. It now says that `li(...)` makes an element, and where it can go.

## 0.1.0

The first release.

- Components built once, with no reruns: state, props, callbacks,
  `children`, conditionals, keyed lists, dynamic attributes, forms and event
  values, and components imported from other files.
- `spidder.ui`, a component library: Button, Badge, Card, Stack, TextField,
  Checkbox, Switch, Select, Tabs and Alert.
- `spidder new`, `spidder dev` (live reload) and `spidder build` (one
  minified bundle, with Tailwind's CSS made automatically).
- `spidder explain`: every live value and what it updates.
- Wheels for Linux, macOS and Windows.
