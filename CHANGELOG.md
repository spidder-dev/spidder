# Changelog

What changed in each release of spidder on
[PyPI](https://pypi.org/project/spidder/). Install or upgrade with
`pip install -U spidder`.

## 0.24.12

Copy text with one line, and no JavaScript file. No working code needs to
change.

### Added

- **`clipboard()`** gives a function that copies text, whether it just copied,
  and the error:

  ```python
  copy, copied, error = clipboard()

  button("Copied!" if copied else "Copy", on_click=lambda: copy("pip install spidder"))
  ```

  `copied` is True for two seconds after it worked. `error` says when the
  browser refused, or that the page needs `https://`, as browsers give no
  clipboard to a plain `http://` page. In `spidder test`, `screen.copied` is
  the text last copied. The README has a section, "Copying text".

### Fixed

- **A name given twice in a component no longer leaves the page blank.** One
  that nothing reads, such as `_`, can be used as often as you like:
  `users, _, _ = fetch("/api/users")`, then `teams, _, _ = fetch("/api/teams")`.
  One that something reads is an error at its line, which suggests another
  name. `spidder check` used to find nothing wrong.

## 0.24.11

Show an answer while it is still arriving: an AI's reply, a deploy's log, the
progress of a long job. No working code needs to change.

### Added

- **`stream="text"`** on `fetch`, `post`, `put` and `patch` gives the text so
  far. It starts as `""` and grows, and the page follows it:

  ```python
  ask, asking, error, answer = post("/api/chat", stream="text")
  ```

  `ask.cancel()` stops it and keeps the text so far. If the connection drops
  part-way, `error` says so and the text stays. `then=` runs once, at the end,
  with the whole text. The server needs nothing from spidder: FastAPI's
  `StreamingResponse` is enough.
- **`stream="jsonl"`** reads one JSON value on each line, and gives a list that
  grows. A long job can say how far it is. A line that isn't JSON stops it, and
  `error` says which line.
- **`mock_fetch(pieces=[...])`** answers in pieces in `spidder test`. `delay=` is
  the wait before the first piece, `every=` the wait between two, and
  `cut_off=True` loses the connection after the last, to test what the app says
  then.

The README has a section, "Showing an answer as it arrives". An app that
doesn't use `stream=` doesn't get the code that reads the pieces.

### Changed

- **`async def` and `await` in a component say what to write instead**: `fetch`
  to load, and `post` to send. The message only said they weren't supported.
- **The error for a mistyped name is short.** When it can say which name was
  meant, it no longer lists every other one, and a long list stops after 12.

## 0.24.10

Two places where `|` and `&` didn't do what Python does. No working code needs
to change.

### Fixed

- **`|` joins two dicts**: `style=BASE | {"margin": 8}`. It compiled without a
  problem, and then stopped the page. It gives a new dict, where the second
  one's values win, and works with a `Counter` or a `defaultdict` as in Python. A
  helper can change the dict it made: `mine = {"a": 1} | more`, then
  `mine["b"] = 2`.
- **An empty `a & b`, `a | b` or `a ^ b` of two sets is false.** In a helper
  that is given its sets, `"some" if a & b else "none"` said `some` for two sets
  that share nothing, with no error. If your app has a helper like this, it gives
  Python's answer now.

## 0.24.9

Style an element with a Python dict, for apps without Tailwind classes. No
working code needs to change.

### Added

- **`style=` takes a dict**: `style={"color": "red", "padding": 16}`. It was
  written into the page as text, and styled nothing. Names can be spelled
  `border_radius`, `"border-radius"` or `borderRadius`, and a plain number is in
  pixels where CSS wants a length. Keep a style in a constant and add to it,
  `style={**CARD, "background": "white"}`, or make one from state, and it changes
  with the state. A value from a visitor can only set the property it is given
  for. A string works as before. The README has a section, "Styling without
  Tailwind".
- **`spidder check`, `dev`, `build` and the editor warn about a misspelled name
  in `style={...}`**, and say which one was meant. A browser leaves out what it
  doesn't know, and says nothing:

  ```text
  warning: app.py:6: CSS has no property `colr`, did you mean `color`?
  ```

  It is only a warning: every app still builds. The editor has a quick fix, and
  its code in `--json` is `unknown-style`.

## 0.24.8

A warning for a page that starts with the wrong component. No working code
needs to change.

### Added

- **`spidder check`, `dev`, `build` and the editor warn when a page starts with
  a component that was probably not meant.** A page starts with the last
  component in the app's file. With `App` first and `Field` below it, the page
  showed only a `Field`, or nothing at all, and nothing said why:

  ```text
  warning: app.py:11: the page starts with `Field`, the last component in this file, not with `App`. Put `App` last
  ```

  A last component that needs a value which nothing gives it, such as
  `Card(title: str)`, gets a warning too. It is only a warning: every app
  still builds, and starts with the same component as before. Its code in
  `--json` is `wrong-start`.

### Docs

- The README says that the page starts with the last component in the file. It
  said that components can be in any order, and its example of a `Router` had
  `App` first. `AGENTS.md`, the guide for AI tools, says it too: `spidder agents`
  brings it to a project you already have.

## 0.24.7

`saved_state()` keeps a value in the browser between visits, and a misspelled
class name gets a warning. No working code needs to change.

There is no 0.24.6 on PyPI: its release never finished, and what it had is here.

### Added

- **`saved_state()`: state the browser remembers.** It works as `state()` does,
  in a component or at the top of a file, and the value is still there after a
  reload or on the next visit. The app's other open tabs follow a change:

  ```python
  name, set_name = saved_state("name", "")
  ```

  The first argument is the name it is kept under, written out in quotes, and
  every component that asks for one name shares one value. It keeps text,
  numbers, booleans, `None`, and lists and dicts of them; anything else is an
  error that says so. Values belong to the project's `name`, so two apps on
  `localhost:8000` don't mix. In `spidder test`, each test starts with nothing
  kept.

  It is one browser on one device, readable by anyone who uses it: not a place
  for a password or a token. A pre-rendered page shows the starting value until
  the app runs. More in the README, under "State the browser remembers".

- **`spidder check`, `dev`, `build` and the editor warn about a class name that
  gives no style**, and say which one was meant. Until now `bg-bleu-500` built
  without a word, and the element had no background:

  ```text
  warning: app.py:12: Tailwind has no class `bg-bleu-500`, did you mean `bg-blue-500`?
  ```

  It reports a name that is one slip from one of Tailwind's, and a name with a
  `:` that Tailwind has no style for, such as `dm:h-12`. Your own names, such as
  `row` or `btn-primary`, get no warning. In an editor the whole name is
  underlined, with a quick fix.

  It is only a warning, and every app still builds. Its code in `--json` is
  `unknown-class`. With `SPIDDER_TAILWIND` set there is no such warning, since
  that Tailwind may have other classes.

## 0.24.5

The package is half the size. No working code needs to change.

### Changed

- **The package is 5 to 6 MB**, in place of 10 to 11, so installing and
  upgrading download half as much. It is smaller than 0.24.3's too, from before
  Tailwind was inside. Installed on Linux, its programs take 13 MB in place of
  25.
- **`spidderc`, the old name of `spidder`, is a small program that starts it.**
  It was a second copy of the whole program. Scripts that use it work as before:
  the output, the exit codes and the arguments are the same, and stopping it
  stops `spidder`.

## 0.24.4

`spidder build` downloads nothing. The first build on a computer used to
download Tailwind's program, about 104 MB; now Tailwind is inside spidder. No
working code needs to change.

### Changed

- **A build makes its Tailwind CSS itself**, from the first one on, offline and
  behind a firewall too. It is the same CSS, byte for byte: 218 apps and
  126,193 class names were compared with Tailwind's own program, on Windows,
  macOS and Linux.
- **The way back**: if a build's CSS ever looks different, download
  [Tailwind's standalone program](https://github.com/tailwindlabs/tailwindcss/releases/tag/v4.3.5)
  and set `SPIDDER_TAILWIND` to its path. `spidder build` then runs it, as
  before. Please tell us too, in an issue.
- **The package is 3 to 4 MB larger**, about 11 MB, in place of the download.
- **Most builds take as long as before, or a little less.** One of a very large
  app takes longer: with 3,000 different class names, 0.3 to 0.7 seconds more, or
  up to 2 on an Intel Mac.

### Deprecated

- **`SPIDDER_CACHE_DIR` has no work left**, as it said where to keep the
  download. Using it warns, and changes nothing else.

### Good to know

- The downloaded program stays where it was until you delete it: the `spidder`
  folder in `~/.cache` on Linux, in `~/Library/Caches` on macOS and in
  `%LOCALAPPDATA%` on Windows, or the folder in `SPIDDER_CACHE_DIR`.
- Installing spidder from source, as pip does on Alpine, compiles more: 1 to 2
  minutes longer.

## 0.24.3

Clearer errors: when code changes a value in place or calls a builtin wrongly,
what the error says to write is now right for that value. No working code needs
to change.

### Added

- **`list()` with nothing in it** is a new, empty list, as in Python.

### Changed

- **A builtin called wrongly says what it takes**: "`len()` takes 1 argument(s),
  found 2". `len`, `list`, `reversed` and `sorted` said they weren't supported.
- **A component run with plain Python names the commands to use**:
  `spidder dev` and `spidder build`. The error named `spidderc`, spidder's old
  name.

### Fixed

- **What an error suggests fits the value.** For a change such as `.pop()`,
  `.clear()` or `.update()`, a dict stays a dict and a set stays a set.
  `totals.clear()` on a dict suggested `[]`; it is `{}` now. In a function, a
  parameter's type counts too: with `prices: dict`, the copy to make is
  `{**prices}`.
- **`.pop()` suggests leaving out an item by its place**, as `pop` does:
  `items[:-1]` for `items.pop()` and `items.pop(-1)`, and `items[1:]` for
  `items.pop(0)`. It suggested leaving out an item by its value.

## 0.24.2

A test that is right no longer fails now and then: `spidder test` had three
ways to look at the page at the wrong moment, most often on a busy machine. And
before a later version removes something, spidder now warns at each line that
uses it. No working code needs to change.

### Added

- **A warning before anything is removed.** When a name, an argument, a setting,
  a command or an option is on its way out, `spidder check`, `dev`, `build` and
  `test` say so wherever your app uses it, with what to write instead. An editor
  strikes it through and offers the new name, and `spidder check --json` gives
  it the code `deprecated`. Nothing is on its way out today.

### Fixed

- **A `mock_fetch(delay=)` answer comes only when the test waits for it**, in a
  `find` or a `wait`. The delay ran on real time, so on a busy machine the
  answer could arrive before the test had seen the page loading. With
  `delay=0.3`, `wait(0.2)` now never brings it and `wait(0.1)` after it always
  does.
- **A test waits until an answer or a picked file has been read**, however long
  the browser takes. A test of `read_text()`, or of an app that fetches, could
  look at the page too early, most often in Firefox.
- **A photo, a video or a sound that really loads during a test isn't heard.**
  Only `fire()` says what they did, so a test of `on_load=` no longer depends on
  whether the file loads before the test ends.

### Docs

- [STABILITY.md](https://github.com/spidder-dev/spidder/blob/main/STABILITY.md)
  has a promise for the time before 1.0 too: a release warns, and a later minor
  release makes the change, at least 30 days after. It says what is exempt.
- [docs/PUBLIC.md](https://github.com/spidder-dev/spidder/blob/main/docs/PUBLIC.md)
  lists every name, argument, command, option, setting and problem code that
  apps, scripts and editors use.

## 0.24.1

Text that Python shows and spidder left out is back: a plain string written
next to an f-string was missing from the page, without a word from
`spidder check`. No working code needs to change. A number or a date given
where a component takes text now gets a warning.

### Added

- **`theme_choice()`** is what the visitor chose, `"light"`, `"dark"` or
  `"auto"`, also after a reload. `theme()` is still what the page shows, so
  only `theme_choice()` can tick a picker's Device option:
  `checked=theme_choice() == "auto"`.
- **A warning for a number or a date where a component takes text**, as in
  `Badge(count)` or `Stat(label="Orders", value=count)`. It says how to give it
  as text: `str(count)`, or `day.isoformat()` for a date. Most components show
  the value anyway, but `DatePicker(value=date(2027, 1, 5))` stops the page. A
  value spidder isn't sure of is left alone, and a component of your own can
  take both: `label: str | int`.

### Changed

- **`repr(e)` of a caught error names its class**, as in Python:
  `KeyError('price')`, where it was `'price'`. So does `f"{e!r}"`. `str(e)` and
  `f"{e}"` are as they were.

### Fixed

- **A plain string next to an f-string is part of the text.**
  `p("Total: " f"{n}")` showed only the number, and
  `className="grid " f"{color}"` lost `grid`. The same went for constants,
  functions and handlers.
- **`f"{n=}"` shows its `n=`**: `n=2`, where it showed `2`.
- **A function that reads `theme()` follows it.** A view that shows
  `caption()`, a function at the top of a file that reads `theme()` or
  `theme_choice()`, now updates when the visitor changes the theme.
- **A string over several lines is the same on Windows.** In a file saved with
  Windows line endings, each line break in it was two characters. It is `\n`
  now, as in Python.
- **Several first builds can run at once.** Each downloads Tailwind to its own
  file. They shared one before, and most of them failed.

### Docs

- The README says which `on_mount` runs first: a parent's, then its
  children's in the order of the page. `on_cleanup` goes the same way.

## 0.24.0

Click a part of your page and see which line of your Python makes it. On the
page `spidder dev` serves, press Alt+X and click: a box says what changes that
part, and opens the line in your editor. spidder's docs are now in the program
too, for you and for an AI tool that writes your app. No working code needs to
change.

### Added

- **From the page to your Python.** In `spidder dev`, press Alt+X (Option+X on
  a Mac), then click any part of the app. A box names the line that makes it
  and says, for example, "Greyed out because `count` is `0`". **More** shows
  the values it uses, what they are now and which buttons change them. **Open
  in editor** opens the line in VS Code. The page looks as usual until you
  press the shortcut, and a built app holds none of it.
- **`inspect` and `editor` settings** under `[tool.spidder]`:
  `inspect = "alt+i"` for another shortcut or `false` for none, and
  `editor = "cursor"` for another editor: Windsurf, Zed, PyCharm and others by
  name, any other by its own link. `SPIDDER_EDITOR` is each developer's own
  choice and comes before the project's.
- **`spidder docs`** prints the docs of the version you have, without a
  network. `spidder docs forms` is a page, `spidder docs Select` a component's
  parameters, and any other word finds the pages that mention it.
- **A guide for AI tools.** `spidder new` also writes `AGENTS.md`, a short
  guide that Claude Code, Cursor and others read, and a `CLAUDE.md` that points
  to it. `spidder agents` adds them to a project you already have, and brings
  spidder's part up to date after an upgrade. What you wrote in them stays.

### Fixed

- **A comment after a setting** under `[tool.spidder]` is no longer read as
  part of it. `inline = false  # why` was ignored without a word, and
  `base = "/docs/"  # why` stopped the build. If you have such a line, it takes
  effect now.

## 0.23.9

Pages for a FastAPI backend, with its own names and types. `spidder api` reads
the backend's description and writes `api.py`: a type for each model, and a
function for each route's address. spidder then warns about a field that the
backend doesn't have. No working code needs to change, but the text of two
errors did: see Changed.

### Added

- **`spidder api openapi.json --out web/api.py`** writes the types and
  addresses of a FastAPI backend, for pages to import:
  `fetch(list_products_url(search="lamp"))`. `spidder api backend.main:app`
  reads them from the app itself, which runs the backend's code. With
  `--check` it fails in CI if the file isn't current. A field with a default is
  always there in what a page reads, `Product`, and can be left out of what it
  sends, `ProductInput`. The description isn't trusted: only types and
  addresses on your own server get into the file, never a default's value, a
  header or a key, and it is read back before it is written.
- **A warning for a field that a type doesn't have.** After
  `product: Product | None = data`, a page that reads `product["stock"]` gets
  "`Product` has no field `stock`, did you mean `in_stock`?" in
  `spidder check`, `dev`, `build` and the editor. A field that may be missing
  is never marked, and nor is anything spidder isn't sure of.
- **`api-path = "/shop"`** in `pyproject.toml`, for a backend at a path other
  than `/api`. `spidder dev` forwards what is under it, and `spidder api` puts
  it in the addresses.
- **`TypedDict` written as a call**, `TypedDict("Order", {"unit-price": int})`,
  for keys that aren't Python names, and `NotRequired` and `Required` keys.

### Changed

- **An address that raises a `ValueError` is the page's `error`.** With
  `fetch(f"/api/products/{int(id)}")` at `/products/abc`, `error` says that
  `abc` isn't a number, and nothing is requested. It went to
  `Router(error=...)` before. A button that sends to such an address no longer
  stays "sending" for good.
- **A refused form says which field it is about**:
  `422 Unprocessable Content: email: Field required`, where it said
  `Field required` alone.
- **A request that finds no backend says what to set.** In `spidder dev`,
  `error` names the setting that is missing, `api` or `api-path`.

### Fixed

- **Editors no longer mark right code**: `reload` from `fetch`, the server's
  answer from `post`, `put`, `patch` and `delete`, and `key=` on a component.
  `loading`, `error` and `reload` have their own types too.
- **A function that returns `fetch(...)` gets a clear error**, which says to
  call it in the component.
- **Control characters in an error or a warning** are shown as their numbers,
  so a name from somebody else's data can't act in your terminal.

## 0.23.8

Charts and a `DataTable` that work together: people press a bar to see the
rows behind it, and your server adds up the bars. spidder now needs spidder-ui
0.15.5, so `pip install -U spidder` brings it. No working code needs to
change.

### Added

- **`table_route` adds up the bars of a chart.** `?format=chart&x=status&y=total`
  answers with the `total` of each `status`, over every row that matches the
  search and the filters, and dates go together by day, week, month or year.
  Only the columns you list can be asked for. `table_chart` does that for
  another web framework.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.15.5**, and spidder needs
  `spidder-ui>=0.15.5`. `DataChart` is a bar chart that goes with a
  `DataTable`: pressing a bar shows its rows in the table, and the bars follow
  the table's search and filters. `BarChart` takes `on_pick`, for bars people
  can press in a chart of your own numbers.

## 0.23.7

People can hide the columns of a `DataTable` that they don't need. A search
and a downloaded file then leave them out. spidder now needs spidder-ui
0.15.4, so `pip install -U spidder` brings it. No working code needs to
change.

### Added

- **The server's part of hiding columns in a table.** `table_route`,
  `table_page`, `table_csv` and `table_keys` take `hide=email,phone` in the
  address: a search skips those columns, and a downloaded file leaves them
  out. The rows still have them.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.15.4**, and spidder needs
  `spidder-ui>=0.15.4`. `DataTable(hide_columns=True)` puts a Columns button
  above the rows, for people to show only the columns they need, and
  `"hidden": True` starts a column hidden. With `link=True` the page's link
  keeps the choice. In that link, the filter of a column called `hide` is now
  `filter.hide`, as `hide` is a word of the table's own.

## 0.23.6

People can pick rows in a `DataTable` and act on all of them with one button.
spidder now needs spidder-ui 0.15.3, so `pip install -U spidder` brings it.
Also, back and forward keep their place in a site that shows a spidder table
in its own pages. No working code needs to change.

### Added

- **The server's part of picking rows in a table.** `table_route` and
  `table_page` take `pick=order` in the address: the column that tells the
  rows apart. They check that it does, among all the rows, so that marking
  one order as paid can't mark another. `?format=keys&pick=order` answers
  with every row that matches, up to `table_route(..., pick_all=10_000)`, and
  `table_keys` does that for another web framework.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.15.3**, and spidder needs
  `spidder-ui>=0.15.3`. `DataTable(pick="order", actions={"Mark as paid":
  "/api/orders/paid"})` puts a box to tick in each row, and a button that
  sends the picked ones to your route in one request. It can ask "Are you
  sure?" first, and "Pick all 312" picks every row that matches.

### Fixed

- **Back and forward keep their place in a site that isn't spidder's.** A
  component that reads the address, such as `DataTable(link=True)`, switched
  off the browser's memory of where each page was scrolled. In a site made
  with React or Next.js, going back then landed at the top of the site's
  other pages, even after the component was gone. spidder now leaves back and
  forward to the browser. In a spidder app they return to the same places as
  before, and so does a reload.

## 0.23.5

A table can keep its view in the page's link: `DataTable(link=True)`. spidder
now needs spidder-ui 0.15.2, so `pip install -U spidder` brings it, with fixes
to the charts. No working code needs to change.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.15.2**, and spidder needs
  `spidder-ui>=0.15.2`. `DataTable(link=True)` keeps what it is showing in the
  page's link, so a refresh, the back button and a copied link return to it.
  Charts are fixed on phones, with the keyboard and in dark mode: a tapped
  value stays, focus shows a ring, and the active cell or dot stands out.

## 0.23.4

Two changes to addresses, for the view of a `DataTable` in the page's link,
which comes next: an address can change without the page scrolling, and an app
that reads its query keeps its links to other pages. No working code needs to
change.

### Added

- **`navigate("?page=2", scroll=False)`** changes the address and leaves the
  page where it is. Until now every new address started at the top, so a
  list halfway down a page made the screen jump when it turned to its next
  page. Going back still returns to where the page was.

### Fixed

- **Links to other pages work in an app with no `Router` that reads the
  query.** With `_, query = location()`, a click on `a("Log out",
  href="/logout")` changed the address and showed nothing new. Now the
  browser loads the page. Links in an app with a `Router`, or with a
  component that reads the path, change the page in place, as before.

## 0.23.3

Small charts in a table's cells, beside the numbers they explain: a line, bars
or progress in each row of a `DataTable`, from lists of numbers that
`table_route` now sends as numbers. spidder now needs spidder-ui 0.15.1, so
`pip install -U spidder` brings it. No working code needs to change.

### Added

- **Lists of numbers in a table from your server** (#341): a column that holds a
  list of numbers in each row, such as a customer's sales month by month, is
  sent as numbers, for a small chart, with the type `numbers`. It was sent as
  text: `"[2150, 2300]"`. It can't be sorted or filtered: asking for that gets
  a 422 that says so.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.15.1**, and spidder needs
  `spidder-ui>=0.15.1`. `DataTable` draws small charts in its cells: a column
  with `"chart": "line"` or `"bars"` draws a list of numbers, and `"progress"`
  one number out of 100. `ChartCell` draws the same in a `Table`.

### Fixed

- **A column of numpy arrays no longer stops the app** (#341). That is what the
  lists in a Parquet file are once pandas reads it, and `table_route` failed as
  the app started, with "can only convert an array of size 1 to a Python
  scalar". An array is now a list like any other.
- **A lambda that gives `None` after `or` gives `None`** (#343). In
  `Table(..., cell=lambda row, key: cell(row, key) or (Badge("New") if row["new"]
  else None))`, where `cell` is the component's own prop, a cell for which both
  give `None` stayed empty. Now the table shows its own there, as Python would.
  `cell(row, key)` alone, `cell(row, key) or other(row, key)` and
  `cell(row, key) if cell else None` had the same fault, and are fixed too.

## 0.23.2

More for tables of data that stays on your server: `table_route` can add up
number columns, and `DataTable` has filters by column and a row for those
totals. More mistakes also get an error that says what to write instead.
spidder now needs spidder-ui 0.15.0, so `pip install -U spidder` brings it.
No working code needs to change, but a misspelled event such as `on_clik=`,
which built and never ran, now stops the build.

### Added

- **Totals for a table's number columns** (#331): `table_route(app, "/api/sales",
  df, columns=["order", "total"], totals=["total"])` answers with
  `"totals": {"total": 1043221.5}` beside the rows: the sum over every row that
  matches the search and filters, not only the page. Prices add up to the cent,
  where pandas' own sum can end in `.4899999999`. `table_page` takes it too.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.15.0**, and spidder needs
  `spidder-ui>=0.15.0`. `DataTable` has filters: a column with
  `"filter": ["Open", "Paid"]`, or `"filter": True` for numbers, dates and
  true or false, gets a place in a panel above the rows. It also shows the
  totals the server sends, in a row under the others.
- **A misspelled event on an element is an error** (#322). `on_clik=`,
  `on_double_click=` and `on_mouse_enter=` built, but listened for events the
  browser never fires, so the handler never ran. Now the build stops and
  names the event that was meant, such as `on_click`. Any other name is still
  an event of your own, and a component's props are as before.
- **The next page of a sorted or searched table comes at once.**
  `table_route` sorted, searched and filtered its data again for every page.
  Now it remembers the last few orders of a DataFrame or a list, which it
  reads once: with a million rows, page 2 of a table sorted by name takes
  the server 3 ms, not 1 s. A function's data is still read, and sorted, for
  each request.

- **More errors say what to write instead:**
  - `focus()`, `navigate()`, `set_theme()` or `title()` on a line of a
    component's body (#195).
  - A function outside a component that sets shared state, and a handler that
    calls it (#196).
  - `Router(error=...)` with a page whose parameter isn't `message`, and an
    error or not-found page that is called, not named (#197).
  - `@js("localStorage")` and other browser objects, and a `data:` URL (#200).
  - `time.sleep()`, wherever it is written (#204).
  - A `def` handler that takes a value its event doesn't give (#227).

### Fixed

- **A component's own `def delete` can be called in a handler** (#187), and
  one named `post`, `put`, `patch`, `fetch` or `read_text`. It was taken for
  spidder's request of that name.
- **Using a Python package in a component's file says what's wrong.**
  `pd.read_csv("sales.csv")` was answered with a list of text methods. Now
  the error says that pandas can't run in the browser, and to use it on your
  server and get the data with `fetch()`. The same goes for any package or
  module spidder doesn't compile, such as numpy, requests or `os`. An import
  that is used only in type hints still builds.
- **A filter for missing values finds the result of 0 ÷ 0** (#331). In a pandas
  `Float64` column, before pandas 3, `table_route` sent it as missing but the
  filter left it out.

## 0.23.1

`DataTable` in `spidder.ui`: the table that shows what 0.23.0's
`table_route` answers. spidder now needs spidder-ui 0.14.0, so
`pip install -U spidder` brings it. No app code needs to change. One thing
looks different: a missing value in a `Table` is "–", where it said "None".

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.14.0**, and spidder needs
  `spidder-ui>=0.14.0`. `DataTable("/api/sales", label="Sales")` shows what
  `table_route` answers: a page at a time, sorted by clicking a header, with
  a search box (`search=True`) and a Download button (`download=True`). A
  `Table` column can have a `format`, and a missing value shows as "–".

## 0.23.0

Tables of data that stays on your server. `spidder.server` answers a table's
requests from a pandas DataFrame, a page at a time, and `download()` saves a
file from the server with a sign-in token. Handlers and callbacks also work
in more places. No app code needs to change: `pip install -U spidder`.

### Added

- **A dict can hold a function, and you can call it from there** (#299).
  `COLUMNS = [{"key": "total", "format": money}]`, then
  `column["format"](row["total"])`, where `money` is a helper of yours or
  one you import, or a lambda, `lambda value: f"{value}%"`. A lambda a
  component makes can read its state, and what it shows follows. Before,
  both were compile errors. Apps that don't use it ship nothing for it.
- **`spidder.server`, with `table_page`** (#301): one page of a pandas
  DataFrame or a list of dicts, sorted, searched and filtered as the address
  asks, to answer a table's request with. It sends only the columns you
  list. It runs on your server, with any web framework:

      @app.get("/api/sales")
      def sales(request: Request):
          return table_page(df, request.query_params, columns=["order", "total"])

- **`table_route`, the same in one line for FastAPI** (#305). It checks the
  columns as the app starts, answers a request it can't serve with a 422
  that says why, and takes your login check:

      table_route(app, "/api/sales", df, columns=["order", "total"], dependencies=[Depends(signed_in)])

- **A table's rows as a CSV file** (#308): `?format=csv` on a
  `table_route`, or `table_csv` in a route of your own. It has every row
  that matches the search and filters, in the order asked, up to 100,000.
  It opens in Excel with accents right, and text someone typed can't run as
  a formula.
- **`download()` saves a file from the server** (#317), with the headers a
  link can't send, such as a sign-in token's:

      save, saving, error = download("/api/sales.csv", headers={"Authorization": f"Bearer {token}"})
      button("Download", on_click=save, disabled=saving)

  It works as `post` does. An error saves nothing and says why. The file is
  called what the server says, or the end of the URL, or `name=`. An app
  that doesn't use it doesn't ship it, and an app's own `download()` stays
  its own.
- **`every`, `after`, `on_mount` and `on_cleanup` take a function by name**
  (#189): `every(1, tick)`, as well as `every(1, lambda: tick())`.
- **An optional callback prop can be tested in a handler** (#205):
  `if on_open:` or `if on_open is None:`, before calling it. The view takes
  `on_open is None` too.
- **A JavaScript function can call a handler of yours** (#203), where its
  parameter is annotated `Callable`: a lambda,
  `watch_clicks(el, lambda n: set_clicks(clicks + n))`, or a `def` by name.
  Before, it could only be given a setter.
- **A component's callback prop takes `upload.cancel`** (#192), as an
  element's event does: `Button("Cancel", on_click=upload.cancel)`.

### Changed

- **`after()`, `every()`, `on_mount()` and `on_cleanup()` in a `def` handler,
  or under an `if`, say where they go** (#188), and how to start a timer
  after a click.
- **`location()` outside a component's body says where it goes** (#185).
- **Importing `spidder.server` in a component's file is an error** (#303)
  that says where it belongs: it runs on your server, and a component gets
  the data with `fetch()`. `spidder lsp` leaves your server's own files
  alone.

## 0.22.2

spidder.ui's dark look, and `ThemeToggle()`. spidder now needs spidder-ui
0.13.0, so `pip install -U spidder` brings it, where before it kept an
installed 0.12. No app code needs to change, and light pages look as
before.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.13.0**, and spidder needs
  `spidder-ui>=0.13.0`. Every component has a dark look, shown when the
  page is dark, and `ThemeToggle()` is a ready-made switch: a moon on a
  light page, a sun on a dark one. Light looks as before.

## 0.22.1

One fix for restyling a component on a dark page, ahead of spidder-ui's
dark styles, which need it. No app code needs to change:
`pip install -U spidder`.

### Fixed

- **`className=` replaces a component's dark look too** (#288). A class of
  yours with no `dark:` is meant for both themes, so
  `Card(className="bg-amber-50")` now stays amber on a dark page instead
  of turning the component's dark grey. A `dark:` class of yours,
  `dark:bg-amber-950`, replaces only the dark one, as before.

## 0.22.0

Dark mode. A page can now be shown light or dark, and its visitor can
choose: `set_theme("dark")` in a handler, `theme()` to read it, and
Tailwind's `dark:` classes for the look. The choice is kept for the next
visit and applied before the page is drawn, so a dark page never flashes
white. Pages stay light unless the app says otherwise.

### Added

- **Dark mode** (#282). `theme()` is `"light"` or `"dark"`, and what reads
  it follows it. `set_theme("light" | "dark" | "auto")` in a handler shows
  it at once and keeps it in the browser, for this app, so the next visit
  starts in it; `"auto"` follows the device while the page is open, and
  the app's other tabs follow a choice. A short script at the top of each
  page's head, from `spidder build` and `spidder dev`, sets `data-theme`
  and CSS `color-scheme` on `<html>` before the first paint.
- **The `theme` setting**: `theme = "auto"` (or `"dark"`) under
  `[tool.spidder]` is what a page shows until its visitor chooses. Light by
  default; any other value is an error that names the three.
- **`render(App(), theme="dark")`** in `spidder.testing`. A test starts
  light otherwise, whatever the setting or the machine says.
- **The accent on a dark page** (#285). spidder.ui's default near-black
  accent turns near-white there, with near-black on it, so a primary
  button stands out; its soft and text shades are mixed against the dark.
  An `accent` setting keeps its colour in dark.

### Changed

- **`dark:` classes apply when the page shows dark**, set by `theme` or
  `set_theme()`, not whenever the device is dark. An app that used `dark:`
  to follow the device gets that back with `theme = "auto"`. An app that
  defines its own `theme` or `set_theme` (a state, a helper, a prop) keeps
  it: spidder's are used only where the app has none.

### Not yet

- spidder.ui's components have no dark styles yet; they come in a coming
  spidder-ui release. Images, logos and what `@js` widgets draw don't
  change with the theme.

## 0.21.0

Charts, in Python. `spidder.ui` now draws thirteen kinds, from
`BarChart` and `LineChart` to `Heatmap` and `ScatterChart`, with no
JavaScript library: a few KB each, in the pre-rendered page, so they show
at first paint. Each has a table of its numbers, and arrow keys that read
it to a screen reader. spidder-ui 0.12.0 is built in.

### Added

- **Charts in `spidder.ui`**, with spidder-ui 0.12.0 built in: `BarChart`
  (across, stacked or side by side), `LineChart`, `AreaChart`, `Stat` and
  `Sparkline`, `SegmentedBar`, `Donut`, `Histogram`, `Waterfall`,
  `FunnelChart`, `GoalBars`, `Heatmap` and `ScatterChart`. They're
  written in Python with no JavaScript library, a few KB each, and drawn
  in the pre-rendered page, so they show at first paint. Each has a table
  of its numbers, tooltips on hover and focus, and arrow keys that read it
  point by point. `pip install -U spidder` brings spidder-ui 0.12.0.

## 0.20.7

A small page carries its stylesheet and code inside it, so a phone has
the app after one round trip instead of three. Long lists mount with less
work. And `VirtualList` scrolls in a `spidder test`, with spidder-ui
0.11.1 built in, while `scroll()` says so when a box can't scroll.

### Changed

- **Long lists mount faster** (#272): each row and each of its effects
  allocates less. On a 5,000-row list with the CPU slowed 4×, `mount()`
  takes 55.8 ms instead of 60.1 ms (median of 420), and holds 15,000 fewer
  closures. What the page shows and does is unchanged.
- **A small page holds its stylesheet and code** (#274). When a page stays
  under 14 KB gzipped with `styles.css` and the bundle written into it, the
  build writes them in, so a phone gets the app in one round trip instead
  of three. On a phone's network (150 ms, 1.6 Mbps, a 4× slower CPU), a
  200-row app pre-rendered paints at 460 ms instead of 756 ms and answers
  its first search at 829 ms instead of 1085 ms; without pre-rendering, it
  shows at 516 ms instead of 843 ms. A bigger page keeps the files apart,
  or takes only the stylesheet when that alone fits. `--split`, `@js`
  scripts and `--source-map` keep the bundle apart. `--no-inline`, or
  `inline = false` under `[tool.spidder]`, keeps both apart.

### Fixed

- **`scroll()` fails on a box that can't scroll** (#276), rather than doing
  nothing and letting the test go on. A test's page has no Tailwind, so a box
  whose `overflow-y-auto` is only a class shows all it holds and doesn't
  scroll there: the error says to put `overflow-y: auto` in its `style=`.
- **`VirtualList` scrolls in a `spidder test`** (#277): the built-in
  `spidder.ui` is spidder-ui 0.11.1, and spidder needs
  `spidder-ui>=0.11.1`. A test's page has no Tailwind, and `VirtualList`
  took what makes it scroll from classes, so `scroll(box, 400)` couldn't
  reach any row below the first screenful. It now puts them in its style,
  and looks the same.

## 0.20.6

spidder-ui 0.11.0 built in: `Page`, a whole page that looks finished
with no classes, and components that take their content by position, as
elements take their children. The examples are in the short form.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.11.0**, and spidder needs
  `spidder-ui>=0.11.0`. It brings `Page`, a whole page that looks
  finished with no classes: `Page("Team directory", TextField(...), ...)`
  gives the heading, the tab's title, a readable column and even spacing.
  And the components that hold content take it by position, as an
  element takes its children: `Card("Profile", TextField(...),
  Button("Save"))`. Their settings after the content are keyword-only
  now, so one passed by position after the content would show as text:
  pass it by name.
- **The examples are in the short form**: each element takes its children
  by position, with `className=` last, and spidder-ui's components take
  their content by position. `examples/parts.py` and `examples/tasks.py`
  write their own `Card` with `*children`. Each compiles as before.

## 0.20.5

Classes can go first, in brackets, for a big container whose layout
should read before what it holds: `div["flex gap-3"](...)`. The README's
first example and the app `spidder new` makes are in the short form. And
a pre-rendered page gets the project's title back once its own leaves.

### Added

- **Classes first, in brackets** (#264): `div["flex items-center gap-3"](...)`
  is `div(..., className="flex items-center gap-3")`, with the classes
  above what the element holds. Python allows no positional argument after
  a keyword, so with children in the call, `className=` comes last; the
  brackets put a container's layout on top. Any element takes them, with
  an expression too: `div["px-2 " + ("bg-red-50" if error else "")](...)`.
  The code is the same as with `className=`, and the class checks apply.
  Giving both, or more than one string (`div["a", "b"]`), is an error that
  says what to write, and so do brackets on a component
  (`Card["p-4"](...)`: components take `className=`) and brackets left
  uncalled (`div["flex"]`). A name the file binds itself, such as a
  parameter `b`, keeps Python's meaning: `b[0](x)` is indexing.

### Changed

- **The README's first example and the app `spidder new` makes use the
  short form** (#261): children straight in the brackets,
  `div(h1(...), button(...))`, with `className=` last. The README's
  counter is 8 lines instead of 15, then shown again with classes. The
  new app's welcome page and counter look exactly as before; the
  counter's code it shows is the short form too.

### Fixed

- **The project's title comes back on a pre-rendered page** (#262). When
  the last `page_title()` left, the tab went back to the title the page
  opened with, and a page pre-rendered under its own `page_title()` opens
  with that one: opened at `/about`, then moved to a page that names
  itself with none, the tab still said "About". Now it says the project's
  title, which such a page's HTML keeps in `<meta name="spidder-title">`.

## 0.20.4

Components take their content by position, as plain elements do:
`Card("Plan", p("a"), p("b"))`, with a `*children` parameter. The first
step to short apps that look finished; spidder-ui's components and a
`Page` come next. And two errors that say what Python would: a
parameter named twice, and a list spread into children.

### Added

- **Components take children by position** (#255). A `*` parameter such
  as `*children` takes the call's extra positional arguments, as in
  Python, and holds elements and text like `children`:
  `def Card(title: str, *children)` is called as
  `Card("Plan", p("Up to 5 people"), p("Email support"))`, the short form
  plain elements already had. A component can declare both,
  `def Stack(*items, children=None, gap="md")`, so `Stack(p("a"), p("b"))`
  and `Stack(children=[...])` both work and both stay valid Python for
  editors; the content by position comes first. As in Python,
  `children=` can't fill a `*children` parameter: the error says to pass
  them by position. `**kwargs` and `/` are still not supported in a
  component's signature.

### Fixed

- **A parameter named twice is a compile error**, as Python's "duplicate
  argument" is (#257). `def Stack(*children, children=None)` compiled
  before; now the error points at the second `children` and says to name
  the `*` parameter differently: `*items, children=None`. The same goes
  for a helper or a method, `def shout(text, text)`.
- **A list spread into children says to pass the list itself** (#257).
  `ul(*[li(n) for n in names])`, or `Card("T", *rows)` for a component
  with `*children`, got the general "spread a list inside a list"; now it
  says to drop the `*`: the list itself places each of its elements, in
  order.

## 0.20.3

`VirtualList` built in: spidder-ui 0.10.0, a long list that builds only
the rows in view. And three errors that now say what happened at
compile time, or work: a class from `@js`, `preview()` given every file,
and a callback prop given a call.

### Changed

- **The built-in `spidder.ui` is spidder-ui 0.10.0**, and spidder needs
  `spidder-ui>=0.10.0` (#250). It brings `VirtualList`: a long list that
  builds only the rows in view, so 5,000 rows cost what a screenful
  does. On a phone, the benchmark's 5,000-person list is usable in 1.0 s
  with it, against 2.2 s as a plain list. It reads `on_scroll`'s value,
  which came in 0.20.2.

### Fixed

- **A JavaScript class from `@js` is made with `new`** (#247). Calling
  Chart.js's `Chart` or Leaflet's `Map` from Python failed with "Class
  constructor cannot be invoked without 'new'"; calling a class now
  makes an object, as in Python, and a function is called as before.
- **`preview(files)`, given every file an input picked, fails to
  compile** (#244), showing `preview(files[0])`, and a preview for each
  file. It compiled, then raised `TypeError` once a file was picked.
- **A callback prop given a call says what happened** (#249):
  `Button("Back", on_click=go(step - 1))` calls `go` once, while the
  page is built, so the error says to wrap it in a lambda or call it in
  a `def`, as an element's event does. The general message lists a
  `def` of the component's too.
- **A `def` handler that changes a state in place says to call the
  setter** (#251). `lines.append(3)` in a `def` handler, on the
  component's state, now gets the words a lambda gets: build a new value
  and pass it to the setter. So do `draft[key] = value`,
  `draft[key] += value`, `del draft[key]` and `random.shuffle(rows)`,
  each with the new value to pass.

## 0.20.2

Pages pre-rendered by default, keeping what a visitor types before the
code loads; `spidder preview`, to try a build as a host serves it;
`on_scroll` that gives the scroll position, for lists that build only
the rows in view (spidder-ui's coming `VirtualList`); and two new checks
for state in handlers.

### Added

- **`spidder preview`** (#240) serves the built folder the way a host
  serves it: text files gzipped to a browser that accepts it, the app at
  its `--base` folder, a page's own HTML at its path and the app's page at
  any other. A plain file server such as `python3 -m http.server` sends
  files as they are, often several times larger, so a build looked slower
  there than on a host. It answers `Range` requests as hosts do (#241), so
  a video can be seeked. The README's tip to use one is gone.
- **`spidder build --precompress`** (#240), or `precompress = true`,
  writes a gzipped copy beside each text file (`app.js.gz`), for a server
  that sends such copies as they are, such as nginx with `gzip_static on`.
  Off by default: the hosts `--host` names compress by themselves.
- **`on_scroll` gives how far the element is scrolled** (#245), in pixels
  (its `scrollTop`), as `on_timeupdate` gives a video's time: a list that
  shows only the rows in view works out which those are from it. It gave
  nothing before.
- **`scroll(box, 400)` in `spidder.testing`** (#245) scrolls an element
  that scrolls, as a person would, so a test can check what its
  `on_scroll` does. The handler hears it once, as in a browser; past the
  bottom it stops there; a box already there hears nothing; an element
  with nothing to scroll fails the test, saying so.
- **A warning when a handler reads a state after calling its setter**
  (#242). A state is live, so after `set_count(count + 1)` the next read of
  `count` gives the new value, where a Python name would still hold the
  old one. `spidder check`, `spidder dev` and the editor say so
  (`read-after-set`), and how to keep the old value.

### Changed

- **Pages are pre-rendered by default** (#239). `spidder build` and
  `spidder deploy` write each page's HTML, made in a browser on your
  machine, whenever they find one, as `--prerender` did: a visitor sees the
  page before the JavaScript loads, and search engines and link previews
  read it. Without a browser, the build says so in one line and goes on as
  before. `--no-prerender`, or `prerender = false` under `[tool.spidder]`,
  turns it off; `--prerender`, or `prerender = true`, makes a build without
  a browser fail, and any other value is warned about. A build now takes
  longer by the time the browser takes, which its last line says; a browser
  that is installed but can't run is noticed at once, not after 60 seconds.
  **Every build now runs the app in a browser**: code that runs when a page
  shows, such as `on_mount`, a `fetch` from another site or an analytics
  call, runs on each build, and what it fetched then is in the saved HTML
  until the script loads. `--no-prerender` stops that.
- **`step += 1` on a state in a handler fails to compile** (#243), naming
  the setter to call: `set_step(step + 1)`. As Python scopes it, it made
  `step` a local of the function, so the handler failed with
  `UnboundLocalError` when it ran.
- **The gzipped sizes a build lists are measured by spidder itself**
  (#240), so they show on Windows too, which has no `gzip` program to
  measure with.

### Fixed

- **What a visitor types into a pre-rendered page before its code loads is
  kept** (#239). The app replaced the page's inputs with its own, empty
  ones, so a search typed early was lost. Now each value, tick and choice
  (of radios, the one picked) goes into the app's matching input as if
  typed there, so its `on_input` or `on_change` runs, and the focus and the
  cursor stay where they were. Inputs that show later, as with `--split`,
  are matched as they show.
- **A pre-rendered input shows the app's value** (#239). A value, tick or
  choice set from state was missing from the saved HTML: a `select` showed
  its first option until the app loaded.
- **A video in `public/` can be seeked under `spidder dev`** (#241). Its
  files were always sent whole, with `200`, and Chrome treats a video whose
  server ignores `Range` as one that can't be seeked: setting
  `currentTime` left it at 0. A `Range` request now gets `206` and just
  those bytes (`416` past the end), as on a host. `spidder test` serves
  `public/` the same way.
- **Captions, audio and fonts have their content types** (#241): `.vtt`,
  `.ogg`, `.wav`, `.m4a`, `.ttf` and `.otf` were sent as
  `application/octet-stream`.

## 0.20.1

A real page title and description for built apps, and spidder-ui 0.9.2
built in: `Image`, `AudioPlayer`, `VideoPlayer`, a placeholder for
`Select`, a close button for `Alert` and five more icons.
`pip install -U spidder` brings spidder-ui 0.9.2 with it.

### Added

- **A page title and description** (#236). Search results, link previews
  and the browser tab before the app loads read the page's HTML, which
  named every app `App`. Name it in `pyproject.toml`:

  ```toml
  [tool.spidder]
  title = "Team directory"
  description = "Find anyone on the team, by name or role."
  ```

  `spidder build` writes them as `<title>`, `<meta name="description">`
  and the Open Graph tags link previews read (`og:title`,
  `og:description`, `og:type`). `spidder dev` names the tab the same way.
  A value that isn't text in quotes is an error that says so.
- **Pre-rendered pages keep their own title.** With `--prerender`, a page
  that calls `page_title("Reports")` has `<title>Reports</title>`, and the
  same `og:title`, in its HTML.

### Changed

- **A built page is named after the project, not its component.** Without
  `title`, the title is `name` under `[project]` in `pyproject.toml`; with
  no `pyproject.toml`, the component's name, as before. An app that built
  with the tab `App` now shows its project's name.
- **`spidder new`** writes `title`, from the folder's name, and a
  `description` line to fill in.
- **The built-in `spidder.ui` is spidder-ui 0.9.2**, and spidder needs
  `spidder-ui>=0.9.2` (#231, #232, #235). It brings:
  - `Image`, `AudioPlayer` and `VideoPlayer`, and the `play`, `pause`,
    `volume` and `volume-off` icons;
  - `Select(placeholder=...)`, shown muted until something is picked;
  - `Alert(on_close=...)`, a "Dismiss" button;
  - the `external-link`, `eye`, `eye-off`, `menu` and `bell` icons, 46 in
    all.

### Fixed

- **An `option` with `value=""` made in a loop lost its value** (#233). The
  runtime set `value` as a property, and skipped it when it looked
  unchanged: an option with no value and no text yet reads `""`. The option
  then took its text as its value, so a select starting at `""` matched
  nothing and showed an empty box. An option's value is now set as an
  attribute.
- **`Select`'s placeholder showed an empty box** in spidder-ui 0.9.1, for
  the same reason. spidder-ui 0.9.2 fixes it in the component, so it works
  with spidder 0.20.0 too (components#95).

## 0.20.0

Images, video and audio: state now plays, pauses and seeks a video or an
audio, their events give the time, length and errors, `spidder test` can
say what a video did, and two new warnings catch an image without `alt=`
and a video that won't autoplay. Forty-one more HTML and SVG elements.
`pip install -U spidder`.

An app that doesn't use the new features builds to the same JavaScript as
with 0.19.1, apart from the fixes below. **Changed** lists what a test or a
build may now report differently.

### Added

- **Playback from state** (#211). `paused=`, `current_time=`, `volume=` and
  `playback_rate=` on a `video` or an `audio` say what it is doing, as
  `muted=` already did:

  ```python
  video(src="/talk.mp4", paused=not playing, current_time=at,
        on_play=lambda: set_playing(True), on_pause=lambda: set_playing(False))
  ```

  - `current_time` seeks only when it is more than a quarter of a second
    from where the media is, so `current_time=at` with
    `on_timeupdate=set_at` doesn't stutter.
  - When a browser refuses to start a video with sound before anyone has
    clicked, `on_error` hears why and `on_pause` follows, so a Play button
    goes back to Play.
  - `paused=` on a `div`, `autoplay=` together with `paused=`, and
    misspellings such as `current_tme=` are errors that say what to write.
- **Media and image events give values** (#209), as `on_input` gives the
  text:

  | Event | Gives |
  |---|---|
  | `on_timeupdate`, `on_seeking`, `on_seeked` | where it is, in seconds |
  | `on_loadedmetadata`, `on_durationchange` | its length: `None` while unknown, `inf` for a live stream |
  | `on_volumechange` | the volume, 0 to 1 |
  | `on_ratechange` | the speed |
  | `on_progress` | how far it has loaded |
  | `on_error` | what went wrong, in a sentence |
  | `img(on_load=...)` | the image's own size: `{"width": ..., "height": ...}` |

  A video with several `source`s reports an error only when the last one
  fails. A handler that takes no parameter, `on_timeupdate=lambda: ...`,
  still works.
- **Testing media** (#215, #219, #222, #226):
  - `fire(element, event, **values)` says what a video, an audio or an
    image did: `fire(talk, "timeupdate", current_time=61.5)`,
    `fire(photo, "load", width=800, height=600)`. `fire(video, "ended")`
    sends `timeupdate`, `pause` and `ended`, in a browser's order.
  - A found video or audio has `.paused`, `.current_time`, `.duration`,
    `.volume`, `.muted` and `.playback_rate`.
  - An app's own `paused=` and `current_time=` work in a test, so
    `click()` on a Play button can be checked with `.paused`.
- **Two warnings** (#217), printed by `spidder build`, `spidder dev` and
  `spidder check` without stopping the build:
  - `missing-alt`: an `img` without `alt=`, or an `area` link without one.
    Write what it shows, or `alt=""` for decoration.
  - `autoplay-with-sound`: a `video` or an `audio` with `autoplay=` and
    no `muted=`, which browsers won't start.
- **HTML and SVG elements** (#207):
  - Text: `i`, `b`, `u`, `s`, `q`, `dfn`, `var`, `samp`, `bdi`, `bdo`,
    `data`, `ruby`/`rt`/`rp`, `del_`, `hgroup`, `search`, `menu`.
  - Image maps: `map_`, `area`, with `usemap`, `coords` and `shape`.
  - SVG: `use`, `image`, `symbol`, `mask`, `pattern`, `marker`,
    `text_path`, `foreign_object`, `filter_` and twelve filter effects
    (`fe_gaussian_blur`, `fe_drop_shadow` and others).
  - `crossorigin` and `fetchpriority` on images and media.
  - `del`, `map` and `filter` belong to Python, so they take a trailing
    `_`, as `for_` does. A new name gives way to one the app already uses.
  - `embed` and `object` are left out on purpose; SECURITY.md says why.

### Changed

- **New warnings** (#217). An app with an `img` that has no `alt=` now
  prints a `missing-alt` warning. The build still succeeds, and
  `spidder check` still exits 0.
- **A test's page ignores the browser's own media and image events**
  (#215). In `spidder test`, a video, an audio or an image only does what
  the test says with `fire()`, so a file that loads in some runs can't make
  a test pass one run and fail the next. A test that waited for a real
  image to load should `fire()` its `load`.
- **`find()` matches an `audio` with no `controls`** (#226) while its
  parent is visible. A person never sees it, but an app's own buttons play
  it, so a test needs it. Its `visible` is still `False`.

### Fixed

- A key pressed on a `video`, an `audio` or a file input reached
  `on_keydown` as the media's time or the picked files. It now gets the
  key, as on any other element (#224).
- The class-name warning reported whole names spaced inside a conditional,
  such as `"flex" + ("" if ok else " border-b")` (#229).
- `spidder dev` missed a file saved while it was starting or rebuilding,
  until the next save (#180).

## 0.19.1

Name the browser tab with `page_title()`, see what the server said when a
request fails, pass a `def` to `then=`, and ship less of `datetime`.
Clearer errors for a request or a call in a handler, and the built-in
`spidder.ui` from spidder-ui 0.8.0. `pip install -U spidder`.

Two kinds of code that never worked are now errors when the app compiles:
a top-level line that would never run, and a dict's key read as an
attribute. **Fixed** and **Changed** below say what to write instead.

### Added

- `page_title(text)`, on a line of a component's body, names the browser
  tab while the component is on the page, and follows the state `text`
  reads: `page_title(f"{user['name']} · Orbit")`. When the component
  leaves, the title goes back to what it was. It is `page_title`, not
  `title`, because `title` is SVG's element. In `spidder test`,
  `screen.title` reads it (#170).
- `then=` and `optimistic=` take a `def` of the component's by name, as
  event handlers do: `then=saved` instead of
  `then=lambda answer: saved(answer)`. It gets the answer (or the body
  sent) and takes at most one parameter (#174).

### Changed

- A failed request's error keeps what the server said after its status:
  `"422 Unprocessable Content: name is required"` instead of
  `"422 Unprocessable Content"`, so `error.startswith("422")` still
  works. It is read from a JSON body's `detail` (FastAPI's, including its
  list of errors), `message` or `error`, or from a text/plain body, up to
  300 characters; HTML error pages are left out, and so is a message that
  only repeats the status. `fetch`, `post`, `put`, `patch`, `delete` and
  uploads all do this (#169).
- Reading a key of a dict as an attribute, `ACCOUNT.name`, is an error
  when the app compiles, so `spidder check` reports it. It raised
  `AttributeError` when the page ran. Write `ACCOUNT["name"]`, or
  `ACCOUNT.get("name")` for a key that may be missing. This applies when
  the value is surely a dict: a dict literal, a constant or a prop
  annotated `dict`, or a call such as `dict(...)` or `Counter(...)`. A
  state is not checked, and a dict's own methods (`ACCOUNT.items`) are
  fine (#175).
- Errors say more:
  - A request made in a handler (`put(...)` inside `def save():`) says it
    goes on a line of the component's body and shows the line to write. It
    used to call `put()` unsupported (#173).
  - A handler that was called instead of passed, `on_click=save()`, says
    to pass the function, or for a setter with a value event, the setter
    itself. The message that lists what a handler can be names a `def`
    first (#172).
  - A call spidder doesn't know no longer lists builtins, a list that was
    out of date; it points to "Everyday Python" in the README (#173).
- A release build ships less of `datetime` when an app uses little of it:
  `datetime.now().strftime("%H:%M")` is 5.7 KB gzipped instead of 8.0 KB.
  The arithmetic, ordering and `==` of dates, times, timedeltas,
  `Counter`s, `NormalDist`, UUIDs and `re` patterns ship only with an app
  that adds, orders or compares values (#176).
- The built-in `spidder.ui` is taken from components v0.8.0 (7444ac4),
  spidder-ui 0.8.0: `Button` takes an `id`, so `focus()` can move to it,
  and `Icon` has ten more icons for app shells, from spidder-ui 0.7.0.
  `pip install spidder` needs `spidder-ui>=0.8.0` (#159, #177).
- `spidder new`'s starter page links to the practice projects on
  spidder.in, and the README's links name the Cookbook (#160).

### Fixed

- A top-level line that is not a definition, such as `PEOPLE.sort()`, a
  `for` loop or a bare call, was left out of the build without a word,
  where Python runs it when the file loads. It is now an error that says
  what to write instead, such as sorting it where it is made:
  `PEOPLE = sorted([...])`. `if __name__ == "__main__":` and
  `if TYPE_CHECKING:` blocks are still allowed. A component's body that
  changes a constant in place, `PEOPLE.sort()`, says to make a sorted copy,
  `people = sorted(PEOPLE)` (#171).

### Size

Gzipped release builds of the 42 examples and fixtures of 0.19.0 and
three one-component apps, against 0.19.0 with spidder-ui 0.7.0: 33 are
the same size. An app that makes requests is 270 to 293 B larger, for the
server's message, and one with a `Button` 5 to 23 B, for its `id`. The
records and standard-library fixtures, which use dates, are 205 and 258 B
smaller. In all, +1.3 KB (+0.36%) over the 45 apps.

## 0.19.0

Much more of Python compiles: classes, `match`, generators,
comprehensions of every kind, dict keys that are not strs, blocks and
functions in a component's body, and seven more standard-library modules.
There is a new `spidder deploy` command, and the built-in `spidder.ui` comes
from spidder-ui 0.6.0.

Three changes can make an app that works today behave differently, as
Python would: a missing literal key or position now raises, a whole float
shows its `.0`, and dict keys keep their type. **Changed** below says what
to write instead. Release bundles grow by 55 B to 0.9 KB gzipped.

### Added

- **HTML and SVG** (#134):
  - Elements: `details`, `summary`, `figure`, `blockquote`, `dl`/`dt`/`dd`,
    `br`, `mark`, `time`, `progress`, `meter`, `picture` and more.
  - SVG shapes for charts: `g`, `rect`, `line`, `polyline`, `polygon`,
    `ellipse`, `text`, gradients and `clip_path`.
  - Attributes for forms on phones (`inputmode`, `enterkeyhint`, `pattern`),
    media (`controls`, `muted`, `playsinline`), images (`srcset`,
    `loading`), frames (`sandbox`, `allow`) and any element (`hidden`,
    `draggable`, `contenteditable`, `lang`).
  - A new element name such as `text` or `title` gives way to a helper,
    constant or import the app already has by that name.
- **Expressions** (#138): generator expressions (made into a list at once),
  dict comprehensions, several `for` clauses, nested and starred unpacking
  (`first, *rest = xs`), spreads (`[*a, *b]`), `:=` in a helper, and a list
  of children joined with `+`.
- **Builtins and methods** (#140):
  - `divmod`, `pow` (with a modulus), `chr`, `ord`, `hex`, `oct`, `bin`,
    `repr`, `format`, `dict` and `print`, which writes to the console.
  - `key=` and `default=` on `min`, `max` and `sorted`, and keyword
    arguments on `round`, `sum`, `enumerate` and `split`.
  - 23 more `str` methods, `str.format()`, and `index`, `count`, `copy`,
    `sort`, `reverse`, `setdefault` and `popitem` on lists and dicts.
- **Statements in helper functions** (#142): a loop's `else`, `assert`,
  `match` (values, sequences, mappings, class patterns, `|`, guards),
  `*args`/`**kwargs`/`/`, generators with `yield`, `iter()` and `next()`,
  nested functions with `nonlocal`, `global`, `with suppress(...)`, and
  `try` with `else` and `finally`.
- **Classes** (#144): methods, `@property`, `@staticmethod`,
  `@classmethod`, one base class with `super()`, `ABC`, dunder methods,
  dataclasses with methods, `order=True` and `frozen=True`, `Enum`,
  `TypedDict`, and error classes that `except` catches by their base.
- **Dict keys that are not strs** (#146): ints, floats, bools, `None`,
  tuples, dates, enum members and frozen records, with Python's rules
  (`1`, `1.0` and `True` are one key), in every dict operation, `Counter`,
  `defaultdict`, `json.dumps()` and `dict.fromkeys()`.
- **A component's body** (#148) can set a name again, use `+=`, run `if`,
  `for`, `while`, `try` and `match` blocks, and define its own functions
  with `def`. A function that changes state is a handler; the others can
  be called in the view.
- **Standard library** (#150): `time`, `uuid`, `zoneinfo`,
  `collections.deque`, `namedtuple` and `typing.NamedTuple`,
  `statistics.NormalDist`, and `functools.partial`. `datetime` gains
  `fold` and `dst()`.
- **`spidder deploy`** (#152) builds the app and puts it online: on GitHub
  Pages, by pushing the `gh-pages` branch with git, or on Netlify, Vercel,
  Cloudflare Pages or Surge through their own tools. spidder holds no
  sign-in.
- **Packages** (#152): `from widgets import Stat` reads
  `widgets/__init__.py`, and a name can be imported through any number of
  files.
- **`read_text(file)`** (#152) reads a picked file's text, as
  `text, reading, error = read_text(file)`, with Python's decoding rules.
- **`retries=` and `optimistic=`** (#152) on `fetch`, `post`, `put`,
  `patch` and `delete`: retry network failures and busy servers with a
  growing wait, and show a change before the server answers, putting it
  back if the request fails.
- **`spidder.ui` from spidder-ui 0.6.0** (#155): `TextField` takes `id=`,
  so `focus()` can reach it, plus `autocomplete=` and `on_blur=`. Its
  [changelog](https://github.com/spidder-dev/components/blob/main/CHANGELOG.md#060)
  has the details.

### Changed

- **`d["missing"]` raises `KeyError`** when the key is written as a literal.
  It used to give `None`. Write `d.get("missing")` for a key that may not
  be there. `d["constructor"]` and `d["toString"]` raise too; they used to
  give JavaScript's own functions (#154).
- **`xs[5]` raises `IndexError`** when the position is written as a literal
  and the list is shorter. It used to give `None`. Write
  `xs[5] if len(xs) > 5 else None` where the list may be short (#154).
- **A whole float shows its `.0`** wherever the compiler can tell the value
  is a float: `8 / 2` shows `4.0`, as in Python. It used to show `4`.
  Write `8 // 2` or `int(...)` for an int. A parameter, a fetched value or
  a float inside a list still shows as an int, as before; the README's
  known gaps list where (#154).
- **Dict keys keep their type.** `Counter([3, 1, 3])` counts `3` and `1`,
  not `"3"` and `"1"`, and `1 in {"1": x}` is `False`. Write `str(key)`
  where the code relied on keys becoming strs (#146).
- **`spidder build` removes the files it wrote last time** before it
  writes new ones, once the app has compiled. It never removes a file it
  didn't write, such as a `CNAME` (#152).
- **`import widgets`, `from widgets import stat` and `from . import stat`**
  are errors that name the import to write. They used to compile and fail
  at the first use (#152).
- **Error messages:** a misspelled attribute is named, with a suggestion
  (#134); a void element given children says so (#134); a wrong keyword
  argument lists the ones there are (#140); and an unknown name in a helper
  says "not defined in this function" (#140).
- **Release bundles are larger.** Measured on 63 example, fixture and
  one-component apps, gzipped:
  - every app grows by about 60 B, for telling a generator from a dict
    (#142);
  - an app that reads a literal key or position grows by about 0.3 KB
    more, for the `KeyError` and `IndexError` checks and their messages
    (#154);
  - the largest growth is 914 B (+5.1%), for the records fixture.
- `pip install spidder` now needs spidder-ui 0.6.0 or newer.

### Fixed

- A `tuple` position out of range raised `list index out of range`, and a
  list or tuple read with a str said `list indices must be integers, not
  'str'`. They now give CPython 3.14's messages: `tuple index out of
  range` and `list indices must be integers or slices, not str` (#154).

## 0.18.3

Smaller release builds for apps that use dates, five fixes, and the
built-in `spidder.ui` from spidder-ui 0.5.3. No app code needs to change:
`pip install -U spidder`.

### Changed

- A release build ships only the parts of `datetime`, `collections.Counter`
  and `re` an app uses: a method only when the app calls it, and no
  `datetime`, `time` or `timezone` in an app that only uses dates. An app
  with a `DatePicker` is 3.1 KB smaller, gzipped, and one that only works
  with dates 3.8 KB. Other apps compile to the same code (#126).
- The built-in `spidder.ui` is taken from components v0.5.3 (2509e8f),
  spidder-ui 0.5.3: in Windows High Contrast mode, cards, tables, alerts,
  fields, filled buttons, dialogs, menus and toasts have a border, as
  the mode drops the rings and shadows that drew their edges. Outside
  High Contrast they look the same. Its
  [changelog](https://github.com/spidder-dev/components/blob/main/CHANGELOG.md#053)
  has the details.
- `pip install spidder` now needs spidder-ui 0.5.3 or newer, so upgrading
  spidder brings the fix too.

### Fixed

- Comparing the result of `+`, `abs()` or `sum(..., start)` with `<`,
  `>`, `<=` or `>=` compared them as JavaScript does, not as Python does:
  `day + timedelta(days=1) < other_day` was always `False`. And
  `sum(deltas, timedelta())` raised a `TypeError` (#127).
- A range input written as `input(type="range", value=..., min=..., max=...)`,
  with `value` before its bounds, showed the value clamped to the default
  0 to 100 first: a value of 250 with `min=100, max=500` showed as 100
  (#128).
- A `state()` named `v` had a setter that raised
  `v.set is not a function` (#129).
- Picking an item of a `spidder.ui` `Menu` with Enter opened the menu
  again at once: Enter went on to click its button, which had the focus
  back. Enter on a custom widget (a `keydown` handler on an element that
  isn't a control, button or link) now does only what the handler does,
  as the arrow keys and Space already did (#130).

## 0.18.2

The built-in `spidder.ui` from spidder-ui 0.5.2, which makes an app with a
file picker 1.8 to 2.0 KB smaller, gzipped. No change to the compiler
itself. Other apps compile to the same code.

### Changed

- The built-in `spidder.ui` is taken from components v0.5.2 (d92118b),
  spidder-ui 0.5.2: an app with a `FilePicker`, `MultiFilePicker` or
  `FileThumbnail` is 1.8 to 2.0 KB smaller, gzipped, as they no longer
  make it ship class merging. Its
  [changelog](https://github.com/spidder-dev/components/blob/main/CHANGELOG.md#052)
  has the details.
- `pip install spidder` now needs spidder-ui 0.5.2 or newer, so upgrading
  spidder brings the fix too.

## 0.18.1

Ten new components in the built-in `spidder.ui`, from spidder-ui 0.5.1, and
`pip install -U spidder` brings them. No change to the compiler itself.

An app compiles to the same code unless it uses `spidder.ui`. One that
uses `Tabs`, `Toast` or `Table` grows by 1.2 to 2.0 KB, gzipped, for the
keyboard and screen-reader fixes and `page_size=`. The other components
change by 0.3 KB or less.

### Changed

- The built-in `spidder.ui` is taken from components v0.5.1 (54a48bf),
  spidder-ui 0.5.1: ten new components, each in two looks picked with
  `variant=`: `Textarea`, `RadioGroup`, `Slider`, `Tooltip`, `Accordion`,
  `Pagination`, `Combobox`, `Drawer` and `DrawerFooter`, and
  `DatePicker`; `Table(page_size=)`; and an accessibility pass over the
  rest, which uses `unique_id()` and `focus()` from 0.18.0. Its
  [changelog](https://github.com/spidder-dev/components/blob/main/CHANGELOG.md#051),
  under 0.5.0 and 0.5.1, has the details.
- `pip install spidder` now needs spidder-ui 0.5.1 or newer, the
  components this compiler ships a copy of, so upgrading spidder brings
  them too.

## 0.18.0

Ids and keyboard focus, for components that screen readers and keyboards
can use. No app code needs to change: `pip install -U spidder`.

### Added

- **`unique_id()`**, on a line of a component's body, gives each copy of
  the component an id of its own, such as `field-sp1` and then
  `field-sp2`, so an input can point at its error with
  `aria_describedby`, or a tab at its panel, even when the component is
  on the page twice. `unique_id("field")` puts `field` in front.
- **`focus(id)`**, in a handler or `on_mount`, moves the keyboard focus to
  the element with that id once the page shows what the handler changed,
  so it can be an element the same handler made appear, as when arrow
  keys move between tabs. No element with that id: nothing happens.
- **Homepage, Documentation and Changelog links** on the PyPI page.

An app that has its own `unique_id` or `focus` (a helper, an import, a
prop or a `@js` function) keeps it. A release build ships each of the two
only to an app that uses it: `unique_id` adds 47 bytes gzipped, `focus`
70. Every example, and the benchmark app, builds to the same bytes as with
0.17.0.

## 0.17.0

Python's standard library: `math`, `random`, `json`, `datetime`,
`collections`, `itertools`, `functools`, `statistics`, `string` and `re`,
each giving CPython's answers and errors, and shipped only where an app
uses it. No app code needs to change: `pip install -U spidder`.

### Added

- **`import math`**: 45 functions (`sqrt`, `floor`, `log`, `sin`, `gcd`,
  `factorial`, `isclose`, `fsum`...) and `pi`, `e`, `tau`, `inf`, `nan`. A
  logarithm, root or sine may differ from CPython in its last binary digit,
  as the browser's maths library is not the C one.
- **`import random`**: CPython's own generator and steps, so after
  `random.seed(42)` every call gives what CPython gives: `random`,
  `randint`, `choice`, `choices`, `sample`, `shuffle` (on a list a helper
  made) and the rest. `seed()` takes an int or None.
- **`import json`**: `dumps` and `loads`, writing and reading what CPython
  does, with `JSONDecodeError` at CPython's line and column, caught by
  `except ValueError` too.
- **`import datetime`**: `date`, `datetime`, `time`, `timedelta` and
  `timezone`, with `today()`, `now()`, `fromisoformat()`, `strptime()`,
  `strftime()`, `f"{day:%d %b}"`, arithmetic, comparison and sorting. Local
  time is the browser's; a timezone is a fixed offset.
- **`Counter` and `defaultdict`** from `collections`: dicts that answer a
  missing key as Python does, with `most_common()` and Counter arithmetic.
- **`itertools`** (`chain`, `groupby`, `combinations`, `permutations`,
  `product`, `accumulate`, `batched` and more) and **`functools.reduce`**,
  giving lists where CPython gives iterators, with lambdas, builtins or
  helpers as their functions.
- **`import statistics`**: `mean`, `median`, `mode`, `stdev`, `variance`,
  `quantiles`, `correlation`, `linear_regression` and more, in exact
  fractions as CPython's, so they agree to the last digit. **`import
  string`**: its constants and `capwords()`.
- **`import re`**: `search`, `match`, `fullmatch`, `findall`, `finditer`,
  `sub` (with a template or a function), `split`, `compile` and Match
  objects. A pattern is read as CPython reads it, with its errors at their
  positions, and matches what it matches in Python: `\d`, `\w`, `\s` and
  `\b` are Unicode's, `$` matches before a last newline. What JavaScript
  cannot match, such as `(?>...)` and `a*+`, is an error that says so.
- **`import module` and `import module as m`** for each, as well as `from
  module import name`; `import urllib.parse` then `urllib.parse.quote()`
  works too.

An app that does not use a module ships none of its code: each of the
examples, and the benchmark app, builds to the same bytes as with 0.16.0,
apart from the two lines of `str()` below, which every app has, and the
`+` check below, which an app has when it needs it. 957 calls
are checked against CPython 3.14, errors and messages included
(`tests/stdlib.mjs`); the README lists, module by module, where spidder
differs.

### Changed

- **A float below 1e-4 shows as Python writes it**: `str(0.00001)` is
  `1e-05`, not `0.00001`, and `1.5e-07` keeps its two exponent digits.
- **`str(float("inf"))` is `inf`**, and `nan` is `nan`, not JavaScript's
  `Infinity` and `NaN`. With the line above, this adds 191 bytes, 52 to 86
  gzipped, to every app.
- **`+` is Python's wherever a side's type is not known**: `day + 1`, or a
  number plus a str from a helper, raises Python's `TypeError` rather than
  joining them as JavaScript would. Where both sides are known numbers or
  strs, `+` is JavaScript's own, as before. An app with a `+` whose side
  the compiler can't type, such as `habit["streak"] + 1` on a dict from
  state, ships the check once: 664 bytes, about 200 gzipped. None of the
  examples has one; the tutorial's habit tracker does.

## 0.16.0

Bigger apps: imports from a shared folder, state that survives a save, HTML
for each page, and code that loads by page. No app code needs to change:
`pip install -U spidder`.

### Added

- **Imports from a folder outside the app's own**: name it under
  `[tool.spidder]` in `pyproject.toml`, as `paths = ["../shared"]`, and
  `from cards import Card` finds `../shared/cards.py`. The app's folder is
  searched first, then each path in order. Before, such an import was an
  error; without `paths` it still is, and the error now says what to add.
  A breakpoint in a shared file stops there in VS Code. The editor checks a
  shared file when it is saved; as you type in it is not checked yet.
- **`spidder dev` keeps each `state()` when you save.** The page is still
  built afresh from the new code, but what you typed and clicked to comes
  back: numbers, text, booleans, `None`, and lists and dicts of them.
  Change a `state()`'s starting value and the new one is used. Reloading
  the page yourself starts afresh, and nothing of this is in a release
  bundle: `spidder build`'s output is the same as before.
- **`spidder build --prerender`** writes each page's HTML (`about/index.html`
  for `/about`), made by opening the built app in a browser on your machine,
  so a visitor sees the page before the JavaScript loads and search engines
  read its text. It is not hydration: the app is built again in its place,
  in one step. Pages with a param (`/people/<id>`), and pages that fetch
  from your own `/api/...` while building, get no HTML of their own.
  `prerender = true` under `[tool.spidder]` makes it the default.
- **`spidder build --split`** puts each page a `Router` shows, if it is in
  a file of its own, in its own file (`_pages/About.js`), loaded the first
  time the page shows. Components that two pages use, and what is shown
  outside the `Router`, stay in the main bundle. A page shows nothing until
  its file arrives; a file that cannot load shows the `Router`'s error
  page. `split = true` under `[tool.spidder]` makes it the default.
- **[STABILITY.md](STABILITY.md)** says what a version number promises: now,
  that a minor release may change what an app means, listed under
  **Changed**, and a patch release only fixes; from 1.0, semantic
  versioning, what stays the same within 1.x, and how something is taken
  away.

### Changed

- **Clearing a list is faster** when the list is all its parent holds, as
  a table body usually is: the parent is emptied in one write, not row by
  row. On the benchmark's 1,000-row table, clearing went from 28.8 ms to
  24.1 ms (median of 41 runs, against 20.2 ms for plain JavaScript).

## 0.15.0

Breakpoints on your Python stop where the code runs. No app code needs to
change: `pip install -U spidder`.

### Changed

- **A breakpoint in a lambda stops when the lambda runs.** On a line such
  as `button("+", on_click=lambda: set_count(count + 1))`, a breakpoint
  stopped once, when the page was built, and never on the click; a lambda
  passed to a component had no place in the source map at all. Now each
  stops every time it is called. So does a computed value's line, such as
  `twice = doubled(count)`, each time it is worked out again, and the line
  of `on_mount`, `on_cleanup`, `every` and `after`, when it runs rather than
  when it is set up. Errors still point at the same lines. This is how VS
  Code's JavaScript debugger places a breakpoint; the VS Code extension's
  next version adds spidder: Debug app, which opens the app under it.
- **State shows its value in a debugger**: `count` reads
  `Signal {value: 3, ...}`, not `{get: ƒ, set: ƒ}`. Signals are now a
  class, which also saves two functions per signal: on the benchmark's
  table, the JavaScript heap with 1,000 rows went from 2.56 MB to 2.47 MB,
  and its timings did not change beyond the noise of the runs.

## 0.14.0

Errors as you type, in any editor: `spidder lsp` is a language server.
No app code needs to change: `pip install -U spidder`.

### Added

- **`spidder lsp`** is a language server, on stdin and stdout, for any
  editor that can start one, such as Neovim. It shows the problems
  `spidder check` finds while you type, before you save, about 150 ms
  after you stop typing, and offers the fix for a misspelled name
  ("Change to `count`"). For each open file it checks the app the file
  belongs to, so an edit in one file that breaks another shows in the
  other. A check of an app of 40 files takes about 15 ms. The README's
  "In your editor" says how to set it up. The VS Code extension will use
  it in its next version.

## 0.13.0

For editors: `spidder explain --json` says what each value updates, and a
misspelled name says what it is closest to, in the error and in
`spidder check --json`. The VS Code extension uses both, for the line
above each value and for its quick fixes. No app code needs to change:
`pip install -U spidder`.

### Added

- **`spidder explain --json`** prints the report as one line of JSON, for
  editors: each component's live values, with their kind, where each is
  made, and every wire, with where it is. Lines and columns are counted as
  in `spidder check --json`. A value a `fetch` or a sending function makes
  is placed at its own name, `loading` in `data, loading, error = fetch(...)`.
- **Did you mean**: a misspelled name now says what it is closest to:
  `coutn` ends with "help: did you mean `count`?". So do a prop a
  component does not take, an element (`buton`), a component (`Crad`), a
  state setter (`set_cuont`) and a name imported from a file,
  `spidder.testing` or the standard library. Only a close match is
  suggested, and only one that is in scope. `spidder check --json` gives
  it as `suggestion`, the text to put in place of the span, so an editor
  can offer the fix.

### Changed

- The error for an unknown state setter in an event handler now points at
  the setter's name, not at the start of the lambda.

## 0.12.0

Tests can check what a component tells its parent, and anything on a timer,
without waiting for it. A new project says how to run its tests. No app code
needs to change: `pip install -U spidder`.

### Added

- **`calls()`** is a callback a test gives a component in place of its
  parent's: `saved = calls()`, then `render(NameForm(on_save=saved))`. It
  keeps the arguments of each call, so `assert saved.calls == [["Ada"]]`
  checks what the form sent. A name set to `calls()` in a test can be given
  to any callback prop.
- **`wait(seconds)`** lets that much time pass on the test page's clock, at
  once. Each `after` and `every` due by then runs, in order, and the page
  updates after each, so a message that goes after 3 seconds is gone after
  `wait(3)`, and the test doesn't take 3 seconds. A `mock_fetch(delay=)`
  answer is on the same clock, so `wait(2)` brings a two-second answer. A
  test that doesn't call `wait` sees time pass as before.
- **`spidder new`** ends with what to run next: `spidder dev`, and
  `spidder test` for the tests it made, and the new app's welcome page says
  where those tests are. `spidder test` in a folder with no tests prints an example test
  and a link to the testing docs.

### Changed

- In a test, a lambda that changes a list in place, such as
  `lambda id: checked.append(id)`, is refused with a message that points
  at `calls()`, not at a setter a test doesn't have.

## 0.11.0

`spidder test` runs tests of your components, written in Python, in a
browser already on your machine. A test puts a component on a page, finds
what a person would see, clicks and types, and asserts what the page shows,
with `mock_fetch` standing in for the server. No app code needs to change:
`pip install -U spidder`.

### Added

- **`spidder test`** finds test files (`test_*.py` or `*_test.py` that
  import `spidder.testing`), compiles them with the components they test,
  and runs each test in a page of its own in Chrome, Chromium, Edge or
  Firefox, headless, whichever it finds first. Nothing is downloaded. It
  prints a dot for each test that passes, and for each that fails, the
  line and why; `assert` shows both sides of a comparison. A new project's
  two tests take about 0.3 seconds in Chrome, start to finish. `-k` picks
  tests by name with `and`, `or` and `not`, as pytest's does; `--open` runs
  them in your own browser and keeps each failing test's page on show;
  `--json` prints the results as JSON; `--browser` names the browser, and
  `SPIDDER_BROWSER` any other program. It exits with 0, 1 when a test
  fails, 2 when the tests cannot run, and 5 when it finds none, as pytest
  does.
- **`spidder.testing`**: `render(Component())` puts a component on a page.
  `find` finds one element by `text=`, by `role=` and `name=`, by `label=`,
  or by `css=`, waiting up to a second for exactly one; when it finds none
  or several, the test fails with what the page does show. `find_all` and
  `has` go with it. An element has `text`, `value`, `checked`, `disabled`,
  `tag`, `classes`, `focused`, `visible` and `attr()`. `click`, `fill`,
  `choose`, `check`, `press` and `submit` act as a person does, and each
  waits for the page to update, so a test never waits by hand. An error in
  the app fails the test at the line that caused it. Functions in a test
  file can find, act and assert too, so tests share steps.
- **`mock_fetch(url, json=, text=, status=, method=, delay=)`** answers
  what the app fetches, uploads with progress included, and records each
  request it answered in `requests`. A fetch that no mock answers fails the
  test with the line to add, so nothing a test does reaches a server.
- **`render(App(), url="/people/42")`** opens an app with a `Router` at a
  path, and `screen.url` is where it is now. **`pick(field, "a.png")`**
  picks files on a file input.
- **`spidder new`** adds `tests/test_counter.py`, two tests of the counter.
  **`spidder check`** checks test files too.

### Fixes

- A branch of `[]` renders nothing, as `None` does. `ul([li(t) for t in
  todos] if todos else [])` showed the text `[]` while the list was empty.

## 0.10.0

`spidder check` finds every error and warning in an app without building
it, and prints them as JSON for editors. spidder.ui comes as spidder-ui
0.4.0, whose `Switch` can be disabled. No app code needs to change:
`pip install -U spidder` brings both.

### Added

- **`spidder check`** reports every error and warning in an app and the
  files it imports, without building. Where a build stops at the first
  error, a check goes on to every component and helper function, and to
  the files that import one with an error. It writes nothing and does not
  run Tailwind: the 41 example and test files take under a fifth of a
  second, even in a debug build. Name files to check just those; a file is
  checked as part of the app whose `pyproject.toml` is above it. `--json`
  prints each problem with its file, start and end, severity, message, and
  a `code` that stays the same when the message is reworded, for editors
  and scripts. It exits with 1 on an error, so it can guard a commit or CI.
- **Benchmarks.** `bench/` times spidder against plain JavaScript, Solid,
  Svelte and React on the js-framework-benchmark's table app, using the
  benchmark's own apps for the others and its steps, warm-ups and CPU
  slowdowns. `bench/README.md` has the results, how they were measured and
  how to run them.
- **Leak tests.** `tests/leaks.mjs` mounts and removes components hundreds
  of times in Chrome, in both builds, and fails if anything is left behind:
  elements, text, effects, timers from `every()`, window and document
  listeners, or clean-ups from `use=`. It counts the objects on the heap
  rather than its size, which is too noisy to catch a small leak.
  `--plant` keeps what each step removes, and the test must catch that.
- **spidder-ui 0.4.0**: `Switch(..., disabled=True)` locks a switch as it
  is. spidder now needs spidder-ui 0.4.0 or newer, and its built-in copy of
  the components is 0.4.0's.

### Fixes

- An error's column counts characters, not bytes. After an `é` or another
  character that is more than one byte, earlier on the same line, the
  column was too large and the `^` stood to the right of the mistake.
- The router's scroll memory no longer grows without end. It kept the
  scroll position of every history entry an app had visited, so a
  long-lived app that navigated thousands of times held thousands of them.
  It now keeps the latest 50, as browsers keep 50 entries of history.

## 0.9.1

A security release: upgrade if an app puts an address that came from a user
or a server into a link or `navigate()`. In 0.9.0 and earlier, a
`javascript:` address there ran code when the link was followed; now it
never reaches the page. `spidder dev` also stops answering other websites.
Nothing else changes for apps, and no app code needs to change, unless it
wrote a `javascript:` link on purpose (use `on_click=`). No change to
`spidder.ui`: spidder-ui 0.3.1 is current.

### Security

- A `javascript:` address is never written into a link.
  A literal one in `href=` or `src=` is a compile error, and one worked out
  while the app runs (from user input, say) is left off, with an error in
  the console; `navigate()` refuses one. In 0.9.0 and earlier, such an
  address from user input ran code when the link was followed.
- `spidder dev` answers only requests for localhost, so a
  website can't read the app under development by pointing its own name at
  your machine (DNS rebinding). For a forwarded address (a Codespace, a
  tunnel), `spidder dev --allow-host NAME`.
- SECURITY.md says what spidder protects against, what stays the app's job,
  and what the December 2026 security review found.

### Testing and releases

- The browser tests run in Firefox and WebKit (Safari's engine) as well as
  Chrome, on every pull request: the same 1,337 checks against the
  development build and the release bundles. `./tests/run-browser.sh firefox`
  or `webkit` runs them locally.
- CI's actions are pinned to exact commits, and only `main` and release tags
  can publish to PyPI.

## 0.9.0

The release that removes the walls a real app hits in its first week.
Helper functions are plain Python now: they branch, loop, catch errors and
build up lists, dicts and sets of their own. State can be shared across
components from the top of a file. When spidder lacks something, an app can
call JavaScript, and hand it an element to draw in. Tuples, sets and
`@dataclass` records work as Python's do. Errors in the running app point
at the Python line, and `spidder dev` works offline. Each piece of Python
behaviour here is checked against CPython itself (336 helper calls).
No change to `spidder.ui`: spidder-ui 0.3.1 is current.

### Added

- **`spidder dev` works offline.** It loaded Tailwind's in-browser compiler
  from a CDN on every page load, so it needed the internet. That compiler
  (`@tailwindcss/browser` 4.3.5, the version builds use, MIT) now ships
  inside spidder and the dev server serves it: the dev page loads nothing
  from the network. `spidder build` still downloads Tailwind's standalone
  program on its first run and works offline after; its error when that
  fails now mentions `SPIDDER_TAILWIND`.
- **Source maps.** `spidder dev` writes a map beside each compiled file, so
  the browser's developer tools show an error, or a breakpoint, at the line
  in your Python file. Statements in helpers, elements, computed values,
  requests and lifetime functions map to their lines. `spidder build
  --source-map` writes `app.js.map` for a release bundle too, mapping back
  to every Python file in it; it is off by default, since the map holds the
  Python source. Without it, release bundles are byte for byte what they
  were.
- **Dataclasses.** `@dataclass class Todo:` with typed fields, defaults and
  `field(default_factory=list)`. `Todo(1, "milk")` is checked against the
  fields when it compiles and `Todo(**row)` when it runs; `todo.text` reads
  a field; `replace(todo, done=True)` makes a changed copy and `asdict(todo)`
  a dict to send. Records print as `Todo(id=1, text='milk', done=False)`,
  are equal when their class and fields are, are always true, cannot go in
  a set, and raise `AttributeError` for a field they lack; sending one
  raises `TypeError`, as Python's `json` does. `isinstance(x, Todo)` checks
  for one. `@dataclass(frozen=True)` is accepted. Not yet: changing a field
  in place (an error that suggests `replace`), methods, and inheritance.
  A class without `@dataclass` is now an error, where it was ignored.
- **Sets.** `{1, 2}`, `set()`, `set(items)` and `{t for t in tags}`, with
  `in`, `len`, `|`, `&`, `-`, `^`, `<=` and `<` as subset, and `union`,
  `intersection`, `difference`, `symmetric_difference`, `issubset`,
  `issuperset` and `isdisjoint`. A helper's own set can `add`, `discard`,
  `remove`, `update` and `clear`. Items are compared as Python compares
  them: `1` and `True` are one item, two equal tuples are one, and a list
  cannot be one (`TypeError: unhashable type`). A set prints as `{1, 2}`,
  and as `set()` when empty. `|`, `&` and `^` on integers work on their
  bits. Sending a set in a request raises `TypeError`, as Python's `json`
  does. One difference: a set keeps the order items were added in, where
  Python's order comes from hashing (and for strings changes from run to
  run), so `str()` of a set can list them differently.
- **Tuples.** `(x, y)`, `(item,)`, `()`, `return low, high` and
  `tuple(items)`. They print as Python's (`(1, 2)`, `(1,)`), a tuple never
  equals a list, `+` joins a tuple only to a tuple, `*` and slices keep
  one, and they cannot be changed. `enumerate`, `zip` and `.items()` now
  give tuples, as in Python, so `str(list(enumerate("ab")))` is
  `[(0, 'a'), (1, 'b')]`. `isinstance(x, tuple)` checks for one, and a
  prop annotated `tuple` is one.
- **`map`, `filter` and `isinstance`.** `map(str, items)`,
  `map(str.upper, words)`, `filter(lambda x: x > 0, items)` and
  `filter(None, items)` take a lambda, a builtin, a `str` method, a helper
  or a `@js` function, and give a list (Python gives an iterator to turn
  into one). `isinstance(x, int)` and `isinstance(x, (list, dict))` check
  `str`, `int`, `float`, `bool`, `list` and `dict`; a bool is an int, as in
  Python, and a whole-valued float counts as an int.
- **Calling JavaScript.** `@js("./chart.js")` over `def draw_chart(element,
  points: list): ...` declares a JavaScript function, from a file beside
  the Python file or a URL (`name=` for its JavaScript name, or
  `"default"`). Call it in a view, a handler, `on_mount` or a helper; calls
  are checked against its parameters, defaults written in Python are passed,
  and `-> str` says what it returns. Pass it a setter and JavaScript can set
  state when its answer is ready.
- **`use=` on elements.** `div(use=lambda el: draw_chart(el, points))`
  gives the element to JavaScript once it is on the page, and again when
  what it reads changes; a function it returns is called before the next
  run and when the element leaves.
- `spidder dev` serves the app's JavaScript files and `spidder build`
  copies them, with the app's own files they import. A bare package name is
  an error that suggests a CDN URL.

- **Shared state.** `cart, set_cart = state([])` at the top of a file is
  one value the whole app shares. Any component, in any file, imports it
  (`from store import cart, set_cart`), shows it and sets it; setting it
  writes only the places that show it, on every page, and it keeps its
  value while pages change. A component's own `state()` with the same name
  hides it, as in Python. A helper or constant cannot read or set it (it
  would not update what shows it), and says to pass the value in.
  `spidder explain` lists it under each component that reads it.

- **Statements in helpers.** `if`/`elif`/`else`, `for` (with `for i, x in
  ...`), `while`, `break`, `continue`, `pass`, any number of `return`s (a
  helper that falls off the end returns `None`), `x += 1` and the other
  `op=` forms, and `a, b = b, a + b`.
- **Errors.** `try`/`except`/`finally`, `except (KeyError, ValueError) as
  e`, a bare `except:`, `raise ValueError("...")` and a bare `raise` inside
  `except`. `except LookupError` catches a `KeyError` and `except
  ArithmeticError` a `ZeroDivisionError`, as in Python; `e` holds the
  error's message, what `str(e)` gives in Python.
- **Changing a list or dict the helper made.** `append`, `extend`,
  `insert`, `pop`, `remove`, `clear`, `update`, `xs[i] = v`, `counts[k] +=
  1` and `del d[k]`, on a list or dict the helper made itself (`rows = []`,
  `mine = list(items)`). Changing a value it was given is a compile error
  that says to change a copy: Python would change the caller's value too,
  and that value may be a component's live value.
- `tests/helpers.mjs` runs 106 calls of the helpers in
  `tests/fixtures/parts/logic.py` against CPython's answers
  (`tools/helpers-oracle.py`), errors included.

### Changed

- **`<`, `<=`, `>` and `>=` follow Python when neither side's kind is
  known.** They compiled to JavaScript's, which compares two lists as text:
  `[10] < [9]` was true, and comparing a list with a string did not raise.
  With neither side known to be a number or a string, they now compare as
  Python does, item by item, raising `TypeError` where Python does.
  `count < 10` and `name > "m"` still compile to JavaScript's.
- **`+` follows Python when neither side's kind is known.** `a + b` on two
  values the compiler cannot type, such as a helper's parameters, used
  JavaScript's `+`, which turns two lists into a string. It now joins lists,
  adds numbers and joins strings, and raises `TypeError` for anything else,
  as Python does. `count + 1` and `"Hi " + name` still compile to `+`.
- A helper's local variables are declared together at its top, as Python
  scopes them; reading one before it is set raises `UnboundLocalError`.

## 0.8.3

A new first page. The project `spidder new` makes now opens on a welcome
page in spidder's colours, with a component of your own running next to its
code. No change to the compiler, the runtime or `spidder.ui`: spidder-ui
0.3.1 is current.

### Changed

- **`spidder new` makes a welcome page.** Its `app.py` shows the spidder
  logo, a counter running beside its Python, and links to the Learn course,
  the components, the examples and the Discord server. It is plain spidder,
  about 140 lines, and yours to change or replace. In the new project:
  - `components/counter.py` is the component of your own, in place of
    `components/greeting.py`;
  - `public/` holds `spidder-logo.svg`, which the page loads from
    `/spidder-logo.svg`, in place of an empty `.gitkeep`;
  - the starter no longer imports `spidder.ui`, so its release build is
    3.7 KB gzipped, where 0.8.2's was 7.1 KB.

  Projects you already have are not touched: `spidder new` only writes a
  new folder.
- The README, which is also the PyPI page, links the Discord server.

## 0.8.2

Two fixes. A release build leaves out the helpers nothing in it uses, so an
app with one `spidder.ui` button is about 4 KB gzipped smaller than in
0.8.1. And effects and computed values now run in a fixed order, so a branch
that is closing no longer runs one last time with the values that close it.
No change to `spidder.ui`: spidder-ui 0.3.1 is current.

### Fixed

- **A release build shipped every helper of a file it used.** Importing one
  component from a file brought all of that file's helpers and constants,
  even ones nothing called. For `spidder.ui` that was the file pickers'
  size, type and limit code, in every app that used any component. Now a
  release keeps only the helpers and constants that what it ships reaches,
  following calls from helper to helper and across files. The file you
  compile keeps all of its own, since the bundle exports them. Gzipped
  release builds of the site's Learn demos, against 0.8.1:

  | App | 0.8.1 | 0.8.2 |
  |---|---|---|
  | `one_button` (one `Button`) | 10,063 B | 5,854 B |
  | `settings` | 13,688 B | 9,649 B |
  | `counter` (no `spidder.ui`) | 1,748 B | 1,879 B |
  | `tasks` (no `spidder.ui`) | 3,377 B | 3,502 B |

  The 125 to 131 B more in every app is the scheduler below.
- **A closing branch could run once more with the values that close it.**
  In `Card(file) if file else p("none")`, a computed value or effect inside
  `Card` could run after `file` became None and before the branch was
  removed, and throw reading `file["size"]`. It happened when the branch
  and something inside it both depended on what changed: a computed value
  in the branch, or one handler setting two states, such as a `then=` that
  clears a `FilePicker`'s file. This has been possible since computed
  values came in 0.3.0. Effects and computed values now run oldest first,
  in the order they were made: a branch is made before what is inside it,
  so it closes first and what was inside does not run. The compiler makes a
  computed value before anything that reads it (a name must be defined above
  its use, and the page's own effects come after the component's body), so
  what reads one still sees it up to date. The queue is a heap, which
  is also faster with many effects on one value: 100,000 effects on one
  value take about 90 ms to update in Node, where they took about 1.5 s.

## 0.8.1

The file pickers from spidder-ui 0.3.1 in the built-in `spidder.ui`, and
`pip install -U spidder` brings them. No change to the compiler itself.

### Changed

- The built-in `spidder.ui` is taken from components b717f3b, spidder-ui
  0.3.1: `FilePicker` for one file and `MultiFilePicker` for several,
  chosen or dropped, with previews, limits and upload progress, and
  `FileThumbnail`.
- `pip install spidder` now needs spidder-ui 0.3.1 or newer, the
  components this compiler ships a copy of, so upgrading spidder brings
  them too.

## 0.8.0

File uploads: pick files or drop them on the page, see them before they
go, and send them with progress and a Cancel button. `examples/uploads.py`
shows all of it. No change to `spidder.ui`: `spidder-ui` 0.2.0 is current.

### Added

- **File uploads.** A file input's `on_change` receives the picked files, a
  list of dicts with `name`, `size` and `type`. `post`, `put`, `patch` and
  `delete` send them: a file on its own as its bytes with its type, and a
  dict holding files as `multipart/form-data` (other values as their
  `str()`, a list once per item). `{**file, ...}` keeps the file; `str()`,
  `keys()` and JSON show only the three fields.
- **Upload progress.** A fifth name, `upload, uploading, error, answer,
  progress = post(...)`, is 0 to 100 while the body goes up. Such a request
  is sent with `XMLHttpRequest`, as `fetch` cannot report upload progress;
  requests without it still use `fetch`. Leaving the page cancels it.
- **`preview(file)`**, an address to show a picked file from (`img(src=...)`)
  before it is sent. It is freed when the file shown changes and when the
  component leaves the page.
- **Cancelling.** `upload.cancel()`, or `on_click=upload.cancel`, stops a
  request from `post`, `put`, `patch` or `delete` that is still out:
  `uploading` goes back to False and progress to 0, with no error, and
  `then=` does not run.
- **Dropping files.** `on_drop=lambda dropped: ...` on any element receives
  the files dropped on it, as `on_change` does for a file input. The drop is
  cancelled so the browser doesn't open the file in place of the app, and
  while a drop zone is on the page, a file dropped beside it is refused.
  `on_dragenter` and `on_dragleave` fire at the element's edge only, not as
  the drag crosses its children, so a highlight doesn't flicker off.
- `examples/uploads.py`: pick or drop photos, preview them, and upload them
  with progress and Cancel, to `examples/api/photo_server.py`.
- `accept=`, `multiple=` and `capture=` on `input`.
- `value=` on a file input is a compile error, since only the person can
  choose its files.

### Changed

- Release bundles that compare dicts with `==` grow by 26 to 35 bytes
  gzipped, so that two different files with the same name, size and type are
  not equal. Apps that send data grow by about 130 bytes, for progress and
  cancelling (measured on the test app that sends). The multipart, progress,
  preview and drop code ships only in apps that use them; of the 27 example
  and test apps that existed in 0.7.0, 8 are byte-identical.

## 0.7.0

Error pages for apps with pages, Python's `urllib.parse` for text in a URL,
and props that take a lambda which builds elements: what `spidder.ui`'s
`Table` uses for cells of your own, from `spidder-ui` 0.2.0.

### Added

- **Error pages.** `Router(..., error=Oops)`: a page that raises an error,
  while it is built or later, is taken away and `Oops` is shown in its
  place, given the error as `message: str` (such as "ValueError: invalid
  literal for int() with base 10: 'abc'"). Without `error=`, nothing is
  shown in its place. The next change of path builds its page afresh. The
  compiler checks that the error page needs nothing but `message`.
- `spidder dev` shows an error the app raises while it runs in a panel on
  the page, with the component and the file it came from, as it shows
  compile errors.
- **Text in a URL.** `from urllib.parse import quote, quote_plus, urlencode`,
  Python's own functions, compiled. `navigate("?" + urlencode({"q": text}))`
  keeps an `&`, `#` or `+` that someone typed as part of the value, and
  `"/people/" + quote(name, safe="")` keeps a name with a `/` in it as one
  param. Each gives CPython's answer, checked against CPython for 30 cases,
  and takes CPython's arguments: `safe=` and `doseq=` by position or by
  name. A mistake in the arguments, or a name `urllib.parse` has that spidder
  doesn't compile, is a compile error. A function of your own called `quote`
  is still yours unless the file imports Python's.
- **Props that build elements.** A prop annotated `Callable[[...], Element]`
  (`Element` from `spidder`) takes a lambda that builds elements from values
  the component gives it: `cell=lambda row, key: button("Delete", ...) if key
  == "id" else None`. The component calls it in its view, `cell(row, key) or
  span(...)`, and `None` from the lambda shows the component's own. The
  lambda can use its caller's state and setters; what it is given is live, so
  what it built updates in place when a row changes, and is swapped only when
  its choice does. The lambda's argument count, the default (`None`) and each
  call are checked when you compile, and `spidder explain` shows the lambda's
  values and what they write. Apps that don't use it compile exactly as
  before.
- `spidder.ui`: `Table(..., cell=lambda row, key: ...)` puts elements of
  your own in a table's cells, such as a Remove button in an actions column,
  and `TableCell` is what the table shows in a cell when the lambda returns
  `None`. `Checkbox(..., disabled=True)` locks a checkbox as it is. These
  are in the copy built into the compiler, which is used only when the
  `spidder-ui` package is not installed. `pip install spidder` installs
  `spidder-ui` 0.1.0, which has neither: they reach pip installs with
  `spidder-ui` 0.2.0.

### Changed

- A computed value whose calculation raises now raises again wherever it is
  read, as Python would. What shows it is not written, instead of being
  written with a stand-in: `/n/abc` with `n = int(id)` showed "Number NaN".
  It recovers once the calculation succeeds. An error that passes through
  several readers is reported once.

## 0.6.1

Fixes for apps with pages, and smaller release bundles.

### Fixed

- Reloading a page of an app with a `Router` or `location()` now returns to
  where the page was scrolled, as a browser does for a plain page. It
  started at the top.
- A folder's `index.html` is now that folder: `/myapp/index.html` shows the
  app's `/` page, not its not-found page, and `/docs/index.html` shows
  `/docs/`. Static hosts serve both addresses for the same file.
- A component named like one of JavaScript's built-ins, such as `Number`,
  `Map` or `Set`, broke the release bundle: the runtime, calling
  JavaScript's own `Number()` or `new Set()`, reached the component
  instead. The bundle now exports components under other names inside it.
  Development builds were not affected.
- Release bundles no longer carry runtime helpers that nothing calls. The
  bundler kept any helper whose name appeared in the code it kept, even as
  a property (`a.every(...)`) or inside a string (`"list"`). Apps get
  smaller: the two-page app in the tutorial by 13% gzipped, the examples
  and test apps by up to 4%, and a few not at all. What every app does is
  unchanged: all browser checks pass against both builds.

## 0.6.0

Apps can have pages. A `Router` shows the page for the URL's path from a
table the compiler checks, links between pages don't reload, the back
button returns to where each page was, and `spidder build` prepares the app
for GitHub Pages, Netlify, Vercel, Cloudflare Pages or Surge, at the site's
root or in a sub-folder.

### Added

- **Pages.** `Router({"/": Home, "/users/<id>": User}, not_found=NotFound)`
  shows the page for the URL's path. A `<param>` is passed to its page as
  the prop of the same name. Links to the app's own pages change the page
  without reloading it, the back button works, and `navigate("/users/42")`
  goes to a page from an event handler. Moving between paths of one page
  (`/users/1` to `/users/2`) keeps the page and writes only what reads the
  param. The compiler checks the table: each page is a component, and each
  param one of its props.
- `path, query = location()`: the URL's path within the app and its query
  string, as live values, to mark the active link or keep a search in the
  URL. `navigate(url, replace=True)` changes the URL without adding a visit
  to the history.
- Going back or forward returns to where the page was scrolled, once it is
  rebuilt; a new page starts at the top, or at its `#section`.
- `spidder dev` serves an app with a `Router` at every path. `spidder build
  --host github|netlify|vercel|cloudflare|surge` writes what that host needs
  to show the app at every path (`404.html` for GitHub Pages, the default;
  `_redirects`; `vercel.json`; nothing; `200.html`).
- `spidder build --base /myapp/` builds an app served from a sub-folder.
  Paths in the app stay as written: links and images at `/...` and
  `navigate("/...")` get the folder in front. `base` and `host` can be set
  under `[tool.spidder]` in `pyproject.toml`.
- An app with a `Router` loads its files from its folder (`/app.js`), so it
  works at any path. An app without one is built exactly as before.

### Changed

- `Router`, `navigate` and `location` are now reserved names: a component
  cannot be called any of them.

## 0.5.0

The components become a package of their own, spidder-ui, developed in the
open at spidder-dev/components. `pip install spidder` installs it, so apps
don't change, and `pip install -U spidder-ui` brings newer components without
waiting for a new compiler.

### Changed

- `spidder.ui`'s components are now developed in their own public
  repository, [spidder-dev/components](https://github.com/spidder-dev/components):
  one file per component, a preview of each, and a guide for contributors.
  Working on a component there needs only `pip install spidder`.
- The components are now a package of their own on PyPI,
  [spidder-ui](https://pypi.org/project/spidder-ui/), and `pip install spidder`
  installs it. `pip install -U spidder-ui` updates them without waiting for a
  new compiler. Nothing changes for apps: `from spidder.ui import Button` works
  as before, and `from spidder_ui import Button` is the same module.
  `spidder --version` names the spidder-ui version in use. The compiler finds
  the package in the Python environment it is installed in; without it, the
  compiler uses its built-in copy.
- The `.gitignore` that `spidder new` writes also leaves out `.venv/`, the
  virtual environment `uv venv`, `python -m venv .venv` or `uv run` makes in
  the project, so it is no longer committed by accident.

### Fixed

- `spidder new --help` (or `-h`) made a project in a folder named `--help`.
  `-h` and `--help` now print the usage after any command (`spidder dev -h`
  looked for a file named `-h`; `spidder build --help` was an error), to
  standard output and exiting 0, as `spidder --help` now does too. `spidder`
  alone still prints it as an error. `spidder new` refuses any other folder
  name starting with `-`.

## 0.4.0

A component library worth building on: a modal `Dialog`, a keyboard-driven
`Menu` and a sortable `Table`, plus `Avatar`, `Icon`, `Progress` and
`Skeleton`, and a new look you can make your own with one accent colour and
`className=` on every component.

### Added

- **`Dialog`**, a modal window: focus moves into it and returns when it
  closes, the page behind is inert, and Escape, its close button or a click
  outside run `on_close`.
  ```python
  Dialog("Delete project?", on_close=lambda: set_asking(False), children=[...]) if asking else None
  ```
- **`Menu`**, a button that opens a list of actions, with icons, shortcuts
  and red "danger" items. The arrow keys, Home and End move through it,
  Enter or Space picks, Escape or Tab closes it.
- **`Table`**: rows of dicts under labelled columns. Clicking a header
  sorts by it, then reverses, then restores the order; numbers can be
  right-aligned; `empty=` is shown when there are no rows.
- **`Icon`**, 24 icons drawn in the current text colour, and `icon=` /
  `end_icon=` on `Button`.
- **Customising the library.** `accent = "blue-600"` (or any CSS colour)
  under `[tool.spidder]` sets the accent of every component; `spidder new`
  writes the line, commented out. And every component takes `className=`:
  a class of yours that sets what the component sets replaces it (so
  `Button("Save", className="bg-emerald-600 rounded-full")` is a green pill),
  and the rest are added. `merge_classes(ours, yours)` from `spidder` does
  the same for your own components.
- **`Skeleton`**, shimmering placeholders in the shape of content still
  loading, and **`Progress`**, a progress bar with a label and percentage.
- `Spinner(variant="dots")`: three dots bouncing in a wave. `AsyncView`
  uses it while loading.
- `Button(variant="beam")` and `Card(highlight=True)`: light travels round
  the border, to set apart the one action or card a page is about.
- **`Avatar`**: a person's initials in a coloured circle; the same name
  always gets the same colour.
- Table columns can show `"avatar": True` (the name with its Avatar) and
  `"badge": {"Active": "green", ...}` (the value as a coloured Badge).
- `Card(icon=)`, and `Dialog(icon=, tone="danger")` for a red icon badge on
  something that cannot be undone.
- `Button(loading=True)` (a spinner, and disabled), `AsyncView(on_retry=)`
  (a Retry button on the error), `Badge(dot=True)` and `Stack(justify=)`.
- **`sorted(xs, key=lambda x: ..., reverse=True)`**, stable as in Python.
- `dialog(modal=True)`, and `autofocus=True` that works on elements that
  appear after the page has loaded.
- Elements `dialog`, `kbd`, `svg`, `path`, `circle`; attributes `tabindex`,
  `colspan`, `rowspan`, `scope`, `style`, `width`, `height` and SVG's
  `view_box`, `d`, `fill`, `stroke`, `stroke_width`, ….
- A callback prop can be tested on its own: `... if on_retry else None`.

### Changed

- **`spidder.ui` has a new look**: one accent colour (near-black by
  default), surfaces lifted by a hairline edge and two soft shadows, tinted
  icon tiles, dark glass toasts, key-cap shortcuts in menus, and a bar that
  marks the row under the pointer in a table. Motion is short and has a
  purpose (a sweep of light across a primary button, a switch that springs,
  a dialog that settles into place), and stops for people who ask their
  system to reduce motion. A dialog now focuses its panel when it opens, so
  no focus ring appears until Tab is pressed. Class names changed, so a test
  that looks for one (such as `bg-slate-900`) needs updating. Apps using the
  library are about 3–4 KB larger, gzipped, than in 0.3.0 (`team.py` 5.4 →
  8.3 KB, `gallery.py` 5.9 → 9.8 KB); apps that do not are unchanged.
- **A release build leaves out class merging when nothing is restyled.**
  When no component is given a `className`, every `merge_classes` in the
  bundle is compiled to the component's own classes, and the runtime's
  merging (about 2 KB gzipped) is not shipped. Passing a `className` on
  unchanged, as `Menu` does to its `Button`, does not count. Passing any
  other `className`, or giving a component in the entry file a `className`
  parameter (a page can mount those with any props), keeps it. Development
  builds are unchanged.
- `AsyncView`'s retry button now reads "Try again".
- **`spidder dev` uses Tailwind v4.3.5**, the version `spidder build` uses.
  It loaded Tailwind v3 from its old CDN, so classes only v4 has (the
  library's gradients and shadows, for one) did not show in development.
- `on_keydown` on an element that is not a form control, a button or a link
  stops the arrow keys, Home, End, Page Up/Down and Space from scrolling the
  page.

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
