# Changelog

What changed in each release of spidder on
[PyPI](https://pypi.org/project/spidder/). Install or upgrade with
`pip install -U spidder`.

## 0.3.0

Apps that save, and Python that just works: send data to a server, write
everyday Python in components (checked against CPython itself), and name
values worked out from state, with no dependency lists.

### Added

- **`post`, `put`, `patch` and `delete`**, which give a function that sends
  and the values that follow it:
  ```python
  create, creating, error = post("/api/todos", then=reload)
  create({"text": text})
  ```
  A dict or list body is sent as JSON, a string as text. While a request is
  out, further calls are ignored (a double-click sends once). `then=` runs
  after success, with the server's answer. The URL is read when the function
  is called. Leaving the page cancels the request.
- **`headers=` and `credentials=`** on `fetch` and the four functions above.
  Headers that read state, such as a sign-in token, fetch again when they
  change.
- **`spidder dev --api URL`** forwards `/api/...` requests to your backend,
  so a server on another port works without cross-origin setup. Also
  `api = "..."` under `[tool.spidder]`.
- **Everyday Python**, behaving as CPython does, errors included:
  - arithmetic `-`, `*`, `/`, `//`, `%`, `**` and unary `-`; `*` repeats
    strings and lists;
  - builtins `range`, `enumerate`, `zip`, `min`, `max`, `sum`, `abs`,
    `round`, `str`, `int`, `float`, `bool`, `any`, `all`;
  - string methods (`strip`, `split`, `join`, `replace`, `title`, …) and
    dict methods (`get`, `keys`, `values`, `items`);
  - slices (`xs[1:]`, `s[::-1]`) and computed indexes (`xs[i]`, `d[key]`);
  - unpacking in loops: `for i, todo in enumerate(todos)`;
  - format specs in f-strings: `{price:,.2f}`, `{n:05d}`, `{x!r}`.
- **Constants and helper functions** at the top of a file, usable in its
  components and importable from other files:
  ```python
  TAX = 0.2

  def money(amount, places=2):
      rounded = round(amount, places)
      return "$" + f"{rounded:,.2f}"
  ```

- **Computed values**: a plain assignment in a component body,
  `total = sum([i["price"] for i in items])`, is a live value. It is
  recalculated once when what it reads changes, before anything that shows
  it, and what shows it is written only if the result is different. No
  dependency list. `spidder explain` shows it as "computed", with the
  values it reads wired to it.

- **A setter can be passed where a callback goes**, when there is a value
  to give it: `input(on_input=set_text)`, `select(on_change=set_size)`,
  `Picker(on_pick=set_size)`, `post(url, then=set_user)`. On `on_click`,
  which gives no value, it is an error that shows the lambda to write.

### Changed

- `fetch(url, then=...)` explains that `fetch` needs no `then=`, and how to
  reload after saving. Other unknown keywords list only what that function
  takes.
- `spidder explain` shows an unpacked list row by the names written,
  `i, item`, not an internal name.
- An import that names nothing in the other file now says "`ui` defines no
  `Badg`" (it can be a helper or a constant, not only a component).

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
