<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://spidder.in/readme/logo-dark.svg">
    <img alt="spidder" src="https://spidder.in/readme/logo-light.svg" width="400">
  </picture>
</p>

<h3 align="center">Web UIs in Python. Updated surgically.</h3>

<p align="center">
  spidder is a Python frontend framework: write components in plain Python, and it compiles them ahead of time into small, readable JavaScript
  that updates exactly the DOM node that changed: no virtual DOM, no Python interpreter in the browser.
</p>

<p align="center">
  <a href="https://pypi.org/project/spidder/"><img alt="spidder on PyPI" src="https://img.shields.io/pypi/v/spidder?color=E40C1C&label=pypi"></a>
  <a href="https://pypi.org/project/spidder/"><img alt="Python 3.10+" src="https://img.shields.io/badge/python-3.10+-0B0B0D?logo=python&logoColor=white"></a>
  <img alt="Linux, macOS and Windows" src="https://img.shields.io/badge/wheels-Linux%20%C2%B7%20macOS%20%C2%B7%20Windows-0B0B0D">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-0B0B0D"></a>
  <a href="https://discord.gg/Gth6aVUfzR"><img alt="Discord" src="https://img.shields.io/badge/chat-Discord-5865F2?logo=discord&logoColor=white"></a>
</p>

<p align="center">
  <a href="https://spidder.in"><b>Website</b></a> ·
  <a href="https://spidder.in/docs/learn">Learn</a> ·
  <a href="https://spidder.in/docs">Docs</a> ·
  <a href="https://spidder.in/components">Components</a> ·
  <a href="https://spidder.in/cookbook">Cookbook</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#contributing">Contributing</a>
</p>

<p align="center">
  <a href="https://youtu.be/Yg49TKp4JcU"><img alt="Watch the 4-minute introduction to spidder on YouTube" src="https://raw.githubusercontent.com/spidder-dev/spidder/main/.github/assets/launch-video.jpg" width="640"></a>
  <br>
  <sub><a href="https://youtu.be/Yg49TKp4JcU">▶ Watch the 4-minute introduction</a>: what spidder is, how it compares, and how the compiler works.</sub>
</p>

```python
from spidder import component, state, div, h1, button


@component
def Counter():
    count, set_count = state(0)
    return div(
        h1(f"Clicks: {count}"),
        button("Increment", on_click=lambda: set_count(count + 1)),
    )
```

An element takes its children straight in the brackets. To style it, add
Tailwind classes last, after the children, as Python puts keywords after
the rest:

```python
    return div(
        h1(f"Clicks: {count}", className="text-4xl font-bold"),
        button(
            "Increment",
            on_click=lambda: set_count(count + 1),
            className="rounded bg-blue-600 px-4 py-2 text-white",
        ),
        className="flex flex-col items-center gap-4",
    )
```

## Getting started

spidder is on PyPI: [pypi.org/project/spidder](https://pypi.org/project/spidder/),
with wheels for Linux, macOS and Windows, so no Rust is needed.

```sh
pip install spidder
spidder new myapp
cd myapp
spidder dev                    # http://127.0.0.1:8000, live reload
spidder check                  # every error and warning, without building
spidder test                   # the tests in tests/, in a browser on this machine
spidder build                  # dist/: index.html, one bundle, Tailwind CSS
spidder preview                # http://127.0.0.1:8080: dist/ as visitors get it, compressed
spidder deploy                 # build, then put it online (GitHub Pages by default)
spidder api openapi.json       # api.py: the types and addresses of your FastAPI backend
spidder docs                   # these docs, a page at a time: for your version, offline
spidder agents                 # AGENTS.md, so that an AI tool can write spidder
```

`spidder new` makes a small project (`app.py`, `components/`, `tests/`,
`public/`, `pyproject.toml`, and a guide for AI tools), with no
`node_modules` and no config to learn. Its `app.py`
is a welcome page in spidder's colours, written in spidder: a counter
component of your own (`components/counter.py`) running beside its code, and
links to the docs. Change it, or replace it with your app. `spidder dev`
recompiles on save and shows compile errors in the page with their Python
line. The page reloads with each `state()` as it was, so a form half filled
in or a counter at 7 stays that way while you change how it looks (see
[Keeping state when you save](#keeping-state-when-you-save)). Press Alt+X
on it and click any part of the app to see which line of your Python makes
it, and why it shows what it shows (see
[From the page to your Python](#from-the-page-to-your-python)). It works
offline: Tailwind's in-browser compiler comes with spidder,
so the page loads nothing from the internet. `spidder build` writes a folder
ready for any static host, and removes what its last build wrote there that
this one does not, so a page you deleted doesn't stay online (it lists what
it wrote in `dist/.spidder-files`, and leaves any other file in the folder
alone). Its Tailwind CSS is made automatically, offline too: Tailwind comes
with spidder, so there is nothing to install and nothing to download.

In VS Code, install the [spidder extension](https://marketplace.visualstudio.com/items?itemName=spidder.spidder)
(`code --install-extension spidder.spidder`; for Cursor and VSCodium it is on
[Open VSX](https://open-vsx.org/extension/spidder/spidder)): it underlines
spidder's errors as you type, with a quick fix for a misspelled name,
shows above each value what it updates on the page, completes Tailwind
classes in `className`, shows your app beside the code as you work, stops
at breakpoints on your Python, runs your tests from the editor, makes new
apps, and runs `spidder dev`, `build` and `explain` from the Command
Palette. The
[guide to the extension](https://spidder.in/docs/vscode) shows how to use
each.

`spidder docs` lists the pages of this README and the components by name, and
`spidder docs forms`, `spidder docs Select` or `spidder docs upload` prints a
page, a component's parameters, or where a word is mentioned. It is built
into the program, so it is about the version you have, for you and for an AI
tool that writes your app.

To build the package from this repository instead:

```sh
pip install maturin && maturin build --release   # wheel in target/wheels/
```

A single file works too, without a project: `spidder dev counter.py`, or
`spidder counter.py --out-dir dist` to compile it. The command is also
installed as `spidderc`, its original name, so older scripts keep working.

To use a build in your own page:

```js
import { mount } from "./runtime.js";
import { Counter } from "./counter.js";

const unmount = mount(Counter, document.getElementById("app"));
```

### With an AI tool

Most AI coding tools have seen little spidder: it is newer than what they
learned from. So a new project has a guide for them, `AGENTS.md`. It is short
on purpose: it says what is different in spidder, sends the tool to
`spidder docs` for the rest, and asks it to run `spidder check`,
`spidder test` and `spidder build` before it says the app is done.
`CLAUDE.md` has one line, which reads the guide in for Claude Code.

For a project you already have, run this in its folder:

```sh
spidder agents
```

It writes both files, or adds to the ones you have. What you wrote stays:
spidder's part of `AGENTS.md` is between two comments, and only that part is
ever replaced. Run it again after you upgrade spidder, to bring the guide up
to date. Commit both files, so everyone's tool reads them.

## How it works

<p align="center">
  <img alt="How spidder works. At build time, the spidder command compiles app.py in four stages: parse, analyse (where every decision is made), the IR, and codegen to JavaScript; spidder explain reads the same IR, spidder dev serves the result with live reload, and spidder build writes one minified bundle with Tailwind CSS. In the browser, the component body runs once and wires each live value to the node that shows it, so a click updates the signal, re-runs its one effect, and writes exactly one text node." src="https://raw.githubusercontent.com/spidder-dev/spidder/main/.github/assets/how-it-works-animated.svg" width="900">
</p>

The compiler works out at build time which DOM node each value feeds. When a
value changes, exactly that node is written. The component body runs **once**,
at construction — it is never re-run, so nothing is diffed and no virtual tree
exists. This is the Solid.js / Leptos model, reached from Python.

In spidder's words ([docs/CONCEPTS.md](docs/CONCEPTS.md)): a component is
**built once**; anything that can change is a **live value**; each compiled
link from a live value to the one thing on the page it writes is a **wire**.
A change writes along its wires and **nothing re-runs**. You can print them:

```
$ spidder explain examples/counter.py
Counter (line 5)
  count  state, line 6
    → text in <h1>                             line 9

1 component · 1 live value · 1 wire
3 elements and 1 text node are built once and never written again.
```

Compare the generated output for the counter above: the `<h1>` text gets its own
text node and its own effect, while the static `"Increment"` label gets neither.

`spidder explain --json` prints the same as one line of JSON, for editors:

```json
{"version":1,"file":"examples/counter.py","components":[{"name":"Counter","line":5,"column":5,"values":[{"name":"count","kind":"state","detail":null,"line":6,"column":5,"handler_reads":1,"wires":[{"target":"text in <h1>","line":9,"column":9,"context":null}]}],"static_elements":3,"static_texts":1}],"totals":{"components":1,"values":1,"wires":1,"static_elements":3,"static_texts":1}}
```

Each live value has a `kind` (`state`, `prop`, `fetched`, `sent`,
`computed`, `url`, `row`, `given`, `navigation` or `shared`), where it is made,
how many event handlers read it, and its wires: each one's `target`, where
it is, and when it is written if that is limited (`"in each row"`). Lines
and columns count from 1, and columns count characters, as in
`spidder check --json`; a place there is none of, such as shared state made
in another file, is `null`.

## Conditional rendering

Use Python's own conditional expression. There is no new syntax to learn.

```python
div(
    p("Details") if is_open else p("Hidden"),      # swap subtrees
    span("Too many clicks") if count >= 3 else None,  # None renders nothing
    button("Hide" if is_open else "Show"),          # text only: one node, rewritten
)
```

Only the condition's *truthiness* is tracked: when `count` goes from 3 to 4,
`count >= 3` stays true and the branch is left alone. A hidden branch is never
built. A removed branch's effects are disposed, so they stop updating.

An `if` statement in the body works out a value (see
[the component body](#the-component-body)); what is shown is chosen in the
view, so a `return` under an `if` is an error that says to write
`return p("Loading...") if loading else ul(...)`.

## Lists

A list comprehension renders a list. `key=` on the row element gives each row
a stable identity; without it, rows are keyed by the item itself.

```python
ul([li(todo["text"], key=todo["id"]) for todo in todos])
ul([li(t["text"], key=t["id"]) for t in todos if not t["done"]])   # filtered
div([h2("Todo")] + [p(t["text"], key=t["id"]) for t in todos])     # with more
```

Lists are values. Build a new one and pass it to the setter:

```python
set_todos(todos + [{"id": 4, "text": "New", "done": False}])          # add
set_todos([t for t in todos if t["id"] != todo["id"]])                 # remove
set_todos([{**t, "done": True} if t["id"] == todo["id"] else t for t in todos])  # update
set_todos(list(reversed(todos)))                                       # reorder
```

In-place mutation is rejected, because the UI would never hear about it:

```
error: `todos.append(...)` changes the value in place, so the UI never hears about
it. Build a new value and pass it to the setter instead: `set_todos(todos + [item])`
```

When the list changes, rows with surviving keys are kept, rows with vanished
keys are disposed, and only new keys are built. Kept rows that are already in
order stay put, so the DOM work is minimal, measured on 1,000 rows:

| Change | Nodes moved | Elements created |
|---|---|---|
| Swap two rows | 2 | 0 |
| Append one row | 1 inserted | 1 |
| Edit one row's text | 0 | 0 |
| Move last row to front | 1 | 0 |
| Reverse all | 999 (the minimum) | 0 |

Python's rules apply where JavaScript differs: an empty list is falsy, `==`
compares lists and dicts by value, `sorted()` orders numbers numerically, and
values display as Python prints them (`['x']`, `True`, `None`).

## Classes first

For a big container, you can put its classes first: `div["..."](...)`.
It's the same as `className=`, so the container's layout reads before
what it holds:

```python
return div["flex items-center gap-3 rounded-xl border p-4"](
    Avatar(person["name"], size="sm"),
    div(
        p(person["name"], className="text-sm font-medium"),
        p(person["role"], className="text-xs text-zinc-500"),
    ),
    Button("Message", variant="secondary", size="sm"),
)
```

- **Use the brackets on a parent that holds several lines of children**,
  and `className=` everywhere else.
- **One or the other:** an element with both is an error that says which
  to keep. The brackets take one string, or an expression giving one:
  `div["px-2 " + ("bg-red-50" if error else "")](...)`.
- **Elements only.** Components take `className=`: `Card(..., className="p-4")`.

## Styling without Tailwind

If you'd rather not write classes, give `style=` a dict:

```python
from spidder import button, component, div, p, state

CARD = {"padding": 24, "border_radius": 12, "background": "white"}


@component
def App():
    likes, set_likes = state(0)
    return div(
        p("Likes: ", likes, style={"font_size": 20, "color": "crimson" if likes > 9 else "black"}),
        button("Like", on_click=lambda: set_likes(likes + 1), style={"padding": "8px 16px"}),
        style={**CARD, "max_width": 320},
    )
```

- **Names** are CSS's, with `_` or `-`: `"font_size"` and `"font-size"` are
  the same. React's `"fontSize"` works too, and a custom property,
  `"--gap"`, keeps its name. `spidder check` and your editor warn about a name
  that is no property, and say which one was meant.
- **A number is pixels**: `"padding": 24` is `24px`. A property that takes a
  plain number, such as `"opacity"`, `"line_height"` or `"z_index"`, gets one.
- **`None` or `False` leaves a style out**: `{"color": "red" if late else None}`.
- **A value can come from anywhere**: state, a prop, a helper, another dict.
  A click that changes one writes that element's `style` and nothing else.
- **A value sets its own property only.** One that came from a visitor,
  `"red; position: fixed"`, isn't a colour, so it does nothing. In text you
  put together yourself, `style=f"color: {color}"`, it would do both.

A `style` can't say what happens on hover, in dark mode or on a small screen:
that's how CSS works. Use a class for those, such as `hover:bg-zinc-100`. The
two work side by side on one element, and where they disagree, `style` wins.

## Components and props

A component is a function, and its props are its parameters. Several
components can live in one file. The page starts with the last one, so put
`App` at the end, below the components it uses; the others can be in any
order.

```python
from typing import Callable


TONES = {"slate": "bg-slate-100 text-slate-700", "green": "bg-green-100 text-green-700"}


@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className="rounded px-2 " + TONES[tone])


@component
def Card(title: str, *children):
    return div(h2(title), children, className="rounded-xl border p-6")


@component
def TaskRow(task: dict, on_delete: Callable[[int], None]):
    return li(
        span(task["text"], className="line-through" if task["done"] else ""),
        Badge("done" if task["done"] else "open"),
        button("Delete", on_click=lambda: on_delete(task["id"])),
    )
```

```python
Card(
    "Tasks",
    ul([TaskRow(t, key=t["id"], on_delete=lambda id: set_tasks([x for x in tasks if x["id"] != id]))
        for t in tasks]),
)
```

- **Props stay surgical.** `Badge(f"Count {count}")` passes a getter, not a
  value. When `count` changes, the badge's one text node is rewritten; the
  badge's body does not run again.
- **`children`** holds elements: a `*` parameter such as `*children` takes
  the call's extra positional arguments, as in Python, so
  `Card("Tasks", p("a"), p("b"))` places both; a parameter named `children`
  takes them as `children=[...]`. The component builds them where it places
  them, so `children if is_open else None` never builds hidden children, and
  disposes them when they are hidden again.
- **Both ways at once.** A component that takes content by position and by
  `children=`, as `spidder.ui`'s will, declares both:
  `def Stack(*items, children=None, gap="md")`, placed as
  `div(items, children)`. `Stack(p("a"), p("b"))` and
  `Stack(children=[...])` are then both valid Python, for editors too. As in
  Python, `children=` can't fill a `*children` parameter, and the arguments
  before it fill the declared parameters first: in `Card(p("a"))`, `p("a")`
  is the `title`.
- **Callbacks** are parameters named `on_*` or annotated `Callable`. They take
  a lambda, which can have parameters, or another component's callback
  passed on unchanged. One that defaults to `None` is optional: test it,
  `if on_open:` or `on_open is None`, in the view or in a handler, before
  calling it.
- **Type hints count.** `items: list` makes `not items` true for an empty
  list, as in Python. `Callable[[int], None]` makes calling it with the wrong
  number of arguments a compile error.
- **Components can be list rows**, keyed like elements, as long as they
  render exactly one element.

### Props that build elements

A prop annotated `Callable[[...], Element]` builds elements from values the
component gives it, wherever the component calls it. The caller passes a
lambda that returns elements, or `None` for the component's own:

<!-- example
PEOPLE = [{"id": 1, "name": "Ada"}]
-->
```python
from typing import Callable
from spidder import Element


@component
def Grid(rows: list, cell: Callable[[dict, str], Element] | None = None):
    return table(children=[
        tr(children=[
            td(cell(row, key) or span(str(row[key])) if cell else span(str(row[key])), key=key)
            for key in ["name", "id"]
        ], key=row["id"])
        for row in rows
    ])


@component
def People():
    people, set_people = state(PEOPLE)
    return Grid(
        people,
        cell=lambda row, key: button("Delete", on_click=lambda: set_people(
            [p for p in people if p["id"] != row["id"]]))
        if key == "id" else None,
    )
```

- **The lambda belongs to the caller**, so it can use the caller's state and
  setters, as the Delete button does.
- **What it is given is live.** When a row's data changes, what the lambda
  built updates in place, like any list row; nothing is built again.
- **`None` gives the component's own.** `cell(row, key) or span(...)` shows
  the span wherever the lambda gives `None`. When the lambda's choice
  changes (`Badge(...) if row["vip"] else None`), the cell is swapped, and
  only then.
- **Checked when you compile:** the lambda takes as many arguments as the
  hint says, the default is `None`, and the component calls it with that
  many. Calling it when the caller passed none raises `TypeError`, as Python
  would, so a component tests it first: `... if cell else ...`.

Calls are checked against the signature, at compile time:

```
error: `Badge()` has no parameter `color` (it takes: label, tone)
  --> app.py:11:25
   |
11 |     return Badge("New", color="green")
   |                         ^
```

So are the values, where the compiler knows them: a list given for
`label: str` is refused. A number, a bool, a date or an object of one of the
app's classes is a [warning](#checking-an-app) that says how to give it as
text (`str(count)`, `day.isoformat()`). A value it can't be sure of, such as
a loop variable, is left to the page.

## Forms

A handler can take one parameter, which receives the event's **value**, not
an event object: the text typed, the box ticked, the option picked, the key
pressed.

```python
form(
    on_submit=lambda: (set_todos(todos + [text]), set_text("")) if text else None,
    children=[
        input(value=text, on_input=lambda t: set_text(t)),
        button("Add", type="submit"),
    ],
)
```

| Event | The parameter is |
|---|---|
| `on_input`, `on_change` on a text field, textarea or select | the text, a `str` |
| the same on a checkbox or radio | ticked or not, a `bool` |
| the same on a number or range input | a number, or `None` when empty |
| `on_keydown`, `on_keyup` | the key's name, e.g. `"Enter"` |
| `on_scroll` | how far down the element is scrolled, in pixels (its `scrollTop`) |

`on_<event>` listens for the DOM event of that name, written as the browser
writes it: `on_dblclick`, `on_mouseenter`, `on_keydown`. A name close to one
of the browser's events but not one of them, such as `on_clik`,
`on_double_click` or `on_hover`, is an error that names the event meant,
since its handler would never run. Any other name listens for a custom event
of that name, from JavaScript or a web component.

A setter can be passed directly when the event gives a value:
`on_input=set_text` is `lambda t: set_text(t)`. A tuple runs several calls
in order, and `... if test else ...` picks one. Submitting a form never
reloads the page.

A handler that does more is a function of the component's own, defined in
its body and passed by name, to an element or a child's callback prop:

```python
def add():
    if not text.strip():
        return
    set_todos(todos + [text.strip()])
    set_text("")

form(on_submit=add, children=[input(value=text, on_input=set_text), button("Add")])
```

`every`, `after`, `on_mount` and `on_cleanup` take one by name too, when it
needs no value: `every(1, tick)`.

It is plain Python, as a [helper](#everyday-python) is, that may also call
setters, callback props, request functions, `navigate` and `focus`, and the
component's other functions. It reads what is current when it runs, and
that includes its own changes: after `set_count(count + 1)`, `count` is
already the new value, where a Python name would still hold the old one.
When it needs the value from before, it keeps it first:

```python
def remove(index):
    was = rows                                 # before the change
    set_rows(rows[:index] + rows[index + 1:])
    focus(f"row-{min(index, len(was) - 2)}")   # `rows` here is already shorter
```

`spidder check`, `spidder dev` and the editor warn when a handler reads a
state after calling its setter, or a function of the component's that
calls it.

### Ids and keyboard focus

Screen readers need some elements tied together: a field to its error, a tab
to its panel. HTML ties them by id, and an id must be unique on the page,
even when a component is used twice. `unique_id()`, on a line of a
component's body, gives one for each copy of the component:

```python
@component
def Field(label: str, value: str, on_input: Callable[[str], None], error: str = ""):
    field = unique_id("field")          # "field-sp1", then "field-sp2"
    return div(children=[
        input(value=value, on_input=on_input, aria_label=label,
              aria_describedby=f"{field}-error" if error else None),
        span(error, id=f"{field}-error") if error else None,
    ])
```

`focus(id)` in a handler moves the keyboard focus to the element with that
id, once the page shows what the handler changed, so it can be one the same
handler made appear. Arrow keys between tabs, say:

```python
on_keydown=lambda key: (set_selected(i + 1), focus(f"{tabs}-{i + 1}"))
if key == "ArrowRight" else None
```

No element has the id: nothing happens. A release build ships each of them
only to an app that uses it: under 100 bytes gzipped.

## Everyday Python

Arithmetic, the common builtins, string and dict methods, slices, unpacking
and format specs work, and they behave as CPython does: `-7 // 2` is `-4`,
`round(2.5)` is `2`, `1 / 0` raises `ZeroDivisionError`.

```python
TAX = 0.2                                   # constants at the top of a file


def initials(name):                         # and helper functions
    words = name.split()
    return "".join([word[0].upper() for word in words])


@component
def Invoice():
    name, set_name = state("ada lovelace")
    items, set_items = state([{"name": "Tea", "price": 4.5, "qty": 2}])
    return div(
        p(f"Invoice for {initials(name)}"),
        ul([li(f"{i}. {item['name']:<10} {item['qty']} × {item['price']:.2f}", key=item["name"])
            for i, item in enumerate(items, 1)]),
        p(f"Total: {sum([x['price'] * x['qty'] for x in items]) * (1 + TAX):,.2f}"),
    )
```

The top of a file holds `NAME = value`, `def`, `class` and imports. A line
that would do something when the file runs, `PEOPLE.sort()`, `N += 1` or a
`for` loop, is an error rather than left out: write the value it should end
up with, `PEOPLE = sorted([...])`. `if __name__ == "__main__":` and
`if TYPE_CHECKING:` blocks are for plain Python and are left out.

| Kind | Supported |
|---|---|
| Operators | `+ - * / // % **`, unary `-`; `*` repeats strings and lists |
| Builtins | `len range enumerate zip min max sum abs round str int float bool any all list reversed sorted divmod pow chr ord hex oct bin repr format dict print hash`; `sorted(xs, key=len, reverse=True)`, `max(words, key=len, default="")`, `round(x, ndigits=2)`, `pow(b, e, mod)`, `dict(pairs, extra=1)`; `print(...)` writes to the browser's console. A builtin added since an app could define its own function by that name (`hex`, `format`, `print`, ...) gives way to the app's |
| Functions as arguments | `map(str, xs)`, `map(str.upper, words)`, `filter(lambda x: x > 0, xs)`, `filter(None, xs)`, with a lambda, a builtin, a `str` method, a helper or a `@js` function; they give lists |
| Functions in dicts | `{"key": "total", "format": money}`: a helper by its name, or a lambda, called as `column["format"](value)` with its values in order; one a component makes can read its state, and what it shows follows |
| Types | `isinstance(x, int)`, `isinstance(x, (list, dict))`, for `str int float bool list tuple set dict` and your own classes; `issubclass(Square, Shape)`, `type(x).__name__`, `type(a) == type(b)`, `getattr(obj, "name", default)`, `hasattr(obj, "name")` |
| Tuples | `(x, y)`, `(item,)`, `return low, high`, `tuple(xs)`; they print, compare and join as Python's do, `enumerate`, `zip` and `.items()` give them, and they cannot change |
| Sets | `{1, 2}`, `set()`, `set(xs)`, `{t for t in tags}`, `in`, `len`, `\| & - ^`, `<=` and `<` as subset, `union intersection difference symmetric_difference issubset issuperset isdisjoint`; a helper's own set can `add discard remove update clear`. `1` and `True`, or two equal tuples, are one item, and a list cannot be one. A set keeps the order items were added in, where Python's order is its own |
| Methods | `upper lower casefold swapcase strip lstrip rstrip capitalize title split rsplit splitlines partition rpartition join replace removeprefix removesuffix startswith endswith find rfind index rindex count center ljust rjust zfill format`, the tests `isdigit isdecimal isnumeric isalpha isalnum isspace isupper islower istitle`, `index count copy` on lists and `get keys values items copy` on dicts. Positions count UTF-16 units, as `len()` and slices do; widths count characters, as format specs do |
| Comprehensions | `[x for x in xs if x]`, several `for` clauses, `[x for row in rows for x in row]`, dicts, `{k: v for k, v in pairs}`, sets, and generator expressions, `sum(x for x in xs)`, which make their whole list at once |
| Unpacking | `a, b = b, a`, `first, *rest = xs`, `for i, (a, b) in enumerate(pairs)`, `[*a, *b]`, `(*a, x)`, `{*a, *b}`, and `(n := len(xs))` in a helper |
| Indexing | `xs[i]`, `d[key]`, slices `xs[1:3]`, `s[::-1]` |
| Dicts | `{"a": 1, **more}`, `dict(xs)`, `{k: v for k, v in pairs}`, `in`, `len`, `\|` of two: a new dict, where the second one's values win; a helper's own dict can `update pop setdefault popitem clear` |
| Dict keys | strs, and also ints, floats, `True`/`False`, `None`, tuples of them, dates, enum members and frozen records: `{(0, 1): "start"}`, `counts[3] += 1`, `dict.fromkeys(ids, 0)`. As in Python, `1`, `1.0` and `True` are one key while `1` and `"1"` are two, a list cannot be a key, and a dict keeps the order keys were added in (see [Dict keys](#dict-keys)) |
| f-strings | `{x:.2f}`, `{n:05d}`, `{x:,}`, `{s:>10}`, `{x:.1%}`, `{x!r}`, `{x=}` |
| Standard library | `import math` (see [Python's `math`](#pythons-math)), `import random` (see [Python's `random`](#pythons-random)), `import json` (see [Python's `json`](#pythons-json)), `import datetime` (see [Python's `datetime`](#pythons-datetime)), `zoneinfo` (see [`zoneinfo`](#pythons-zoneinfo)), `import time` and `import uuid` (see [`time` and `uuid`](#pythons-time-and-uuid)), `Counter` and `defaultdict` (see [`collections`](#pythons-counter-and-defaultdict)), `deque` (see [`deque`](#pythons-deque)), `namedtuple` and `NamedTuple` (see [Named tuples](#named-tuples)), `import itertools` and `functools.reduce` (see [`itertools`](#pythons-itertools-and-functoolsreduce)), `functools.partial` (see [`partial`](#functoolspartial)), `import statistics` and `string` (see [`statistics`](#pythons-statistics-and-string)), `import re` (see [`re`](#pythons-re)); `from urllib.parse import quote, quote_plus, urlencode`, for text in a URL |

A plain assignment in a component is a **computed value**, recalculated
once when what it reads changes, with no dependency list:

```python
TAX = 0.2

@component
def Cart():
    items, set_items = state([])
    total = sum([i["price"] * i["qty"] for i in items])
    tax = total * TAX
    return p(f"{len(items)} items, {total + tax:,.2f}")
```

The places that show it are written only when the result is different, and
`spidder explain` shows the chain: `items → total → text in <p>`.

Records are `@dataclass`es:

```python
from dataclasses import dataclass, field, replace, asdict

@dataclass
class Todo:
    id: int
    text: str
    done: bool = False
    tags: list = field(default_factory=list)

todos, set_todos = state([Todo(1, "milk")])           # in a component
set_todos([replace(t, done=True) if t.id == id else t for t in todos])
[Todo(**row) for row in rows]                           # from a server's JSON
post_todo(asdict(todo))                                 # back to a dict, to send
```

A call is checked against the fields when it compiles (`Todo(1)` is missing
`text`), and `Todo(**row)` when it runs. Records print, compare and refuse
to go in a set as Python's do, and reading a field they do not have raises
`AttributeError`. A dict's keys are not fields: `ACCOUNT.name` of a dict is
an error when it compiles that says to write `ACCOUNT["name"]`. A record is
not changed in place: `todo.done = True` is an error that says to write
`replace(todo, done=True)`, which is how a live value is updated anyway. A record may have methods too; see
[Classes](#classes).

A helper is plain Python, run each time it is called: `if`/`elif`/`else`,
`for` and `while` with `break`, `continue` and `else`,
`try`/`except`/`else`/`finally`, `raise`, `assert`, any number of
`return`s, `x += 1`, and `a, b = b, a + b`:

```python
def summary(orders):
    counts = {}
    total = 0
    for order in orders:
        if order["status"] == "cancelled":
            continue
        counts[order["status"]] = counts.get(order["status"], 0) + 1
        try:
            total += float(order["amount"])
        except ValueError:
            pass
    return {"counts": counts, "total": total}
```

It may change a list or dict **it made itself** (`append`, `extend`,
`insert`, `pop`, `remove`, `clear`, `sort`, `reverse`, `update`,
`setdefault`, `popitem`, `xs[i] = v`, `del d[k]`), and use what `pop`,
`setdefault` and `popitem` give: `top = stack.pop()`. One
it was given belongs to the caller, perhaps a component's live value, so
changing it is a compile error that says to change a copy:
`mine = list(items)`. Errors are Python's: `except LookupError` catches a
`KeyError`, reading a local before it is set raises `UnboundLocalError`, and
`except ValueError as e` gives the message as `e`, while `repr(e)` names
the class too, `ValueError('bad value')`, as Python's does. Calls to a helper are
checked like component calls, and a live value passed to it stays live:
`p(money(price))` updates when `price` changes.

A list in a dict the helper filled with new values only is its own too, so
grouping works as in Python:

```python
def by_letter(words):
    groups = {}
    for word in words:
        groups.setdefault(word[0], []).append(word)
    return groups
```

and so does `counts[key].append(x)` on a `defaultdict(list)` it made.

Helpers also take:

- **`match`**, with values, `None`/`True`/`False`, sequences
  (`case [first, *rest]:`, never a `str`), mappings
  (`case {"type": kind, 0: first, **others}:`), classes
  (`case int(n):`, `case Point(x=0, y=y):` for a class of yours), `|`,
  `as`, `_` and `if` guards;
- **`*args`, `**kwargs` and `/`**: `def total(first, *rest, scale=1, **extra)`,
  called with `total(1, *xs, **options)`;
- **generators**: `yield`, `yield from`, `iter()` and `next()`. A `for`
  loop, `next()`, `yield from`, `in`, `any()` and `all()` take a generator
  a value at a time, and a loop that breaks leaves it to go on from there;
  other builtins (`list`, `sum`, `zip`, ...) take all of it, so give those
  a generator that ends;
- **functions inside functions**, recursive ones included, with
  `nonlocal`, and `global` for a constant of the file the helper sets;
- **`with suppress(KeyError):`** from `contextlib`, and `with` on an
  object of your own with `__enter__` and `__exit__` (see
  [Classes](#classes)).

Every helper in [tests/fixtures/parts/logic.py](tests/fixtures/parts/logic.py)
is run in CPython and compiled by spidder, and the answers must match, errors
included (`tests/helpers.mjs`). One difference from Python: JavaScript has
one number type, so a whole float shows its `.0` only where the compiler can
tell it is a float (see the known gaps under [Status](#status)); format it
(`f"{x:.1f}"`) when the decimal point must show.

### The component body

The body may work a value out step by step, as a helper does: `+=`, a name
set again, `if`, `for` and `while`, `try`, `match`, unpacking, and
changes to a list or dict it made itself.

```python
shown = todos
if hide_done:
    shown = [t for t in todos if not t["done"]]
left = 0
for t in todos:
    if not t["done"]:
        left += 1
first, *rest = names
label = lambda n: f"{n} left"     # a function of its own, for the view
return div(p(label(left)), ul([li(t["text"]) for t in shown]))
```

Each block is one computed value for the names it sets, worked out again
when what it reads changes; the view reads the latest. The body still runs
once, and the rules that keep it a description of the page stay:

- State is changed in handlers, never in the body: `count += 1` there is an
  error that says to call `set_count`. In a handler it is an error too: as
  in Python, it makes `count` a new local name, which can't be read before
  it is set.
- A name the view reads must be set on every path through a block: give it
  a value before the block.
- A function that changes state is called from a handler, not the view.

### Dict keys

A dict is a plain JavaScript object, so a dict whose keys are all strs costs
what it always did. Other keys work too:

```python
grid = {(0, 0): "start", (2, 3): "goal"}
by_day = {date(2024, 1, 2): 3}
counts = Counter([3, 1, 3])              # counts 3 and 1, not '3' and '1'
seen = dict.fromkeys(ids, False)
```

A key that is not a str is stored under a coded name, with the key itself
kept beside the dict, so `keys()`, `items()`, `for`, `repr()` and `==` give
back the keys you put in. As in Python, `1`, `1.0` and `True` are one key,
`1` and `"1"` are two, and a list or a dict cannot be a key (`TypeError`).
The keys in [tests/fixtures/parts/logic.py](tests/fixtures/parts/logic.py)
(`keys_*`) are checked against CPython.

- **`json.dumps()` and request bodies** (`post`, `put`, `patch`) write keys
  as Python's `json` does: `1` as `"1"`, `True` as `"true"`, `None` as
  `"null"`, and a tuple key is a `TypeError` unless `skipkeys=True`.
- **A dict with such keys, passed to an `@js` function,** shows JavaScript
  the coded names, not the keys; convert it first, `{str(k): v for k, v in
  d.items()}`.
- **Keys that are strs of digits come first**: `list({"b": 1, "10": 2})` is
  `["10", "b"]`, where Python gives `["b", "10"]`, because JavaScript orders
  an object's whole-number names before the rest. Int keys are not affected:
  `list({5: 1, 1: 2})` is `[5, 1]`.

### Classes

A class at the top of a file may have `__init__`, methods, `@property`,
`@staticmethod`, `@classmethod`, class attributes and one base class, with
`super()`; `ABC` and `@abstractmethod` stop an abstract class being made.

```python
class Stack:
    LIMIT = 10

    def __init__(self, items=None):
        self.items = list(items) if items else []

    def push(self, item):
        if len(self.items) >= self.LIMIT:
            raise OverflowError("full")
        self.items.append(item)

    @property
    def top(self):
        return self.items[-1] if self.items else None

    def __len__(self):
        return len(self.items)

    @classmethod
    def of(cls, *items):
        return cls(items)
```

The dunder methods Python calls for you work too: `__str__` and `__repr__`,
`__eq__` and `__hash__` (a class with neither compares and hashes by
identity, as Python's does), `__lt__` or `__gt__` for `sorted` and `<`,
`__add__`, `__sub__`, `__mul__`, `__truediv__`, `__floordiv__`, `__mod__`,
`__or__` and `__and__` with their `__r...__` forms, `__neg__`, `__pos__` and
`__abs__`, `__bool__`, `__len__`, `__contains__`, `__getitem__`, `__iter__`
and `__next__`, and `__enter__` and `__exit__` for `with`.

Also:

- **`@dataclass`** records may have methods, `__post_init__`, a base class,
  `ClassVar` attributes, `order=True` and `frozen=True`;
- **`Enum`**, with `auto()`: `Color.RED`, `Color("red")`, `Color["RED"]`,
  `.name`, `.value`, `for c in Color`, `len(Color)`, and an equal value
  makes an alias;
- **`TypedDict`** is a dict whose keys are checked when it compiles:
  `Movie(title="Up")` is missing `year`, unless that key is
  `NotRequired[int]` or the class has `total=False`. For a key Python can't
  write as a name, there is the call form:
  `Line = TypedDict("Line", {"class": str, "unit-price": float})`;
- **error classes**: `class NotFound(LookupError): pass`, raised and caught
  as Python's are, `except LookupError` included.

Spidder never changes a live value in place, so an object can be changed
only where it is certain no one else holds it. A method that sets
`self.x`, or changes it in place, changes the object. It may be called on
`self` in a method, on an object the function made (`s = Stack()`), and on
`self.attr` when the class always gives `attr` an object of its own.
Elsewhere, for example on a parameter, the call is a compile error. That
error says to give the class a method that returns a new object instead,
which is what a component's state needs anyway:
`set_stack(stack.pushed(4))`. For the same reason, a method may change
`self.items` in place only when every assignment gives it a new list
(`list(items)`, `[]`). A dataclass field it changes must be copied first, in
`__post_init__`.

Not compiled yet: `IntEnum`, `StrEnum` and `Flag`; `NamedTuple`; an error
class's own attributes (`except NotFound as e` gives the message, as for
every error); `__call__`, `__setitem__`, `__getattr__` and `__format__`;
`NotImplemented`; and builtin types as values (`x = int`; use
`type(x).__name__`). `__exit__` is given the error's name as its first
argument, not the class. An object printed with no `__repr__` shows
`<Stack object>`, with no address, and a class `<class 'Stack'>`, with no
module. `obj["k"]` on an object whose class is
not known where it is read does not call `__getitem__`, and an object
`with Timer() as t:` gives is not one the function made, so `t` cannot be
changed. A subclass this file does not import is not seen here: if it
overrides a method with one that changes the object where the base's does
not, a function here given one may change it.

### Python's `math`

```python
import math
from math import pi, sqrt

def disc(r):
    return f"{pi * r ** 2:.2f} cm², {math.ceil(2 * pi * r)} cm round"
```

`import math`, `import math as m` and `from math import sqrt` all work, in
components, helpers and constants:

| Kind | Names |
|---|---|
| Rounding and signs | `ceil floor trunc fabs copysign fmod isclose isfinite isinf isnan` |
| Whole numbers | `gcd lcm factorial comb perm isqrt prod` |
| Roots, powers, logarithms | `sqrt cbrt exp exp2 expm1 log log2 log10 log1p pow` |
| Sums | `fsum`, the exact sum of floats, rounded once |
| Angles and distances | `sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh degrees radians hypot dist` |
| Values | `pi e tau inf nan` |

Each gives CPython's answer and raises CPython's error, with its message:
`math.sqrt(-1)` raises `ValueError: expected a nonnegative input, got
-1.0`. 250 calls are checked against CPython (`tests/stdlib.mjs`). Three
differences:

- **A logarithm, root or sine may differ in its last binary digit.** The
  browser has its own maths library, not the C one CPython uses:
  `math.log(81, 3)` is `4.000000000000001` in the browser and `4.0` in
  CPython. Round (`round(x, 9)`) or compare with `math.isclose` rather than
  `==`.
- **Ints past 2\*\*53 are not exact**, as everywhere in spidder:
  `factorial(22)` is right, but `factorial(23)` is off in its last digits,
  and `factorial(25)` shows as `1.5511210043330986e+25`.
- **A whole float counts as an int**, as everywhere in spidder:
  `math.factorial(5.0)` gives 120, where CPython raises `TypeError`.

An app that does not import `math` ships none of it, and one that does
ships only the functions it calls. A function spidder does not compile yet,
such as `math.gamma` or `math.erf`, is a compile error that lists the ones
it does.

### Python's `random`

```python
import random
from random import choice, randint

def deal(cards):
    mine = list(cards)
    random.shuffle(mine)
    return mine[:5]

button("Roll", on_click=lambda: set_roll(randint(1, 6)))
```

`random`, `uniform`, `randint`, `randrange`, `choice`, `choices` (with
`weights=`, `cum_weights=` and `k=`), `sample` (with `counts=`),
`shuffle`, `seed` and `getrandbits` work, by either kind of import. They
are CPython's own: the same generator (the Mersenne Twister), seeded the
same way, and the same steps on top of it, so after `random.seed(42)`,
`random.randint(1, 6)` gives what CPython gives, and so does every call
after it. The errors are CPython's too. Unseeded, the numbers come from the
browser's crypto randomness, as CPython's come from the system's. 88 calls
are checked against CPython, value for value (`tests/stdlib.mjs`).

- **`shuffle(x)` changes the list itself**, so a helper does it, on a list
  it made, as a line of its own: `mine = list(cards)`, then
  `random.shuffle(mine)`. On a component's value it is a compile error that
  says so; `random.sample(items, len(items))` gives a shuffled copy.
- **`seed()` takes an int or `None`.** CPython also takes text or a float
  with a fractional part; spidder raises `TypeError` for those. Ints past
  2\*\*53 are not exact, so they seed as their nearest float would.
- **The generator is one for the whole page**, as CPython's is one for the
  whole program: a seed in one helper changes what every later call gives.

### Python's `json`

```python
import json

def settings(text):
    try:
        saved = json.loads(text)
    except json.JSONDecodeError:
        saved = {}
    return {"theme": saved.get("theme", "light")}

p(json.dumps(order, indent=2, sort_keys=True))
```

`json.dumps(obj)` takes `indent=`, `sort_keys=`, `separators=`,
`ensure_ascii=`, `allow_nan=` and `skipkeys=`, by name, as in Python, and
writes what CPython writes: `", "` and `": "` between items unless told
otherwise, `\u00e9` for `é` unless `ensure_ascii=False`, `Infinity` and
`NaN` unless `allow_nan=False`, and CPython's errors for a set, a record or
a list that holds itself. `json.loads(text)` reads what CPython reads, into
dicts, lists, strs, numbers, bools and `None`, and raises CPython's
`JSONDecodeError`, with the same message and the same line, column and
character: `Expecting ',' delimiter: line 3 column 5 (char 14)`. It is a
`ValueError`, so `except ValueError` catches it too, as does `except
json.JSONDecodeError` or `JSONDecodeError` after `from json import
JSONDecodeError`. 95 cases are checked against CPython (`tests/stdlib.mjs`).
It is not JavaScript's `JSON`, which spaces, escapes and fails differently.

- **A whole float is written as an int**, as everywhere in spidder:
  `json.dumps(1.0)` is `1`, where CPython writes `1.0`. Ints past 2\*\*53
  are not exact, and are written as the floats they are:
  `json.dumps(10**20)` is `1e+20`.
- **`default=`, `cls=` and the file functions `dump` and `load` are not
  compiled**: a page has no files. Turn a record into a dict first, with
  `asdict()`.

### Python's `datetime`

```python
from datetime import date, datetime, timedelta, timezone

LAUNCH = date(2027, 2, 2)

def countdown(today):
    left = LAUNCH - today
    return f"{left.days} days, on {LAUNCH:%a %d %b}"

button("Tomorrow", on_click=lambda: set_day(day + timedelta(days=1)))
p(datetime.now(timezone.utc).isoformat(timespec="seconds"))
```

`date`, `datetime`, `time`, `timedelta` and `timezone` work by either kind
of import (`datetime.date` after `import datetime`), with what they do in
CPython:

| | |
|---|---|
| Making them | `date(2024, 1, 31)`, `datetime(2024, 1, 31, 10, 30, tzinfo=timezone.utc)`, `time(10, 30)`, `timedelta(days=1, hours=2)`, `timezone(timedelta(hours=5, minutes=30))`, `timezone.utc`, `ZoneInfo("Asia/Kolkata")` (see [`zoneinfo`](#pythons-zoneinfo)) |
| From now and from text | `date.today()`, `datetime.now()`, `datetime.now(tz)`, `datetime.today()`, `fromisoformat()`, `datetime.strptime(text, "%d/%m/%Y")`, `fromtimestamp()`, `date.fromordinal()`, `datetime.combine()` |
| Arithmetic | `day + timedelta(days=7)`, `later - earlier` (a timedelta), timedeltas added, scaled (`gap * 1.5`), divided (`gap / timedelta(hours=1)`, `gap // 2`) and negated |
| Comparing | `<`, `==`, `sorted()`, `min()`, `max()`, and dates in sets |
| Reading | `.year` to `.microsecond`, `.fold`, `.days`, `.seconds`, `weekday()`, `isoweekday()`, `toordinal()`, `total_seconds()`, `utcoffset()`, `tzname()`, `dst()`, `timestamp()` |
| Writing | `str()`, `repr()`, `isoformat()` (with `sep` and `timespec`), `strftime("%A %d %B")`, `f"{day:%d %b}"`, `ctime()` |
| Changing | `replace(day=1)`, `astimezone(tz)`, `.date()`, `.time()` |

Each gives CPython's answer, rounding included (`timedelta(seconds=1.5e-6)`
is two microseconds, rounded half to even), and raises CPython's error,
with its message: `date(2023, 2, 30)` raises `ValueError: day 30 must be in
range 1..28 for month 2 in year 2023`, and a naive datetime minus an aware
one raises `TypeError: can't subtract offset-naive and offset-aware
datetimes`. `strftime()` writes what CPython on Linux writes, `%c` and `%e`
included. 154 cases are checked against CPython, and local time against the
browser (`tests/stdlib.mjs`).

A release bundle ships only what the app uses: one that only makes dates
ships no `datetime`, `time` or `timezone`, and a method ships only when the
app calls it, so an app with no `strftime()` and no format spec ships none
of `strftime`'s code. The same goes for the methods of a `Counter`, a
pattern and a match.

- **Local time is the browser's**: `date.today()`, `datetime.now()` and a
  naive datetime's `timestamp()` use the visitor's clock and timezone. A
  `timezone` is a fixed offset, as CPython's is, and `astimezone()` with no
  zone gives the browser's offset at that moment, with no name
  (`UTC+05:30`, not `IST`). For a named zone, use `ZoneInfo`.
- **The clock is the browser's, to the millisecond**: `now()` has zeros in
  its last three digits of microseconds.
- **`strptime()` does not read `%U`, `%W`, `%G` or `%V`**, and reads only
  `UTC` and `GMT` for `%Z`: the rest raise `ValueError`.
- **Not compiled yet:** `isinstance(x, date)`, `isocalendar()` and
  `timetuple()`.
  A whole float counts as an int, as everywhere in spidder:
  `date(2024.0, 1, 1)` is a date, where CPython raises `TypeError`.

### Python's `zoneinfo`

```python
from datetime import datetime, timezone
from zoneinfo import ZoneInfo

CITIES = ["America/New_York", "Europe/Paris", "Asia/Kolkata"]

def meeting(start):
    return [f"{city}: {start.astimezone(ZoneInfo(city)):%H:%M %Z}" for city in CITIES]

meeting(datetime(2025, 3, 14, 15, tzinfo=timezone.utc))
# ['America/New_York: 11:00 EDT', 'Europe/Paris: 16:00 CET', 'Asia/Kolkata: 20:30 IST']
```

`ZoneInfo("Europe/Paris")` is a zone of the IANA time zone database, as in
CPython: a datetime in it has the zone's offset at that moment, summer time
included, so `astimezone()`, `utcoffset()`, `dst()`, `tzname()`,
`isoformat()`, `timestamp()`, `%z` and `%Z` give CPython's answers. A wall
time in an hour the clocks skip or repeat takes the offset its `fold`
picks, as PEP 495 says, and `astimezone()` sets `fold=1` on the second of a
repeated hour. Two datetimes in the same zone compare and subtract by their
clocks, as CPython's do (a day after noon is noon, across a change of
offset). There is one `ZoneInfo` per key, so `==` and dict keys work, and a
key the browser does not know raises `ZoneInfoNotFoundError`, a `KeyError`,
with CPython's message. 52 cases of `zoneinfo`, `time` and `uuid` are
checked against CPython (`tests/stdlib.mjs`).

A release ships `zoneinfo` only for an app that imports it: about 1 KB
gzipped, and about 2.4 KB more for one that asks for a zone's name
(`tzname()`, `%Z`).

- **The offsets are the browser's**, from its own copy of the database
  (`Intl.DateTimeFormat`). CPython reads the machine's: for a zone whose
  rules changed recently, an old browser or an old machine gives the old
  offset.
- **The names are tzdata's for each zone's offsets of today**: `EST`,
  `CEST`, `IST`, from a table in the runtime (`tools/zone-names.py` writes
  it), and `LMT` for local mean time. Another offset a zone had only in the
  past is written as tzdata writes an offset with no name (`+0630` for
  Kolkata in 1943, as in CPython), and a past offset equal to one of today's
  takes today's name: New York's war time of 1943 is `EDT` here, `EWT` in
  CPython.
- **`dst()` counts from the smaller of the year's two offsets**, which is
  CPython's answer for every zone whose summer time is ahead of its winter
  time, not for one the database writes the other way round
  (`Europe/Dublin`).
- **A `time` in a zone has no offset** (`utcoffset()` is `None`), as in
  CPython, unless the zone has had one offset ever (`UTC`, `Etc/GMT+5`).
- **A key differs from CPython's only where the two databases do**: the
  browser knows old names such as `US/Eastern` that a machine without
  tzdata's legacy package does not.

### Python's `time` and `uuid`

```python
import time
import uuid

started = time.perf_counter()
...
took = time.perf_counter() - started          # seconds, as a float

order_id = str(uuid.uuid4())                  # '9f0c1e1a-...'
user_key = uuid.uuid5(uuid.NAMESPACE_URL, "https://example.com/u/42")
```

From `time`: `time()`, `monotonic()`, `perf_counter()`, `monotonic_ns()`,
`perf_counter_ns()` and `strftime(format)` (the browser's local time, as
`datetime.now().strftime()` writes it). `monotonic()` and `perf_counter()`
are the browser's `performance.now()`, which browsers round, to 0.1 ms or
coarser, against timing attacks.

From `uuid`: `UUID(text)` (with or without `-`, `{}` and `urn:uuid:`),
`uuid4()` (from the browser's `crypto.getRandomValues`), `uuid5(namespace,
name)` (SHA-1, as CPython's), and `NAMESPACE_DNS`, `NAMESPACE_URL`,
`NAMESPACE_OID` and `NAMESPACE_X500`. A UUID has `.hex`, `.version` and
`.urn`, prints as CPython's (`str()` and `repr()`), compares (`==`, `<`,
`sorted()`) and is a dict key. A malformed one raises CPython's
`ValueError`.

- **`time.sleep()` is not compiled**: it would freeze the page. Use
  `after(seconds, fn)` on a line of a component's body; to wait after a
  click, have the handler show a component that has `after()` in its body
  (see [Lifetime and data](#lifetime-and-data)).
- **Not compiled yet:** `time_ns()`, `localtime()`, `gmtime()`,
  `uuid1()` (it needs the machine's address), `uuid3()` (MD5), and a
  UUID's `.int`, `.bytes` and `.fields`.

### Python's `Counter` and `defaultdict`

```python
from collections import Counter, defaultdict

def top_words(text):
    counts = Counter(text.lower().split())
    return counts.most_common(3)        # [('the', 4), ('cat', 2), ('sat', 1)]

def tally(votes):
    seen = defaultdict(int)
    for vote in votes:
        seen[vote] += 1
    return seen
```

Both are dicts, so everything a dict does they do: `for`, `in`, `len()`,
`.items()`, `.get()`, `json.dumps()`, `{**counts}`. A `Counter` gives `0`
for a key it lacks, without adding it, and has `most_common(n)`,
`total()`, `elements()`, `update()`, `subtract()`, and `+`, `-`, `|`, `&`,
`+c` and `-c`, which keep only counts above zero. A `defaultdict(list)`
gives a key it lacks a new `[]` (or `0` for `int`, `""` for `str`, and so on
for `float`, `bool`, `dict`, `set` and `tuple`), and keeps it, while `.get()`
and `in` leave it alone. `repr()` and `==` are CPython's. A helper may
count into one it made (`counts[word] += 1`, `counts.update(more)`), as
into any dict it made. 37 cases are checked against CPython
(`tests/stdlib.mjs`).

- **A `defaultdict`'s factory is a type**: `defaultdict(list)`, not
  `defaultdict(lambda: [])`. `Counter(a=1)` with counts by name is not
  compiled either; pass a dict, `Counter({"a": 1})`.
- **`OrderedDict` and `ChainMap` are not compiled yet.** A dict keeps its
  order.

### Python's `deque`

```python
from collections import deque

def reachable(edges, start):
    seen = [start]
    queue = deque([start])
    while queue:
        node = queue.popleft()
        for after in edges.get(node, []):
            if after not in seen:
                seen.append(after)
                queue.append(after)
    return seen

def last_three(events):
    recent = deque(maxlen=3)
    for event in events:
        recent.append(event)
    return list(recent)
```

A `deque` is a list that also adds and takes at its left end:
`append()`, `appendleft()`, `extend()`, `extendleft()`, `pop()`,
`popleft()`, `insert()`, `remove()`, `rotate()`, `reverse()`, `clear()`,
`count()`, `index()` and `.copy()`, with `maxlen` (a full deque drops from
the other end, `deque(items, 3)`), `len()`, `in`, `for`, indexing, `+`,
`==` and CPython's `repr()` (`deque([1, 2], maxlen=3)`). A helper changes
only a deque it made, as with a list. 25 cases of `deque`, named tuples
and `partial` are checked against CPython (`tests/stdlib.mjs`).

- **Adding or taking at the left moves the rest**: a deque here is an
  array, so `appendleft()` and `popleft()` are the array's `unshift()` and
  `shift()`, fast in browsers at the sizes a page holds but not the
  constant time CPython's take.
- **A deque can be sliced**, `queue[1:3]`, giving a list, where CPython
  raises `TypeError`.

### Named tuples

```python
from collections import namedtuple
from typing import NamedTuple

Card = namedtuple("Card", "rank suit")

class Point(NamedTuple):
    x: float
    y: float = 0.0

    def moved(self, dx):
        return self._replace(x=self.x + dx)
```

Both make a class whose values are tuples too: fields by name (`p.x`) and
by position (`p[0]`), unpacking (`x, y = p`), `len()`, `in`, `for`, `==`
and `<` (with each other and with a plain tuple), a hash (a dict key),
`repr()`, `_replace()`, `_asdict()`, `_make()` and `_fields`. A
`NamedTuple` class may have defaults and methods; it makes its own
`__init__`. `namedtuple()` takes its fields as one str or a list of strs,
and `defaults=`; it is called at the top of the file, where a class is
defined, with the name it is given (`Card = namedtuple("Card", ...)`).

- **`(1, 2) == p` is `False` when the plain tuple is on the left**, where
  `p == (1, 2)` is `True`, as in CPython. As a dict key, a named tuple
  and the plain tuple equal to it are two keys, where CPython's are one.
- **Not compiled:** `namedtuple()`'s `rename=` and `module=`, and a class
  that inherits from a named tuple.

### Python's `itertools` and `functools.reduce`

```python
from functools import reduce
from itertools import accumulate, combinations, groupby, batched

pairings = [f"{a} & {b}" for a, b in combinations(people, 2)]
days = list(batched(pairings, 2))
for letter, words in groupby(sorted(names), key=lambda n: n[0]):
    ...
best = list(accumulate(scores, max))          # the best so far, at each point
total = reduce(lambda acc, order: acc + order["qty"], orders, 0)
```

`chain` (and `chain.from_iterable`), `accumulate` (with `func` and
`initial`), `groupby`, `combinations`, `combinations_with_replacement`,
`permutations`, `product` (with `repeat`), `islice`, `zip_longest` (with
`fillvalue`), `pairwise`, `batched` (with `strict`), `compress`,
`takewhile`, `dropwhile`, `filterfalse`, `repeat(x, times)` and
`functools.reduce` work, by either kind of import, giving CPython's items in
CPython's order, and its errors. Where CPython gives an iterator, they give
a list, as `map` and `filter` do here: `for`, `list()`, `len()` and
indexing all work on it, and `groupby`'s groups are lists too. A function
argument is a lambda (of one argument, or two for `accumulate` and
`reduce`), a builtin (`len`, `str.upper`; `max` or `min` for two), or a
helper of the app. 64 cases are checked against CPython
(`tests/stdlib.mjs`).

- **`count()` and `cycle()` are not compiled**: they never end, and no list
  holds them. `range()` and `repeat(x, times)` do what a page needs of them.
- **Not compiled yet:** `starmap`, `tee`, `operator` (`itemgetter` and the
  like), `lru_cache` and `cmp_to_key`.

### `functools.partial`

```python
from functools import partial

def power(base, exponent):
    return base ** exponent

def squares(numbers):
    return list(map(partial(power, exponent=2), numbers))

button("Clear", on_click=partial(set_query, ""))
```

`partial(f, ...)` is read as the lambda it stands for: `partial(power,
exponent=2)` is `lambda base: power(base, 2)`, and `partial(set_query, "")`
is `lambda: set_query("")`. So it goes wherever a lambda goes (a handler, a
callback, a `key=`, `map()`'s function) and costs what the lambda costs.
`f` is a function the file defines (at its top, or in the function the
partial is in), a setter, or a callback prop typed `Callable[[...], ...]`
(`partial(on_pick, item.id)`), so spidder knows what it takes. As in
CPython, a keyword fills the parameter it names, and the parameters after
it are no longer the lambda's: `partial(between, middle=5)`, for
`between(low, middle, high=10)`, is `lambda low: between(low, middle=5)`.

- **Its arguments are read when it is called**, as a lambda's are:
  CPython reads them once, when `partial()` runs. In a component, where
  the body runs once, that is what a handler wants, the value now.
- **It is not kept in a variable in a helper**, as a lambda is not, and
  takes no `*args` or `**kwargs`. For a builtin, write the lambda:
  `partial(int, base=2)` is `lambda text: int(text, 2)`.

### Python's `statistics` and `string`

```python
import statistics
import string
from statistics import mean, median, stdev

def report(scores):
    return f"mean {mean(scores):.1f}, median {median(scores)}, spread {stdev(scores):.2f}"

def strong(password):
    return any([c in string.punctuation for c in password]) and len(password) >= 12
```

`mean`, `fmean` (with `weights`), `geometric_mean`, `harmonic_mean`
(with `weights`), `median`, `median_low`, `median_high`, `median_grouped`,
`mode`, `multimode`, `variance`, `pvariance`, `stdev`, `pstdev`,
`quantiles` (with `n` and `method`), `covariance`, `correlation` (with
`method="ranked"`) and `linear_regression` (with `proportional`) work, as
does `StatisticsError` in `except` (it is a `ValueError`, as in Python).
They work as CPython's do, in exact fractions rounded once, so
`mean([0.1, 0.2, 0.3])` is `0.2` and `stdev()` is the correctly rounded
square root, to the last digit; `math.fsum` is compiled too. From `string`:
`ascii_letters`, `ascii_lowercase`, `ascii_uppercase`, `digits`,
`hexdigits`, `octdigits`, `punctuation`, `whitespace`, `printable` and
`capwords()`.

`NormalDist(mu, sigma)` and `NormalDist.from_samples(data)` work too:
`.mean`, `.median`, `.mode`, `.stdev`, `.variance`, `pdf()`, `cdf()`,
`inv_cdf()`, `zscore()`, `quantiles()`, `overlap()`, `samples(n,
seed=...)` (CPython's numbers for a seed), `+`, `-`, `*` and `/` with a
number, `+` and `-` with another, negation, `==` and `repr()`. 104 cases
are checked against CPython (`tests/stdlib.mjs`).

- **`geometric_mean` may differ in its last binary digit**, as `math.log`
  and `math.exp` may: the browser's maths library is not the C one.
- **`linear_regression` gives a tuple**, `slope, intercept =
  linear_regression(x, y)`, not a named tuple with `.slope`.
- **`NormalDist` may differ in the last binary digit** far in the tails of
  `cdf()`, where CPython calls the C library's `erfc`, and in the `sigma`
  of a sum, a `hypot`.
- **Not compiled yet:** `kde`, and `string.Template` and
  `string.Formatter`.

### Python's `re`

```python
import re

EMAIL = re.compile(r"(?P<user>[\w.+-]+)@(?P<host>[\w-]+(\.[\w-]+)+)")

def slugify(title):
    return "-".join(re.findall(r"[a-z0-9]+", title.lower()))

def who(text):
    m = EMAIL.search(text)
    return f"{m['user']} at {m.group('host')}" if m else "nobody"

re.sub(r"\b(\w)", lambda m: m.group(1).upper(), "hello world")   # 'Hello World'
```

`search`, `match`, `fullmatch`, `findall`, `finditer`, `sub` and `subn`
(with a template, `\1` and `\g<name>`, or a function of the match), `split`
(with `maxsplit`), `escape` and `compile` work, as do a compiled pattern's
methods (with `pos` and `endpos`), and a match's `group()`, `groups()`,
`groupdict()`, `start()`, `end()`, `span()`, `expand()`, `m[1]` and
`m["name"]`. So do the flags (`re.IGNORECASE`, `re.MULTILINE`, `re.DOTALL`,
`re.VERBOSE`, `re.ASCII`, and their one-letter names, inline as `(?i)` too)
and `re.error` in `except`.

A pattern is read as CPython reads it, with CPython's errors at their
positions (`missing ), unterminated subpattern at position 0`), and becomes
a JavaScript regex that matches what Python's does: `\d`, `\w`, `\s` and
`\b` are Unicode's, as in Python (`\d` matches `١`), `$` also matches
before a last newline, `.` matches `\r`, a `{` that is not a repeat is a
plain `{`, and positions count characters, not UTF-16 units. `findall`,
`sub` and `split` treat empty matches as CPython 3.7 and later do. 187
cases are checked against CPython (`tests/stdlib.mjs`).

- **What JavaScript cannot match is an error that says so:** atomic groups
  `(?>...)`, possessive repeats `a*+`, conditionals `(?(1)...)`,
  `\N{name}`, and IGNORECASE for part of a pattern, `(?i:...)` (for all of
  it, `(?i)` or `re.IGNORECASE` work).
- **A look-behind may vary in width**, `(?<=a+)`, where CPython says it
  must not; the rest of what CPython rejects is rejected.
- **`finditer` gives a list**, as `itertools` does here, and a flag shows
  as its number: `str(re.I)` is `2`, not `re.IGNORECASE`.
- **IGNORECASE follows the browser's Unicode case folding**, which matches
  CPython's for the letters of every alphabet but in rare corners.

## Lifetime and data

```python
@component
def Team():
    seconds, set_seconds = state(0)
    every(1, lambda: set_seconds(seconds + 1))          # stops by itself
    team, loading, error, reload = fetch("/api/team")    # data from a server

    def hello():
        print("Team is on the page")

    def bye():
        print("Team has left it")

    on_mount(hello)                                      # once on the page
    on_cleanup(bye)                                      # when it leaves
    return p(f"{len(team or [])} people, {seconds} s")
```

| Function | Runs |
|---|---|
| `on_mount(fn)` | once, after the component is on the page |
| `on_cleanup(fn)` | when it leaves: a branch hides it, a list drops its row, or the app unmounts |
| `every(seconds, fn)` | repeatedly while it is on the page |
| `after(seconds, fn)` | once, unless it leaves first |

**In what order:** a parent's `on_mount` runs before its children's, and
theirs run in the order they are on the page. By then the whole tree is on
the page. `on_cleanup` goes the same way, the parent's first. React runs a
child's effects before its parent's, so code that waits for a child to set
something up in its own `on_mount` should have the child say when it's
done, through a callback prop called from that `on_mount`.

Each goes on a line of its own in the component's body, outside any `if`:
the component's lifetime starts and stops it. To start a timer later, such
as an undo bar that goes 5 seconds after a click, have the handler show a
component with the timer in its body. It starts when that component appears:

```python
@component
def UndoBar(on_done: Callable[[], None]):
    after(5, on_done)                                    # starts as the bar appears
    return p("Deleted", role="status")


@component
def Files():
    pending, set_pending = state(False)
    return div(
        button("Delete", on_click=lambda: set_pending(True)),
        UndoBar(on_done=lambda: set_pending(False)) if pending else None,
    )
```

`page_title(text)` names the browser tab while the component is on the
page: `page_title("Reports · Orbit")`, or `page_title(f"({unread}) Inbox")`
to follow state. The tab shows the newest title still on the page, so a page
a `Router` shows names itself over the layout around it, and when the last
one leaves, the page's own `<title>` comes back (see
[The page's title and description](#the-pages-title-and-description)). It goes on a line of its
own in the component's body; a handler changes the title by setting the
state it reads.

`fetch(url)` unpacks into `data, loading, error`, plus an optional `reload`
function. **There is no dependency list**: when the URL reads live values,
`fetch(f"/api/users/{user_id}")`, changing them fetches again by itself. A
slow old answer never overwrites a newer one, leaving the page cancels the
request, and a URL of `None` fetches nothing yet. A URL that can't be made,
because of a `ValueError` such as `int(id)`'s, fetches nothing either, and
`error` holds what it says; so do the functions below. Timers stop with their
component, so neither can leak. See `examples/team.py`.

Two requests in one component need two names for `loading` and two for
`error`, such as `users_loading` and `teams_loading`. A value you don't need
can be `_`, as often as you like: `users, _, _ = fetch("/api/users")`.

Pages that ask for the same data share a function that returns the address,
not the `fetch` itself, which belongs to the component that shows it:

```python
from urllib.parse import urlencode

def users_url(team: str) -> str:
    return "/api/users?" + urlencode({"team": team})

@component
def Users(team: str):
    users, loading, error, reload = fetch(users_url(team))
    return ul(li(user["name"], key=user["id"]) for user in users or [])
```

When a request fails, `error` starts with the status, so
`error.startswith("409")` tells failures apart. When the server said why,
its words follow: a JSON `detail` (FastAPI's `HTTPException`, or the first of
its validation errors, with its field), `message` or `error`, or a short
plain-text answer. So `"413 Content Too Large: Pictures can be up to 5 MB."`,
or `"422 Unprocessable Content: email: Field required"`. HTML error
pages, and answers that only say the status again, are left out.

`retries=3` tries again when the network fails or the server answers 408,
429, 500, 502, 503 or 504, which say to try later: after 0.5 seconds, then
1, then 2, or as long as a `Retry-After` header asks (up to 30). `loading`
stays True meanwhile, and the error is the last attempt's. Any other answer,
a 404 included, is the answer. `post`, `put`, `patch` and `delete` take it
too; a server that has received a `post` but failed to answer may then see
it twice, so give `post` retries only where that is harmless.

### Sending data

`post`, `put`, `patch` and `delete` give you a function that sends, and the
values that follow it:

```python
todos, loading, error, reload = fetch("/api/todos")
create, creating, create_error = post("/api/todos", then=reload)

form(
    on_submit=lambda: create({"text": text}),       # a dict goes as JSON
    children=[input(value=text, on_input=lambda t: set_text(t)),
              button("Add", type="submit", disabled=creating)],
)
```

| | |
|---|---|
| `create(body)` | sends; a dict or list as JSON, a string as text |
| `creating` | True while it is out; further calls are ignored, so a double-click sends once |
| `create_error` | a message when it fails: the status, `"409 Conflict"`, and what the server said, if anything: `"409 Conflict: That email is already on the list."` |
| fourth name (optional) | the server's answer |
| `then=` | runs after success: `reload`, a setter, a callback, or a `def` or lambda that receives the answer |

The URL is read when the function is called, so a list row can declare its
own `delete(f"/api/todos/{todo['id']}", then=on_changed)`. `fetch` and all
four take `headers=` (a dict; a header that reads state, such as a sign-in
token, refetches when it changes) and `credentials=` (`"include"` sends
cookies to another origin).

**Showing the result before the answer.** `optimistic=` runs as the request
goes, with the body sent, so the page changes at once. If the request fails,
is cancelled, or its component leaves the page first, every value it set
goes back:

```python
liked, set_liked = state(False)
like, liking, like_error = put("/api/like", optimistic=lambda on: set_liked(on))

button("Liked" if liked else "Like", on_click=lambda: like(not liked))
```

A value goes back only while it still holds what `optimistic=` gave it: a
change made since, such as a reload's answer, is kept. Show `like_error`, so
a like that did not stick says why.

### Showing an answer as it arrives

An answer that takes long to write, such as an AI's, or the log of a deploy,
can show while it is still coming. `stream="text"` on `fetch`, `post`, `put`
or `patch` gives the text so far:

```python
@component
def Chat():
    messages, set_messages = state([])
    ask, asking, error, answer = post(
        "/api/chat",
        stream="text",
        then=lambda whole: set_messages(messages + [whole]),
    )
    return div(
        [p(message, key=i) for i, message in enumerate(messages)],
        p(answer or "Thinking...") if asking else p(answer) if error else None,
        p(error, role="alert") if error else None,
        button("Ask", on_click=lambda: ask({"question": "Why is the sky blue?"}), disabled=asking),
        button("Stop", on_click=ask.cancel, disabled=not asking),
    )
```

- **The value is text from the start**: `""`, never `None`, and it grows.
  Pieces that come faster than the page is drawn make one update. Asking
  again, or a new address for `fetch`, starts from `""`.
- **`asking` is True until the last piece.** `then=` runs once, at the end,
  with the whole text.
- **`ask.cancel()` stops it.** The text so far stays, there is no error, and
  `then=` does not run. The connection closes, so the server can stop too.
- **If the connection drops part-way**, `error` says so and the text so far
  stays. `retries=` tries again only before the first piece: after it, a
  second try could repeat what is on the page.

The server sends the pieces as it has them. In FastAPI:

```python
from fastapi.responses import StreamingResponse

@app.post("/api/chat")
def chat(question: Question):
    return StreamingResponse(words(question), media_type="text/plain")  # words() yields strings
```

**Records instead of text.** `stream="jsonl"` reads
[JSON Lines](https://jsonlines.org), one JSON value on each line, and gives a
list that grows. A long job can say how far it is:

```python
start, importing, error, steps = post("/api/customers/import", stream="jsonl")

div(
    button("Import", on_click=lambda: start(), disabled=importing),
    p(f"{steps[-1]['done']} of {steps[-1]['total']}") if steps else None,
)
```

```python
@app.post("/api/customers/import")
def import_customers():
    def steps():
        for done, row in enumerate(rows, start=1):
            save(row)
            if done % 50 == 0 or done == len(rows):
                yield json.dumps({"done": done, "total": len(rows)}) + "\n"
    return StreamingResponse(steps(), media_type="application/x-ndjson")
```

The list starts as `[]`, and a value joins it once its line is complete. A
line that isn't JSON stops it: `error` says which line, and what came before
stays. The rest is as for text. An ordinary JSON answer isn't JSON Lines: for
that, leave `stream=` out.

`spidder dev` passes each piece on as it comes. If online the whole answer
shows at once, something between the server and the page is holding it back:
for nginx, send the header `X-Accel-Buffering: no`; and leave compression
off for this address. An upload's progress, the fifth name, can't go with
`stream=`.

### Saving a file from the server

`download` gives you a function that asks for a file and saves it:

```python
save, saving, save_error = download("/api/sales.csv", headers={"Authorization": f"Bearer {token}"})

button("Download", on_click=save, disabled=saving)
```

It works as `post` does: `saving` is True while the file comes, `save.cancel()`
stops it, and the URL is read when `save` is called. When the server answers
with an error, nothing is saved and `save_error` says why. The file is called
what the server's `Content-Disposition` says, or the end of the URL;
`name="sales.csv"` names it yourself. An optional fourth name holds the name
it was saved by, which `then=` receives too.

For a file anyone may have, a link is enough:
`a("Download", href="/sales.csv", download=True)`. A link can't send headers,
such as a sign-in token's, and saves an error page as if it were the file.
`download` holds the file in memory until it is saved, so for one of
hundreds of megabytes use a link.

### Copying text

`clipboard` gives you a function that copies text, for the user to paste
elsewhere:

```python
copy, copied, copy_error = clipboard()

button("Copied!" if copied else "Copy", on_click=lambda: copy("pip install spidder"))
p(copy_error, role="alert") if copy_error else None
```

`copied` is True for two seconds after it worked, then False again; copying
once more starts the two seconds over. When the browser refuses, `copy_error`
says so until a copy works. Call `copy` straight from a click: a browser may
refuse one that comes long after, such as when a slow request ends. Browsers
give the clipboard only to `https://` pages and to ones on this machine, so
a site on plain `http://` always gets the error.

Each `clipboard()` has a `copied` of its own. In a list, make the row a
component, so that one row's button says "Copied!" and not all of them.

### Uploading files

A file input's `on_change` receives the picked files, as a list of dicts
with `name`, `size` (bytes) and `type`. Send one the way you send anything
else:

```python
files, set_files = state([])
upload, uploading, upload_error, answer, progress = post("/api/photos")

div(
    input(type="file", accept="image/*", on_change=lambda picked: set_files(picked)),
    img(src=preview(files[0]), alt="The picked photo") if files else p("No photo yet"),
    button("Upload", disabled=not files or uploading,
           on_click=lambda: upload({"photo": files[0], "album": "trip"})),
    p(f"{progress}%"),
)
```

- **A dict holding a file goes as a form** (`multipart/form-data`): each file
  a part, each other value its `str()` (`True`, not `true`), and a list once
  per item, as `request.files` and `request.form` in Flask or `UploadFile`
  in FastAPI expect. `upload(files[0])` on its own sends the file's bytes
  with its type, for a `put` to storage.
- **The fifth name is progress**, 0 to 100 while the body goes up. Asking for
  it sends that request with `XMLHttpRequest`, since `fetch` cannot report
  upload progress; without it, requests use `fetch` as before.
- **`preview(file)`** gives an address an `img` can show the file from
  before it is sent. It is freed when the file shown changes and when the
  component leaves the page. It takes one file: `preview(files)`, with the
  whole list `on_change` gives, is an error when the app compiles.
- **`upload.cancel()`** stops the request still out (`on_click=upload.cancel`
  works too): `uploading` goes back to False and progress to 0, with no
  error, and `then=` doesn't run. Any of the four can be cancelled.
- **Any element can take dropped files:** `on_drop=lambda dropped: ...`
  receives them as `on_change` does. The browser would otherwise open a
  dropped file in place of the app, so the drop is cancelled, and while a
  drop zone is on the page a file dropped beside it is refused too.
  `on_dragenter` and `on_dragleave` fire as the drag crosses the element's
  edge, not its children's, so they can switch a highlight on and off.
- **`read_text(file)`** reads a picked file's contents, as `fetch` reads a
  URL: `text, reading, error = read_text(files[0] if files else None)` in
  the component's body. Picking another file reads that one. `text` is
  None while it reads, for no file, and when the file cannot be read: bytes
  that are not valid UTF-8 are an error, as in Python. `encoding=` reads
  another, with Python's names: `"latin-1"`, `"utf-16"`, or `"utf-8-sig"`,
  which drops the byte-order mark spreadsheet programs put at the start of
  a CSV (`"utf-8"` keeps it, as Python's does). The file is read in the
  browser and sent nowhere.
- `multiple=True` picks several; `accept=` and `capture=` work as in HTML. A
  file input takes no `value=`: only the person can choose its files, so it
  is a compile error.

`FilePicker` and `MultiFilePicker` in `spidder.ui` do all of this in one
call, with type, size and count limits that apply to dropped files too.
`examples/uploads.py` puts it together by hand: pick or drop photos, preview them,
upload them with a progress bar and Cancel, to a small server in
`examples/api/photo_server.py`.

The file itself stays out of what your Python sees: `str(file)`,
`file.keys()` and JSON give the three fields only, and `{**file, "tag": x}`
still sends the file. The multipart, progress and drop code is in a release
bundle only when the app has a file input, a drop zone or asks for progress.

**With your own backend:** `spidder dev --api http://127.0.0.1:5000` forwards
every `/api/...` request to it, so a FastAPI, Django or Flask server on
another port works without cross-origin setup. It holds each request body in
memory, which is fine for development; uploads in production go straight
to your server. Put `api = "..."` under
`[tool.spidder]` in `pyproject.toml` to make it the default.

A backend whose addresses don't start with `/api/`, or that visitors find at
a path such as `/shop`, needs one more line:

```toml
[tool.spidder]
api = "http://127.0.0.1:8000"
api-path = "/shop"       # /shop/orders here is /orders on the backend
```

`spidder dev` then forwards every `/shop/...` request, without the `/shop`,
and no other. That is what a web server in front of the backend does too, so
your pages ask for the same addresses when they are online. When a page asks
for something that doesn't go to the backend, its `error` says which of the
two settings is missing. If the backend itself answers at `/shop/orders`,
give its address with the path: `api = "http://127.0.0.1:8000/shop"`.

`spidder dev` answers only requests for localhost (`localhost`,
`127.0.0.1`, `[::1]`), so other websites can't read your app. Opened through
a forwarded address, such as a Codespace or a tunnel, it says so and names
the fix: `spidder dev --allow-host abc-8000.app.github.dev`. What spidder
protects against, and what stays your app's job, is in
[SECURITY.md](SECURITY.md).

### Types and addresses, from your FastAPI backend

A FastAPI backend describes itself: its routes, what each takes, and what
each gives. `spidder api` turns that description into one Python file for
your pages, so nobody types an address or a field's name from memory. Save
the description from the running backend, then make the file:

```sh
curl -o openapi.json http://127.0.0.1:8000/openapi.json
spidder api openapi.json --out web/api.py
```

Or name the app itself, as you do for uvicorn, from the folder you start the
backend in. **This runs the backend's code**, in your project's Python, so it
needs whatever the backend needs to start:

```sh
spidder api backend.main:app --out web/api.py
```

Both give the same file. No other command runs the backend.

`web/api.py` (`api.py` if you leave out `--out`) has a type for each model,
and a function for the address of each route, named after the route's own
function:

```python
class Product(TypedDict):
    id: int
    name: str
    price: float


def list_products_url(search: str | None = None) -> str:
    """GET. Gives `list[Product]`."""
    return "/api/products" + _query([("search", search)])
```

A page imports what it needs, by name:

<!-- example api.py
from typing import TypedDict

class Product(TypedDict):
    id: int
    name: str
    price: float

def list_products_url(search: str) -> str:
    return "/api/products?search=" + search
-->
```python
from spidder import component, div, fetch, p

from api import Product, list_products_url


@component
def Products():
    data, loading, error = fetch(list_products_url(search="lamp"))
    products: list[Product] | None = data
    return div([p(f"{one['name']}: {one['price']}", key=one["id"]) for one in products or []])
```

**Keep the line with the type**, `products: list[Product] | None = data`.
From it, your editor knows the fields and completes them, and `spidder check`,
`spidder dev`, a build and the editor warn about one that isn't there. When
the backend renames a field, make the file again, and each place that still
uses the old name is marked, with the name it probably has now:

```text
warning: products.py:11: `Product` has no field `stock`, did you mean `in_stock`?
```

Without the line, `data` could be anything, and nothing is marked. The same
goes for a dict written straight into a call that sends it,
`save({"nmae": name})`: give it its type first, `new: NewProduct = {"name": name}`,
and then `save(new)`.

Good to know:

- Don't change the file by hand. It is made again from the backend, and
  `spidder api` replaces only a file that it made. Commit it, and
  `openapi.json` with it.
- In CI, `spidder api backend.main:app --out web/api.py --check` fails if the
  file isn't what the backend gives now: an old one, or one changed by hand.
  It compares every line and writes nothing. It imports the backend, so run it
  where the backend's own tests run.
- With a saved `openapi.json` in place of the app, `--check` only says that
  `api.py` matches *that file*. A backend that changed after it was saved
  still passes. Use it only if another step checks that `openapi.json` is
  current.
- A date, a time, a UUID and a `Decimal` are `str`: that is how JSON carries
  them. A field that may be `None` is `X | None`, and one that may be missing
  is `NotRequired[X]`. A whole number above 9,007,199,254,740,991 loses its
  last digits in every browser: send one as text.
- A field with a default is always there in what a page reads, because FastAPI
  sends it, and can be left out of what a page sends. Only a route with
  `response_model_exclude_unset=True`, or another `response_model_exclude_...`,
  leaves fields out: read them with `product.get("in_stock")` there.
- FastAPI's description doesn't mention a `default_factory`. So
  `tags: list[str] = Field(default_factory=list)` is `NotRequired[list[str]]`,
  and is read with `product.get("tags")`. To have it described as always sent,
  give the model
  `model_config = ConfigDict(json_schema_serialization_defaults_required=True)`.
- Each value in a path is made safe for it, so text from a user or a link
  can't change which route is called. A value that is empty, `.` or `..`, or
  has a `/` in it, is refused: nothing is requested, and the page's `error`
  says which it was, `id can't be '' in an address`. (`%2F` doesn't help:
  most servers read it as a `/` before they choose the route.) So a route
  that takes a whole path, `{path:path}`, needs its address written by hand.
- A number in a path is an `int`, so your editor marks `get_product_url(id)`
  where `id` is text, as one from the page's own address is. Write
  `get_product_url(int(id))`: for `/products/abc`, `error` then says that
  `abc` isn't a number.
- A model that a page both reads and sends is two types if the two aren't the
  same, as with a default: `Product` is what it reads, and `ProductInput` what
  it sends.
- The file has no defaults, headers, keys or descriptions from the backend.
  The command lists the routes that need a header or a sign-in. Pass those
  yourself, with `fetch(..., headers=...)`.
- A model may have the name of one of your components. Give it another as you
  import it: `from api import SignIn as Credentials`.
- The addresses are on your app's own server. For a backend at a path there,
  set `api-path = "/shop"` (see above) in the `pyproject.toml` beside
  `api.py`, or above it, and make the file again: `list_orders_url()` is then
  `/shop/orders`. The backend's own `root_path` is only pointed out, because
  a saved description has it and the app itself doesn't.
- Two routes with one name (`list` in two routers) get the words of their
  paths: `list_products_url` and `list_orders_url`. Routes that take or give
  something other than JSON, such as a file, are left out.
- The types help you while you write. Your backend still has to check
  everything it is sent, and who sent it.
- Python itself can import the file from version 3.11 on.

### A table's rows, from your server

A table with many rows is quicker when the browser asks for one page at a
time. `table_route` adds a route that answers for that page, from a pandas
DataFrame or a list of dicts, to a FastAPI app. It runs on your server, in
ordinary Python:

```python
import pandas as pd
from fastapi import FastAPI
from spidder.server import table_route

app = FastAPI()
df = pd.read_csv("sales.csv", parse_dates=["date"])

table_route(app, "/api/sales", df, columns=["order", "date", "customer", "total"])
```

In your app, spidder.ui's `DataTable` shows it: a page at a time, sorted by
clicking a header, with a search box and a Download button if you ask.

```python
from spidder.ui import DataTable

DataTable("/api/sales", label="Sales", search=True, download=True)
```

A column's `filter` puts a Filters button there too, to narrow the rows by it:
a list of choices, or `True` for a from and a to on numbers and dates.

```python
DataTable("/api/sales", label="Sales", columns=[
    {"key": "customer", "filter": ["Ada", "Grace", None]},   # None: no value
    {"key": "total", "filter": True, "format": lambda value: f"${value:,.2f}"},
])
```

And a column's `chart` draws a small chart in each row: `"line"` or `"bars"`
from a list of numbers the row holds, or `"progress"` from one number out of
100. Hovering or tapping shows each value.

```python
# A column for each month, so a month without sales is a gap in the line.
months = df.groupby(["customer", df["date"].dt.month])["total"].sum().unstack().reindex(columns=range(1, 13))
customers = months.apply(list, axis=1).reset_index(name="sales")

table_route(app, "/api/customers", customers, columns=["customer", "sales"])
```

```python
DataTable("/api/customers", columns=[{"key": "sales", "chart": "line", "label": "By month"}])
```

`hide_columns=True` puts a Columns button there, for people to show only the
columns they need, and `hidden` starts one hidden:

```python
DataTable("/api/sales", hide_columns=True, columns=[{"key": "customer", "hidden": True}])
```

Showing or hiding a column asks your server for nothing. A search skips the
hidden ones, and a downloaded file leaves them out.

`link=True` keeps what the table is showing in the page's link: the sorting,
the search, the filters, the hidden columns and the page. A refresh keeps it,
the back button undoes one change at a time, and a copied link opens the same
view.

```python
DataTable("/api/sales", search=True, link=True)
# /sales?search=ada&total=500..&sort=total&dir=desc&page=2
```

A `DataChart` of the same address goes with such a table. Pressing a bar shows
its rows, and the bars follow the search and the filters. Your server adds
them up, with nothing to change in the route.

```python
DataChart("/api/sales", x="date", by="month", y="total", label="Sales by month", prefix="$")
DataTable("/api/sales", link=True, columns=[{"key": "date", "filter": True}])
```

`pick` puts a box to tick in each row, and `actions` the buttons for the
picked rows, each with the address it calls. `confirm` asks before it does.

```python
DataTable("/api/sales", pick="order", actions={
    "Mark as paid": "/api/sales/paid",
    "Delete": {"url": "/api/sales/delete", "confirm": "Delete these orders?"},
})
```

`pick` is the column that tells the rows apart. One click sends its values for
every picked row, as a list, to a route of yours:

```python
@app.post("/api/sales/paid")
def paid(picked: list[int]):
    df.loc[df["order"].isin(picked), "status"] = "Paid"
```

Then the table loads its rows again, so give `table_route` a function,
`lambda: df`: data that is passed as it is, is read only once. Rows stay
picked on the other pages and through a search or a filter, and "Pick all 312"
picks every row that matches. If your route refuses, with
`HTTPException(409, "Already sent")` say, the table shows why and the rows stay
picked. Check in the route who may do it, as in any other: the boxes are only
in the browser.

`/api/sales?page=2&size=50&sort=total&dir=desc&search=ada` answers with

```json
{"rows": [{"order": 7, "date": "2026-12-24", "customer": "Ada", "total": 97.02}],
 "total": 12000, "page": 2, "size": 50, "download": 100000,
 "columns": [{"key": "order", "label": "Order", "type": "number"}, ...]}
```

- **Only the columns you list** are sent, sorted, searched or filtered. The
  rest stay on the server. `columns="all"` sends every one, for a prototype
  only: a column added to the data later is then public too.
- `search` looks in the text columns, whatever the case. It doesn't look in
  number columns.
- `filters` is JSON by column: `{"status": ["Open", null]}` for any of these,
  where `null` is a missing value, and `{"total": {"min": 10, "max": 50}}`
  for numbers and dates. A date with no time is the whole of that day.
- `format=csv` downloads every matching row as `sales.csv`, not just a page:
  the first 100,000 at most, or `table_route(..., download=5000)`, or none
  with `download=0`. Text that a spreadsheet would run as a formula, such as
  `=HYPERLINK(...)`, gets a `'` in front.
- `hide=email,phone` names the columns that people have hidden in the table.
  A search skips them, so it finds no row for a reason nobody sees, and
  `format=csv` leaves them out. The rows still have them, so hiding is not a
  way to keep a value private: for that, leave its column out of `columns`.
- `table_route(..., totals=["total"])` adds up number columns, over every row
  that matches, not only the page: the answer has `"totals": {"total": 1043221.5}`
  too, which `DataTable` shows under the rows. Prices add up to the cent, as
  they would by hand, a missing value is skipped, and a column has to be in
  `columns` to be added up.
- `pick=order` says that people pick rows by their `order`. The column has to
  tell every row apart, or what is done to the picked ones would reach others
  too: one with the same value in two rows, or with none in one, is refused.
  `format=keys&pick=order` answers `{"keys": [7, 9, ...]}`, the `order` of every
  matching row, for "Pick all": the first 10,000 at most, or
  `table_route(..., pick_all=500)`, or none with `pick_all=0`. A page asked
  for with `pick` says how many in its answer, as `"pick_all": 10000`.
- `format=chart&x=status&y=total` adds up the `total` of each `status`, for a
  chart: `{"rows": [{"x": "Open", "y": 1200.5}, ...], "total": 3}`, the largest
  first. Without `y` it counts the rows. When `x` is a column of dates,
  `by=month` puts them together by month, or by `day`, `week` or `year`, and a
  month without rows is a zero, not a gap. `search`, `filters` and `hide`
  narrow the rows as they do for a page, and so does `view`, what the page's
  link says: `view=status%3DOpen%2CLate`. The first 50 bars, or `size=10` of
  them. Only the columns you list can be `x` or `y`.
- A column can hold a list of numbers in each row, such as a customer's sales
  month by month. It is sent as numbers, with `null` for a missing one, and
  its `type` is `numbers`. It can't be sorted, filtered or added up. Each list
  goes with its row, so keep it to what a small chart shows: twelve months,
  not every reading.
- **Anyone who can open the address gets the data.** Pass your login check as
  for any other route: `table_route(..., dependencies=[Depends(signed_in)])`.
- `df` is read once, when the app starts, and its last few orders are
  remembered, so the next page comes at once. Pass a function for data that
  changes, or that differs for each user: it is called for each request, and
  can take what a FastAPI dependency can, such as `user = Depends(signed_in)`.
  It must return its rows in the same order every time, so a database query
  needs an `ORDER BY`: otherwise a row can be on two pages, or on none.

With another web framework, or in a route of your own, call `table_page`,
`table_csv` for the download, `table_keys` for "Pick all" and `table_chart`
for a chart. A request they can't answer raises `TableError`, whose text says
why:

```python
from fastapi import HTTPException, Request
from spidder.server import TableError, table_page

@app.get("/api/sales")
def sales(request: Request):
    try:
        return table_page(df, request.query_params, columns=["order", "total"])
    except TableError as error:
        raise HTTPException(422, str(error))
```

## The component library

```python
from spidder.ui import Button, Card, TextField

Card(
    "Profile",
    TextField(name, on_input=lambda v: set_name(v), label="Name"),
    Button("Save", on_click=lambda: set_saved(True)),
)
```

`spidder.ui` ships with the compiler:

| For | Components |
|---|---|
| Actions and labels | `Button` (with `icon=`, `loading=`), `Badge`, `Avatar`, `Icon`, `ThemeToggle` (a button that turns the page dark, and light again) |
| Layout | `Page` (a whole page that looks finished with no classes: the title, a readable column, even spacing), `Card`, `Stack`, `Tabs`, `Accordion` |
| Form input | `TextField`, `Textarea`, `Checkbox`, `RadioGroup`, `Switch`, `Slider`, `Select`, `Combobox` (type to find an option), `DatePicker` (a calendar) |
| Feedback | `Alert`, `Toast` (closes itself), `Spinner` (a ring, or bouncing dots), `Progress`, `Skeleton` |
| Overlays | `Dialog` (modal), `Drawer` (a panel from the edge of the screen, with `DrawerFooter`), `Menu` (a button that opens a list of actions), `Tooltip` |
| Data | `Table` (click a header to sort; avatar and status-badge columns; `format` for how a value looks; `page_size=`), `DataTable` (rows that stay on [your server](#a-tables-rows-from-your-server), a page at a time, with a search box, filters, totals, small charts, a Download button, rows to pick and act on, and its view kept in the page's link), `ChartCell` (a line, bars or progress in a `Table`'s cell), `VirtualList` (a long list that builds only the rows in view, so 5,000 rows cost what a screenful does), `Pagination`, `AsyncView`: a Spinner while loading, an Alert on error, then your content |
| Charts | `BarChart` (across, stacked or side by side), `LineChart`, `AreaChart`, `Stat` and `Sparkline`, `SegmentedBar` and `Donut` (how a whole splits), `Histogram`, `Waterfall`, `FunnelChart`, `GoalBars`, `Heatmap` (a calendar, or any grid), `ScatterChart`: drawn in Python, each with a table of its numbers and arrow keys that read it |
| Files | `FilePicker` (one file, chosen or dropped, shown with its picture), `MultiFilePicker` (several, as rows or a photo grid, with limits and upload progress), `FileThumbnail` |

```python
users, loading, error, reload = fetch("/api/users")
AsyncView(loading, error, ul([li(u["name"], key=u["id"]) for u in users or []]), on_retry=reload)

Table([{"key": "name", "label": "Name"}, {"key": "age", "label": "Age", "align": "right"}], users or [])

Dialog("Delete project?", lambda: set_asking(False), p("It goes for everyone."), Button("Delete", on_click=delete)) if asking else None
```

The dialog, drawer, menu, combobox and date picker do the work that is
easy to get wrong: focus moves into them and back out, Escape closes them,
the page behind a dialog or drawer is inert, and the arrow keys move
through a menu, a list of matches or a calendar without scrolling the
page.

It is written in the same Python you write, so every call is checked, and a
release build includes only the components you use, and only the helpers
and constants they need. It is styled with
Tailwind: one accent colour (near-black by default), soft layered shadows,
tinted icon tiles and dark glass toasts, with short, purposeful motion that
stops when the system asks for reduced motion. Every control has a focus
ring for keyboard users and the ARIA roles screen readers need.
`examples/gallery.py`, `examples/team.py` and `examples/projects.py` are
apps built with them. To see every component on one page, run the playground
in [spidder-dev/components](https://github.com/spidder-dev/components).

The components are their own package on PyPI,
[spidder-ui](https://pypi.org/project/spidder-ui/), which `pip install spidder`
installs too. `pip install -U spidder-ui` updates them without a new compiler,
and `spidder --version` says which version an app compiles against. Apps
import them as `spidder.ui` or `spidder_ui`; both are the same module.

They are developed in a public repository,
[spidder-dev/components](https://github.com/spidder-dev/components), one
file each, with a playground and a guide for contributors. Working on one
there needs only `pip install spidder`.

The compiler looks for the package in the Python environment it is
installed in. When the package isn't there, as in a cargo build or the tests,
it uses its built-in copy, `crates/spidder-compiler/library/spidder_ui.py`.
`tools/sync-components.sh` makes that copy from the repository: change the
components there, not here.

### Making it yours

Set the accent once, for every component, in `pyproject.toml`:

```toml
[tool.spidder]
accent = "blue-600"      # a Tailwind colour, or any CSS colour: "#2563eb"
```

And restyle any one component with `className=`. A class of yours that sets
what the component already sets replaces it; the rest are added:

```python
Button("Save", className="bg-emerald-600 rounded-full px-6")   # a green pill
TextField(email, on_input=set_email, className="h-12")         # a taller box
Card("Plan", className="p-8 ring-2 ring-amber-400")
```

A class of yours with no `dark:` counts for both themes: `bg-emerald-600`
replaces the component's dark background as well as its light one, so the
button is green on a dark page too. `dark:bg-emerald-500` replaces only
the dark one.

`className` goes on the element you would restyle: the outer element of
most components, the text box of a `TextField` or `Select`, the panel of a
`Dialog`, the button of a `Menu`. Your own components can do the same with
`merge_classes(ours, className)` from `spidder`.

Merging costs about 2 KB gzipped in a release build, and only an app that
restyles something pays it. If no component is given a `className`, and
no component in the entry file takes one (a page can mount those with any
props), `spidder build` compiles each `merge_classes` to the component's
own classes and leaves the merging out.

## Several files

Components can live in their own files and be imported the Python way:

```python
from ui import Button, Card            # ui.py beside this file
from widgets.stat import Stat          # widgets/stat.py
from .ui import Badge as Label         # relative, renamed
```

Constants and helper functions import the same way
(`from lib.money import money, TAX`), and a file may hold only those.

A folder with an `__init__.py` is a package, as in Python. `from widgets
import Stat` reads `widgets/__init__.py`, which comes before a `widgets.py`
beside it. What it imports, others can import from it, so it can name what
the package offers:

```python
# widgets/__init__.py
from .stat import Stat
from .chart import Chart, colours

__all__ = ["Stat", "Chart", "colours"]
```

Each name still comes from the file that defines it, checked against its
real signature, and ships once. spidder imports names, not whole modules:
`import widgets` and `from widgets import stat` (a module) are errors that
name the import to write instead, `from widgets.stat import Stat`.

`spidder` compiles the file you give it together with every file it imports
from, and checks each call against the real signature in the other file, so
a wrong prop or argument is still a compile error with a line number.

Imports start from the entry file's folder. To share files between apps,
such as a folder of components two apps use, name the folder in the app's
`pyproject.toml`, as you would add it to `sys.path`:

```toml
[tool.spidder]
paths = ["../shared"]                  # from this file's folder
```

```python
from cards import Card                 # ../shared/cards.py
from ..shared.cards import Card        # the same file, relative
```

The app's own folder is searched first, then each path in order. A shared
file builds like any other: into the bundle with `spidder build`, and to
`_paths/shared/cards.js` with `spidder dev`, whose source map names the
Python by its place on disk, as the shared folder is not served: a
breakpoint in it stops there in VS Code. A file outside the app's folder
that no path names is an error that says so. `spidder check` on a file in a
shared folder checks it on its own, from its own folder; checking the app
checks it with the app.

## Shared state

`state()` at the top of a file is one value the whole app shares: a
logged-in user, a cart, a theme. Any component, in any file, imports it,
shows it and sets it, with no props passed through the layers in between:

```python
# store.py
from spidder import state

cart, set_cart = state([])
```

<!-- example store.py
from spidder import state
cart, set_cart = state([])
-->
```python
from store import cart, set_cart

@component
def Badge():                                 # in the header
    return span(f"{len(cart)} in cart")

@component
def AddButton(item: str):                    # on a product page
    return button("Add", on_click=lambda: set_cart(cart + [item]))
```

Setting it writes only the places that show it, on every page: the badge
updates when a product page adds to the cart. It is made once, when the app
starts, and keeps its value while pages change and components come and go.
A component's own `state()` with the same name hides it, as a local name
does in Python. `spidder explain` lists it under each component that reads
it, as `cart  shared state`.

Only a component reads or sets it. A helper function cannot (it would not
update what shows it): pass the value in, `total(cart)`, and set it in the
component's handler, or in a `def` inside the component:

<!-- example store.py
from spidder import state
account, set_account = state(None)
-->
<!-- example
from store import set_account
-->
```python
@component
def Login():
    def sign_in(name):
        set_account({"name": name})

    return button("Sign in", on_click=lambda: sign_in("Ada"))
```

## State the browser remembers

`state()` starts again each time the page is opened. `saved_state()` works
the same way and is still there after a reload, or next week: a name typed
once, a chosen view, a half-written message, a cart.

```python
from spidder import component, div, input, p, saved_state

@component
def Greeting():
    name, set_name = saved_state("name", "")
    return div(
        input(value=name, on_input=set_name, aria_label="Your name"),
        p(f"Welcome back, {name}") if name else p("What is your name?"),
    )
```

`"name"` is what the browser keeps it under, written out in quotes, and `""`
is the value on a first visit. The setter shows the new value and keeps it,
in one step. At the top of a file it is [shared state](#shared-state) that is
kept: `cart, set_cart = saved_state("cart", [])`.

- **One name is one value.** Every component that asks for `"name"` shares
  it, and the app's other open tabs follow a change at once. So a row of a
  list does not use one each: keep a dict of them,
  `done, set_done = saved_state("done", {})`, and set
  `set_done({**done, task_id: True})`, with ids that are text.
- **Plain data.** Text, numbers, booleans, `None`, and lists and dicts of
  them, with text as the dicts' keys. A set, a tuple, a date or a record is
  an error that says so.
- **What was kept wins over the starting value**, also when you edit the
  starting value in your code. A kept value of another kind (text, where the
  app now starts with a list) is left alone and the app starts afresh. What
  is *inside* a list or dict is not checked, so when you change its shape,
  change the name too: `"cart-2"`.
- **It belongs to the app**, by the `name` under `[project]` in
  `pyproject.toml` (without one, the page's title), so two apps on
  `localhost:8000` don't mix. Change that name and visitors start afresh.
- **This browser, this device, and anyone who uses it.** A visitor can clear
  it, and a private window forgets it when it closes. Don't keep a password
  or a token in it, or the only copy of anything: that is a server's job.
  Where the browser keeps nothing, or has no room, the app still works and
  the value lasts until the page closes.
- A [pre-rendered page](#ready-made-html-for-public-pages) shows the
  starting value until the app runs, as the build can't know the visitor's.
- In `spidder test` each test starts with nothing kept. To test that
  something is remembered, `render()` the component twice in one test.

## Calling JavaScript

You write the app in Python, and most apps never need anything else. But a
browser runs only JavaScript: spidder works by compiling your Python into
it. Everything that already exists as JavaScript, and nowhere else, stays
out of reach without a way to call it: charts (Chart.js, ECharts, D3), maps
(Leaflet, Mapbox), payment forms (Stripe, Razorpay), editors, players, and
browser features spidder does not wrap yet, such as the clipboard or
geolocation. `@js` is the way to them, as C extensions are for Python
itself.

When spidder lacks something, declare the JavaScript function with `@js`
and call it like a helper:

<!-- example chart.js
export function drawChart(element, points) {}
-->
```python
from spidder import js

@js("./chart.js", name="drawChart")         # a file beside this one
def draw_chart(element, points: list): ...

@js("https://cdn.jsdelivr.net/npm/canvas-confetti@1.9.3/+esm", name="default")
def confetti(): ...

@component
def Sales(points: list):
    return div(
        div(className="h-64", use=lambda el: draw_chart(el, points)),
        button("Celebrate", on_click=lambda: confetti()),
    )
```

- **`use=lambda el: ...`** gives the element to JavaScript once it is on
  the page, and again when what it reads changes (`points`). If the
  JavaScript returns a function, spidder calls it before the next run and
  when the element leaves the page, so a chart or a map can take itself down.
- **Anywhere a helper goes:** in a view (`p(format_date(ts))`), a handler,
  `on_mount`, or a helper's own lines. Calls are checked against the
  parameters you wrote, and a default written in Python is passed along.
  `-> str` (or `list`, `dict`, ...) tells the compiler what comes back.
  Without it, the result can't be used (`ok = copy_text(...)` is an error),
  since JavaScript may return what Python can't read, such as a Promise; a
  call on a line of its own, in a lambda of a handler or `on_mount`, or in
  `use=` needs none.
- **JavaScript can set state:** pass it a setter, `locate(set_place)`, and
  it can call it whenever its answer is ready. A parameter annotated
  `Callable` takes a handler too, as an event does: a lambda,
  `watch_clicks(el, lambda n: set_clicks(clicks + n))`, or a `def` of the
  component's by name. It reads what is current when JavaScript calls it.
- **What you write in JavaScript:** nothing, for a library that exports a
  function you can call directly (the confetti above, from a CDN URL), or a
  class: calling one makes it with `new`, as calling a class makes an object
  in Python. A few lines, for one that needs setting up or taking down, such
  as a chart that should be destroyed before it redraws:

  ```js
  // chart.js, beside the Python file
  import Chart from "https://cdn.jsdelivr.net/npm/chart.js@4.4.1/auto/+esm";

  export function drawChart(element, points) {
    const canvas = document.createElement("canvas");
    element.append(canvas);
    const chart = new Chart(canvas, { type: "line", data: { labels: points.map((_, i) => i), datasets: [{ data: points }] } });
    return () => { chart.destroy(); canvas.remove(); };   // spidder calls this before redrawing
  }
  ```
- **How it works:** `@js` is only a declaration. Its body stays `...`,
  since the code is in JavaScript, and the compiler uses it to check calls
  and writes an `import` in the JavaScript it produces:
  `import { drawChart as __js_draw_chart } from "./chart.js"`, then
  `draw_chart = __rt.jsFunction(__js_draw_chart)`, which wraps a class (one
  written with `class`) in `new` and leaves a function as it is. A call is
  a plain JavaScript call, and `use=` becomes `__rt.use(element, (el) =>
  draw_chart(el, points.get()))`, which runs it in an effect: reading
  `points` there is what makes it run again when `points` changes.
- **Where the JavaScript comes from:** a file beside the Python file
  (`./chart.js`), which `spidder dev` serves and `spidder build` copies, with
  the app's own files it imports; or a URL, which the browser imports. A
  bare package name (`"chart.js"`) needs a bundler, so it is an error that
  suggests a CDN URL. A browser object (`"localStorage"`,
  `"navigator.clipboard"`) is not a module: the error shows the line of
  JavaScript to put in a file of your own, such as `storage.js`. `name=` is
  the function's name in JavaScript when it differs, or `"default"`.

## Pages

`Router` shows the page for the URL's path, from a table of paths and the
components that draw them:

<!-- example
from spidder import p

@component
def Home():
    return p("Home")

@component
def People():
    return p("People")

@component
def NotFound():
    return p("No such page")
-->
```python
from spidder import component, Router, navigate, div, nav, a, h1, button


@component
def Person(id: str):
    return div(
        h1(f"Person {id}"),
        button("Back to everyone", on_click=lambda: navigate("/people")),
    )


@component
def App():
    return div(
        nav(a("Home", href="/"), a("People", href="/people")),
        Router(
            {
                "/": Home,
                "/people": People,
                "/people/<id>": Person,
            },
            not_found=NotFound,
        ),
    )
```

- A `<param>` matches any one part of the path, and the page gets it as the
  prop of the same name, as a string: `/people/42` shows `Person(id="42")`.
- Where two paths could match, fixed text wins over a param, so
  `/people/new` can have its own page whatever the table's order.
- Links to the app's own pages, `a("People", href="/people")`, change the
  page without reloading it, and the back button works. Links to other
  sites, links with `target`, and Ctrl- or Cmd-clicks behave as they always
  do. `navigate("/people")` does the same from an event handler.
- Moving between paths of one page, `/people/1` to `/people/2`, keeps the
  page: its state survives, and only the nodes that read `id` are written.
  `spidder explain` lists those wires.
- The compiler checks the table: each page is a component, each param is
  one of its props, and every prop a page needs comes from its path.

`path, query = location()` gives any component the URL as two live values:
the path within the app and the query string, as a dict. A nav bar can mark
the page shown, and a search page can keep its query in the URL:

```python
@component
def NavLink(label: str, to: str):
    path, _ = location()
    return a(label, href=to, className="font-semibold" if path == to else "")


from urllib.parse import quote, urlencode


@component
def Search():
    _, query = location()
    return div(
        input(value=query.get("q", ""),
              on_input=lambda text: navigate("?" + urlencode({"q": text}), replace=True)),
        p(f"Results for {query.get('q', '')}"),
    )
```

In an app with no `Router`, a link to another path loads that page from the
server, as on any site, unless a component reads the path: write `_` for one
you don't use, as `Search` does.

`replace=True` changes the URL without adding a visit to the history, so
typing doesn't fill the back button. Going back or forward returns to where
the page was scrolled; a new page starts at the top, or at its `#section`.
`scroll=False` keeps the page where it is, as when a list halfway down it
turns to its next page: `navigate("?page=2", scroll=False)`.

Text goes into a URL encoded, with Python's own functions from
`urllib.parse`. `urlencode({"q": text})` gives `q=a%26b+c` for `a&b c`, so
an `&`, `#` or `+` that someone types stays part of the value, and
`location()` gives the text back as it was typed. For a name in a path,
`"/people/" + quote(name, safe="")` encodes a `/` too, so the name stays one
param; `quote()`'s default keeps `/`, as in Python. Each gives CPython's
answer, and takes its arguments as CPython does: `quote(text, safe="")`,
`quote_plus(text, safe="")`, `urlencode(query, doseq=False, safe="")`. Not
supported: `encoding=`, `errors=` and `quote_via=`, and the module's other
functions. One difference: `urlencode` takes a list of pairs written as
lists as well as tuples, since a tuple is a list in the browser; Python takes
only tuples.

### When a page raises an error

A page can fail while it runs: `int(id)` at `/people/abc` raises
`ValueError`, as in Python. The router takes that page away, and shows
`error=` in its place, given the error as `message`:

<!-- example
@component
def Person(id: str):
    return p(id)

@component
def NotFound():
    return p("No such page")
-->
```python
@component
def Oops(message: str):
    return p(f"Something went wrong: {message}")


@component
def App():
    return Router({"/people/<id>": Person}, not_found=NotFound, error=Oops)
```

`Oops` shows "Something went wrong: ValueError: invalid literal for int()
with base 10: 'abc'". Without `error=`, nothing is shown in the page's
place, never a page left half-updated. The next change of path builds its
page afresh. An error in an event handler isn't the page's: the page stays,
and the error is reported. Nor is a `ValueError` in the address of a
`fetch`, as in `fetch(f"/api/people/{int(id)}")`: that is its `error`.

Anywhere in an app, a computed value whose calculation raises raises again
wherever it is read, so what shows it keeps its last good text, or stays
empty, and never shows a stand-in such as `NaN`. Each error is reported
once, in the browser's console, and `spidder dev` shows it in a panel on the
page, with the component and the file it came from.

### Putting an app with pages online

A static host has no file at `/people/42`, so it must be told to show the
app there. `spidder build --host` writes what each host reads:

| `--host` | Writes | For |
|---|---|---|
| `github` (the default) | `404.html`, the app again | GitHub Pages |
| `netlify` | `_redirects`: `/* /index.html 200` | Netlify |
| `vercel` | `vercel.json` with the same rewrite | Vercel, deploying the folder itself (`vercel deploy dist`) |
| `cloudflare` | nothing | Cloudflare Pages, which shows `index.html` for unknown paths as long as there is no `404.html` |
| `surge` | `200.html`, the app again | Surge |

An app served from a sub-folder, such as a GitHub Pages project site at
`you.github.io/myapp/`, is built with `--base /myapp/`. Its paths stay as
written: `"/people"` in the table, `a(href="/people")` and
`navigate("/people")` all mean `/myapp/people`, and `location()` gives
`/people`. A link or image written `/...` gets the folder in front;
other addresses are left alone. Both can go in `pyproject.toml`:

```toml
[tool.spidder]
base = "/myapp/"
host = "github"
```

GitHub Pages serves `404.html` with the status 404: people see the right
page, but a search engine sees a missing one. `spidder dev` serves an app
with pages at every path, always from the root.

### `spidder preview`

```sh
spidder build
spidder preview                         # http://127.0.0.1:8080
```

serves the built folder the way a host serves it, so what you try on your
machine is what a visitor gets, and the browser's network tab shows the
sizes they download:

- **Compressed.** Text files (HTML, JavaScript, CSS, JSON, SVG) go out
  gzipped to a browser that accepts it, as GitHub Pages, Netlify, Vercel and
  Cloudflare send them. A plain file server such as `python3 -m http.server`
  sends them as they are, often three to ten times larger, so a build looks
  slower there than it is.
- **At the app's folder.** An app built with `--base /docs/` (or `base`
  under `[tool.spidder]`) is served at `/docs/`.
- **Every path.** A page's own HTML (`about/index.html` for `/about`) where
  the build wrote one, and otherwise the app's page, for its `Router` to
  show the path, as the host rules a build writes do.
- **Ranges.** A browser asks for part of a video or audio file to seek in
  it, and gets that part, as from a host (`spidder dev` answers them too).

It serves `dist/` as the last build left it, so build again after a
change; `spidder dev` is what serves your source with live reload.
`--out-dir` names another folder, `--port` another port, and
`--allow-host` a forwarded address to answer besides localhost.

**Hosting it yourself?** A server you run must compress too. nginx does
with `gzip on;`, or, with `spidder build --precompress` (or `precompress =
true` under `[tool.spidder]`), sends the `.gz` copy the build wrote beside
each text file, already compressed as hard as gzip goes, with
`gzip_static on;`. The hosts `--host` names compress by themselves, so
there the copies would only add files to upload: it is off by default.

**Small pages hold their files.** A page that stays under 14 KB gzipped with
`styles.css` and `app.js` written into it, about what a server sends before
it waits to hear back, gets them inside it: a phone then has the whole app
after one round trip instead of three. On a phone's network (150 ms away,
1.6 Mbps, a 4× slower CPU), a 200-row app paints about 300 ms sooner and
answers its first search about 250 ms sooner. The build says when it does.

- **A bigger page keeps them apart**, as files the browser keeps for the
  next page and visit. When only the stylesheet fits, only it goes in: it
  is what holds back the first paint.
- **The bundle stays apart** with `--split`, with `@js` scripts and with
  `--source-map`, each a file it names by a path beside it.
- **To keep them apart anyway**, `--no-inline`, or `inline = false` under
  `[tool.spidder]`: for a Content Security Policy that refuses inline
  styles, say. The files are written either way.

### `spidder deploy`

```sh
spidder deploy                          # GitHub Pages
spidder deploy --host netlify           # or vercel, cloudflare, surge
```

builds the app, with the options `spidder build` takes, then puts `dist/`
online. spidder holds no sign-in of yours:

- **GitHub Pages** is a branch of the app's own repository. The build is
  committed as the whole of the `gh-pages` branch, on top of what the
  remote `origin` has there, and pushed with git, which asks for a password
  if it needs one. Your own branch, index and files are not touched. The
  folder is worked out from the remote: `you.github.io/notes/` for the
  repository `notes` (as if built with `--base /notes/`), the root for
  `you.github.io` or a site with a `CNAME` in `public/`. The first time, set
  the repository's Pages source to the `gh-pages` branch. A deploy that
  changes nothing pushes nothing. `--remote` and `--branch` name others.
- **Netlify, Vercel, Cloudflare Pages and Surge** have their own tools,
  which you install and sign in to once: spidder runs `netlify deploy --dir
  dist --prod`, `vercel deploy dist --prod`, `wrangler pages deploy dist
  --project-name NAME` (the app's folder name, or `--project`), or `surge
  dist [--domain]`. If the tool is missing, it says how to install it.

`--dry-run` builds and says what it would do. `host`, `project` and
`domain` can go under `[tool.spidder]` in `pyproject.toml`.

## Checking an app

`spidder check` reports every error and warning in the app, and in every
file it imports, without building anything. A build stops at the first
error; a check carries on and reports an error in each component and
helper function, and goes on to check the files that import one with an
error. It writes nothing, so it takes a fraction of a second: quick enough
for a pre-commit hook or CI.

```text
$ spidder check
error: `coutn` is not defined in this component
  --> app.py:7:22
  |
7 |     return button(f"{coutn}", on_click=lambda: set_count(count + 1))
  |                      ^
  = help: did you mean `count`?

error: `itmes` is not defined in this function
  --> parts.py:4:16
  |
4 |     return len(itmes)
  |                ^
  = help: did you mean `items`?

Checked 2 files: 2 errors.
```

A name that looks misspelled ends with the one in scope it is closest to,
as `coutn` does here, and so does a prop, an element, a component, a setter
or an import. It exits with 1 if it finds an error, and 0 if there are none,
even with warnings. Name files to check only those, and what they import:
`spidder check components/card.py`. A file is checked as part of the app
whose `pyproject.toml` is above it, so its imports mean what they mean when
the app is built. A file that nothing imports is not built, and is checked
only if you name it.

A warning is code that builds and runs, but probably not as you meant. A
build prints warnings too, and still builds. Besides the one for state read
after its setter (in [Forms](#forms)), there are nine:

- **A page that starts with the wrong component.** A page starts with the last
  component in the app's file. With `App` first and `Field` below it, the page
  shows only a `Field`, or nothing at all if that needs a value which only
  `App` gives it. The warning names the component to put last.
- **A misspelled class name**, `bg-bleu-500`: Tailwind has no such class, so it
  gives no style, and nothing on the page says why. The warning says which one
  was meant, `bg-blue-500`, and an editor can put it right. A name with a `:`
  that gives no style, such as `dm:h-12`, gets a warning too, since only
  Tailwind's names have one. A name of your own, such as `row` or
  `btn-primary`, gets none.
- **A misspelled name in `style={...}`**, `"colr"`: a browser leaves out what
  is no CSS property, and says nothing. The warning says which one was meant,
  `"color"`. A custom property, `"--tone"`, is your own, and gets none.
- **A class name put together from pieces**, `f"bg-{tone}-100"`: Tailwind
  never sees it whole, so a production build has no CSS for it.
- **An `img` without `alt=`**: someone who can't see it doesn't know what it
  shows. Say what it shows, or write `alt=""` for an image that is only
  decoration, so a screen reader skips it. An `area` with a link gets the
  same warning.
- **`autoplay=True` on a video or an audio with sound**: browsers don't start
  one before someone has clicked on the page. Add `muted=True` to a video, or
  start it from a button.
- **A field that a `TypedDict` doesn't have**, `product["stok"]`: reading it
  raises a `KeyError` when the page runs. It follows a value from where its
  type is written, through loops, functions, state and props, to the columns
  of a `Table` and the fields a chart is given. It says nothing about a value
  whose type isn't written or isn't certain, about a field that may be missing
  (`NotRequired`), or where the code looks first: `if "note" in order`, or
  a `try` with `except KeyError`.
- **A number or a date where a component takes text**, `Badge(count)` for
  `label: str`: most components show it, but one that uses it as text fails
  when the page runs, as `DatePicker(value=date(2027, 1, 5))` does. The
  warning says how to give it as text. For a component of your own that takes
  both, write `label: str | int`.
- **Something a later version of spidder will remove**: a name you import, an
  argument, a setting or an option. The warning says what to write instead, at
  each line to change, and an editor strikes it through. Your app works as
  before until then; [STABILITY.md](STABILITY.md) says how long that is at
  least. Nothing is on its way out today.

Some errors stop a file's check: a syntax error, an import or signature that
is wrong, or a constant at the top of the file. What comes after them would
be checked against something wrong, so it is not checked until they are
fixed.

In VS Code, the
[spidder extension](https://marketplace.visualstudio.com/items?itemName=spidder.spidder)
underlines each problem where it is as you type, with `spidder lsp` (below),
before you save. A misspelled name has a quick fix: press `Ctrl+.`
(`Cmd+.` on a Mac) on it and choose Change to `count`. It is on
[Open VSX](https://open-vsx.org/extension/spidder/spidder) too, its code is
at [spidder-dev/vscode](https://github.com/spidder-dev/vscode), and
[its guide](https://spidder.in/docs/vscode) covers every feature.

### In your editor

`spidder lsp` is a language server: an editor starts it, and it shows the
problems `spidder check` finds as you type, before you save, with the fix
for a misspelled name. It reads the text in the editor, not the file on
disk, and checks the whole app that the file belongs to, so an edit to
`components/card.py` that breaks `app.py` is shown in `app.py`. It checks
about 150 ms after you stop typing, and a check of an app of 40 files
takes about 15 ms.

In Neovim 0.11 or later, add this to `init.lua`:

```lua
vim.lsp.config("spidder", {
  cmd = { "spidder", "lsp" },
  filetypes = { "python" },
  root_markers = { "pyproject.toml" },
})
vim.lsp.enable("spidder")
```

In another editor, add a language server for Python files whose command is
`spidder lsp`, talking on stdin and stdout. It can run beside the Python
language server you already use: spidder reports only spidder's problems.
`spidder` must be on the editor's `PATH`, so start the editor from the
project's virtual environment, or give the full path to `spidder` in
`.venv/bin` (`.venv\Scripts` on Windows). The server logs one line per
check, with how long it took, to the editor's language server log.

`spidder check --json` prints the same as one line of JSON, for editors and
scripts. Each problem has a `severity` (`error` or `warning`), a `file`, a
`line` and `column` where it starts and an `end_line` and `end_column` where
it ends, a `code` that names the kind of problem and stays the same when its
message is reworded (`unknown-name`), the `message`, and a `suggestion`:
for a name that looks misspelled, the one it is closest to, and for one that
will be removed, its new name, to write in place of the span, quotes
included for a field (`null` otherwise). Lines and columns count from 1,
and columns count characters.

```json
{"version":1,"files":["app.py","parts.py"],"problems":[{"severity":"error","file":"app.py","line":7,"column":22,"end_line":7,"end_column":27,"code":"unknown-name","message":"`coutn` is not defined in this component","suggestion":"count"}, ...]}
```

## Testing

Tests are Python too. A file named `test_*.py` (or `*_test.py`) that imports
`spidder.testing` holds tests: each function named `test_...` puts a
component on a page, acts on it as a person would, and asserts what the page
shows. `spidder new` makes `tests/test_counter.py` to start from.

```python
from spidder.testing import render, click
from components.counter import Counter


def test_counts_each_click():
    screen = render(Counter())
    button = screen.find(role="button", name="Click me")
    click(button)
    click(button)
    assert screen.find(text="2").tag == "p"
```

`spidder test` runs them in a browser already on your machine, headless:
Chrome, Chromium, Edge or Firefox, the first it finds. Nothing is
downloaded. It prints a dot for each test that passes, and for each that
fails, the line it failed on and why:

```text
$ spidder test
spidder test: 3 tests in 1 file, in Chrome (headless)

tests/test_counter.py ..F

FAILED tests/test_counter.py::test_fails_on_purpose
tests/test_counter.py:20
    assert screen.find(css="p").text == "5"
AssertionError: assert '1' == '5'

1 failed, 2 passed in 0.26s
```

- **Finding elements** is by what a person sees: `find(text="Save")`,
  `find(role="button", name="Save")`, or `find(label="Email")` for the field a
  label names, with `find(css=".total")` when nothing else fits. `find`
  waits up to a second for exactly one match. If it finds none, or several,
  the test fails with what the page does show. `find_all` gives every
  match, and `has` says whether there is one.
- **An element** has `text`, `value`, `checked`, `disabled`, `tag`,
  `classes`, `focused` and `visible`, `attr("href")` for any attribute, and
  `find` to look inside it.
- **Acting:** `click`, `fill(field, "text")`, `choose(select, "Large")`,
  `check(box)` and `check(box, False)`, `press(field, "Enter")`,
  `submit(form)`, on a form or anything in one, and `scroll(box, 400)`, for
  an element that scrolls, so its `on_scroll` hears it. A test's page has no
  Tailwind, so a box scrolls there only with `overflow-y: auto` in its
  `style=`, not in `className`; `scroll()` says so when it can't. Each waits
  for the page to update. An error in the app, such as a ZeroDivisionError as the page
  updates after a click, fails the test at the line that caused it.
- **`assert`** shows both sides of a comparison that fails.
- **Each test starts fresh:** it runs in a page of its own, so state, shared
  state included, is new in every test.
- **Shared steps:** other functions in a test file can find, act and
  `assert` too, so tests share steps: `add_todo(screen, "Milk")`.
- **Files:** `pick(screen.find(label="Photos"), "beach.png")` picks files
  on a file input, as a person would (`multiple=True` for more than one).
  Each is a small file named so, with a type from its name, or `type=`.
- **Pages at a path:** `render(App(), url="/users/42?tab=posts")` opens an
  app with a `Router` at that path. `screen.url` is the path it is at now,
  after a link or `navigate()`, and `screen.title` the tab's title, as
  `page_title()` set it.
- **Copied text:** `screen.copied` is what the app last copied with
  `clipboard()`, and `None` before. The machine's own clipboard is left alone.
- **Dark:** a test starts light, whatever the `theme` setting or the
  machine says, so it passes the same everywhere.
  `render(App(), theme="dark")` starts it dark, as `set_theme("dark")`
  would.

### Standing in for the server

`mock_fetch(url, json=...)` answers what the app fetches from that URL, so a
test needs no server. Set it up before the app fetches:

```python
from spidder.testing import render, fill, submit, mock_fetch
from components.todos import Todos


def test_adds_a_todo():
    mock_fetch("/api/todos", json=[{"title": "Milk"}])
    added = mock_fetch("/api/todos", method="POST", json={"title": "Eggs"})
    screen = render(Todos())
    assert screen.find(role="listitem").text == "Milk"
    fill(screen.find(label="New todo"), "Eggs")
    submit(screen.find(label="New todo"))
    assert added.requests[0].json == {"title": "Eggs"}
```

- **The answer** is `json=` or `text=`, with `status=` (200 unless given:
  `status=500` tests what the app does when the server fails) and `method=`
  (`"GET"` unless given). The newest mock for a method and path answers; a
  mock with `?` in its URL answers only that query.
- **What was sent:** `requests` lists each request it answered, with
  `method`, `url`, `json`, `text`, `form` and `files` (for a form that sends
  files) and `headers`.
- **Loading states:** `delay=0.2` answers after 0.2 seconds, so a test can
  see the page while it waits, then `find` what the answer brings, or
  `wait(0.2)` for it. The answer comes only in one of these two, so a slow
  machine doesn't change what the test sees.
- **Answers in pieces:** for `stream="text"`, `pieces=["Hel", "lo"]`; for
  `stream="jsonl"`, a list of dicts. The first comes after `delay=`, and each
  other `every=` seconds later, so `wait` can look at the page between two:

  ```python
  def test_shows_the_answer_as_it_comes():
      mock_fetch("/api/chat", method="POST", pieces=["Hel", "lo"], delay=1, every=0.5)
      screen = render(Chat())
      click(screen.find(text="Ask"))
      wait(1)
      assert screen.has(text="Hel")
      wait(0.5)
      assert screen.has(text="Hello")
  ```

  `cut_off=True` loses the connection after the last piece, to test what the
  app says then.
- **Files:** `download` is answered too, and a test saves nothing to the
  disk; `requests` shows that the app asked.
- **Nothing goes out:** a fetch that no mock answers fails the test, with the
  `mock_fetch(...)` line to add. Uploads with `progress` are answered too.

### Callbacks and timers

`calls()` stands in for a parent: give it to a callback prop, and it keeps
the arguments of each call. `wait(seconds)` lets that much time pass on the
page's clock, at once, so `after` and `every` can be tested without the test
waiting:

```python
from spidder.testing import render, fill, click, calls, wait
from components.forms import NameForm, Toast


def test_saves_the_name():
    saved = calls()
    screen = render(NameForm(on_save=saved))
    fill(screen.find(label="Name"), "Ada")
    click(screen.find(role="button", name="Save"))
    assert saved.calls == [["Ada"]]


def test_the_toast_goes_after_3_seconds():
    screen = render(Toast())
    assert screen.has(text="Saved")
    wait(3)
    assert not screen.has(text="Saved")
```

- **`saved.calls`** is a list with the arguments of each call, first to
  last: `[["Ada"]]` after one call with `"Ada"`, `[[], []]` after two calls
  with none. A name set to `calls()`, and to nothing else, in the same
  function can be given to any callback prop.
- **`wait(3)`** runs each timer due in the next 3 seconds, in order, and lets
  the page update after each: `every(1, ...)` runs three times. A test that
  does not call `wait` sees time pass as it really does.

A test imports what it tests from the project's folder (`components.counter`),
or from beside it, as pytest does. Test files that do not import
`spidder.testing`, such as a backend's pytest tests, are left alone.

| Command | Runs |
|---|---|
| `spidder test` | every test file under this folder |
| `spidder test tests/test_cart.py` | these files, or the test files in these folders |
| `spidder test -k "cart and not empty"` | the tests whose file or name matches, with `and`, `or` and `not`, as pytest's `-k` |
| `spidder test --open` | in your own browser: each failing test's page stays on show, and reloading compiles and runs them again |
| `spidder test --json` | the same, with the results as one line of JSON |
| `spidder test --browser firefox` | in Firefox (or `chrome`, `chromium`, `edge`); `SPIDDER_BROWSER` names any other program |

It exits with 0 when every test passes, 1 when one fails, 2 when the tests
could not run (a test file that does not compile, no browser), and 5 when it
finds no tests, as pytest does.

Not yet: the page has no Tailwind CSS, so a class such as `hidden` does not
hide an element from `visible`.

## Keeping state when you save

When you save, `spidder dev` reloads the page, and each `state()` comes back
with the value it had: what you typed, the count you clicked to, the shared
cart. The page is still built afresh from your new code; only the values
are carried over.

- Each value goes back to the same `state()` in the same component, by
  name: the second `Row`'s `on` to the second `Row`. Rows the page builds
  later, after data arrives, start afresh.
- Change a `state()`'s starting value, `state(0)` to `state(10)`, and the
  new value is used.
- Numbers, text, booleans, `None`, and lists and dicts of them are kept.
  Records, sets, tuples, and dicts with keys that are not strs start
  afresh.
- A save that does not compile keeps them until the save that fixes it.
- Reloading the page yourself starts afresh, as does `spidder build`: none
  of this is in a release bundle.

## From the page to your Python

On the page `spidder dev` serves, press Alt+X (Option+X on a Mac), then
click any part of the app. A small box shows which line of your Python
makes that part, and what you would otherwise search the code for:

> **Button** from **app.py line 17**
>
> Greyed out because `count` is `0`.
> Clicking it sets `count`.
> Changes when `count` changes.

- **Open in editor** opens the line in VS Code, as does each line number in
  the box.
- **More** shows each value the part uses: what it is now, what it is worked
  out from, and what on the page changes it. For a button, it shows what a
  click updates.
- **Parent** goes to the element the part is in.
- Esc, or the cross, closes the box. The app works as usual beside it, and
  the values in it follow the app.

It names your code: a `Button` from `spidder.ui` leads to the line where you
call it, not into the library.

Two settings change it, under `[tool.spidder]` in `pyproject.toml`. Start
`spidder dev` again after you change them:

```toml
[tool.spidder]
inspect = "alt+i"              # another shortcut, or false to turn it off
editor = "cursor"              # which editor the links open
```

- `inspect` is one letter or digit with `ctrl`, `alt` (Option) or `cmd`, and
  `shift` if you like. A browser keeps some shortcuts for itself, such as
  Ctrl+T, and a page never gets those.
- `editor` is `"vscode"` (the default), `"vscode-insiders"`, `"vscodium"`,
  `"cursor"`, `"windsurf"`, `"antigravity"`, `"kiro"`, `"trae"`, `"zed"`,
  `"pycharm"` or `"idea"`. For another one, write the link it opens files
  with, with `{file}`, `{line}` and `{column}` in it:
  `"emacs://open?url=file://{file}&line={line}"`. If the code is on another
  machine, name it in the link:
  `"vscode://vscode-remote/ssh-remote+myserver{file}:{line}:{column}"`.
- `SPIDDER_EDITOR` in your own environment comes before the project's
  `editor`, so each person on a team can use their own.

"Open in editor" is a link that your browser hands to the editor: the
server opens nothing, so no other website can make it open a file. All of
this is only in `spidder dev`. A built app holds none of it.

## Errors and breakpoints point at your Python

`spidder dev` writes a source map beside each compiled file, so when the
running app raises an error, the browser's developer tools show the line
in your `.py` file, not the JavaScript spidder wrote. A breakpoint works the
same way: set it on a line of your `.py` file in VS Code's JavaScript
debugger, and the app stops there. With the
[spidder extension](https://marketplace.visualstudio.com/items?itemName=spidder.spidder)
(0.5.0 or later), run spidder: Debug app: it serves the app and opens it
in Chrome under the debugger.

Where a breakpoint on a line stops:

- **A statement in a helper function**: each time it runs.
- **An element**: when it is built.
- **A lambda**, such as `on_click=lambda: set_count(count + 1)` or one
  passed to a component: each time it is called, not when the element is
  built, even on the element's own line.
- **A computed value**, such as `twice = doubled(count)`: when it is first
  worked out, and again each time what it reads changes.
- **A lifetime function** (`on_mount`, `on_cleanup`, `every`, `after`):
  when it runs, not when it is set up.

Paused there, the variables are your Python names. A value made with
`state()` shows as `Signal {value: 3, ...}`: its `value` is what it holds
now. The code that writes an element's text runs on the element's line,
so a breakpoint there stops when the element is built, not each time the
text changes: to stop on a change, put the breakpoint on the lambda or the
computed value that makes it.

`spidder build --source-map` does the same for a release build: it writes
`app.js.map` beside the bundle. It is off by default, because the map holds
your Python source, and anything put on a public site can be read. Use it
when you want to: for a private site, or to upload to an error tracker
without publishing it.

## Release builds

```sh
spidder app.py --release
```

writes **one file**: the app, every file it imports, and only the parts of
the runtime the app uses, minified. A counter is about 2.6 KB gzipped. The
development build is about 100 KB, because it holds the whole runtime. The
minifier only removes comments and indentation and keeps every line break,
so it cannot change what the code means. Every browser test runs against
both builds.

```js
import { mount, Counter } from "./counter.js";   // a release bundle
mount(Counter, document.getElementById("app"));
```

## Splitting the code by page

```sh
spidder build --split
```

puts each page a `Router` shows in a file of its own (`_pages/About.js`),
loaded the first time the page shows and kept after that, so the first
visit loads the app and the page it opens on, not every page. The main
bundle keeps the runtime, what is shown outside the `Router`, and every
component that more than one page uses. `split = true` under
`[tool.spidder]` makes it the default.

- **Pages in files of their own split.** The components of the file you
  compile are all exported from the bundle, so a page defined there stays
  in it: `from pages.about import About` splits, `def About()` beside
  `App` does not. So does a page that is also shown outside the `Router`.
- **The first time a page shows, it waits for its file.** It shows nothing
  until the file arrives; later visits build it at once. A file that cannot
  load shows the `Router`'s error page, and going to the page again tries
  again.
- **It pays off as pages grow.** The runtime is the same size either way:
  in `tests/fixtures/split`, three small pages, the main bundle is 16.5 KB
  split against 16.8 KB whole.

## The page's title and description

Search results, link previews in chat apps and social sites, and the
browser tab before the app loads all read the page's HTML, not the app.
Name the page in `pyproject.toml`:

```toml
[tool.spidder]
title = "Team directory"
description = "Find anyone on the team, by name or role."
```

`spidder build` writes them into `index.html` as `<title>`,
`<meta name="description">` and the Open Graph tags link previews read
(`og:title`, `og:description`, `og:type`). `spidder dev` names the tab the
same way.

- **Without `title`**, the page is named after the project, `name` under
  `[project]`; with no `pyproject.toml`, after the component it mounts.
  `spidder new` writes a `title` from the folder's name.
- **Without `description`**, none is written, rather than an empty one: a
  search engine then picks text from the page.
- **A page's own title**, from `page_title()`, shows once the app runs. When
  pages are pre-rendered (below), it is also written into that page's HTML.
- They are text in quotes, as TOML writes it: `title = "Say \"hi\""`.
  Anything else is an error that says so.

## Dark mode

A page is light unless you say otherwise. Give the dark look with
Tailwind's `dark:` classes, and let visitors switch:

```python
from spidder import component, div, button, theme, set_theme

@component
def App():
    dark = theme() == "dark"
    return div["min-h-screen bg-white text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100"](
        button("☀️ Light" if dark else "🌙 Dark",
               on_click=lambda: set_theme("light" if dark else "dark")),
    )
```

- **`theme()`** is `"light"` or `"dark"`, whichever the page shows. What
  reads it follows it, as it would a state, through a function at the top
  of a file too: `p(shown())` updates when `shown()` reads `theme()`. In a
  constant at the top of a file it is an error, since that is worked out
  once.
- **`set_theme(choice)`**, in a handler, shows `"light"`, `"dark"`, or
  `"auto"`: as the device is set, following it while the page is open. The
  choice is kept in the browser, so the next visit starts in it, and the
  app's other open tabs follow it.
- **`theme_choice()`** is that choice, `"light"`, `"dark"` or `"auto"`,
  kept over a reload; before any, the `theme` setting. After
  `set_theme("auto")`, `theme()` says what the device shows and
  `theme_choice()` stays `"auto"`, so a picker with a Device option can show
  it ticked: `checked=theme_choice() == "auto"`. What reads it follows it,
  in other tabs too.
- **`dark:` classes apply while the page shows dark**, not whenever the
  device is dark, so a page that never chooses dark stays light.
- **Until a visitor chooses**, the page shows the `theme` setting, light by
  default:

  ```toml
  [tool.spidder]
  theme = "auto"   # "light" (the default), "dark", or "auto": the device's
  ```

- **No flash of white.** `spidder build` and `spidder dev` put a few lines
  of script at the top of the page's head that set `data-theme` and CSS
  `color-scheme` on `<html>` before the page is drawn. The browser then
  draws its own controls and scrollbars dark too.
- **Each app keeps its own choice**, under its title, so apps that share an
  address, as every `spidder dev` does at localhost:8000, don't take each
  other's.
- **spidder.ui's components have a dark look**, and `ThemeToggle()` is
  the switch above, ready-made: a moon on a light page, a sun on a dark
  one. A `className=` of yours replaces a component's colour in both
  themes; add a `dark:` class to give dark its own.
- **What it doesn't do:** images, logos and what `@js` widgets draw stay as
  they are. On a
  pre-rendered page, text that reads `theme()` is as the build saw it (the
  `theme` setting, light for `"auto"`) until the app runs; the colours are
  the visitor's from the start.

## Ready-made HTML for public pages

`spidder build` (and `spidder deploy`, which builds) writes each page's HTML
as well: `about/index.html` for `/about`, and `index.html` for `/`. A browser
on your machine (Chrome, Chromium, Edge or Firefox, as `spidder test` finds
one; nothing is downloaded) opens the built app at each path, waits until
nothing on the page has changed for a moment, and saves what it shows. A
visitor then sees the page before the JavaScript loads, and search engines
and link previews read its text without running any.

- **Without a browser**, the build says so in one line and goes on without
  the pages' HTML, as builds did before. To have a build fail instead, ask
  for it: `--prerender`, or `prerender = true` under `[tool.spidder]`.
- **To turn it off**, `--no-prerender`, or `prerender = false`.
- **A build takes longer**: it opens the browser each time, and waits up to
  60 seconds for a slow page. The build's last line says how long it took.
  A browser that is installed but can't run (in a container missing its
  libraries, say) is noticed at once, and the build goes on without it.
- **Every build runs the app.** Code that runs when a page shows, such as
  `on_mount`, a `fetch` from another site or an analytics call, runs in that
  browser on each build, and what such a request returned at build time is
  in the saved HTML until the script loads. Requests to your own `/api`
  find no backend, so those pages get no HTML of their own (below). If a
  build must not run the app, use `--no-prerender`.

- **Pages with a param** (`/people/<id>`) have no HTML of their own: there
  is no list of ids to make them for. The host shows them the app's page,
  as before, and a small script stops the home page's HTML showing there.
- **It is not hydration.** When the script loads, the app is built again in
  place of the HTML, in one step, so nothing flickers. Until then, links
  work as plain links, and buttons do nothing.
- **What a visitor types before then is kept.** Inputs in the HTML take
  what is typed, picked or ticked; when the app is built, each goes into the
  app's matching input (by `id`, then `name`, `aria-label` or
  `placeholder`, then by its place), as if typed there: the input's
  `on_input` (and `on_change`, for ticks and choices) runs, so a search
  typed early runs. The focus and the cursor stay where they were.
- **What the browser shows at build time is what is saved**, once nothing
  has changed for 300 ms (or after 5 seconds). There is no backend while it
  builds, so a page that asks your own `/api/...` for data gets no HTML of
  its own, and the build says so: it would save the failed request. A page
  that differs for each visitor shows them the build's copy until the
  script loads.
- **Each page keeps its title.** A page that calls `page_title("Reports")`
  has `<title>Reports</title>` in its HTML, and the same in `og:title`, so
  its search result and link preview name it. The others keep the
  project's [title](#the-pages-title-and-description).

## Dynamic attributes

`className` and the other attributes take any expression. A constant is
written once; an expression that reads state gets one effect, which writes
only when the value actually changes.

```python
span(t["text"], className="line-through" if t["done"] else "")
span("x", className="text-red-600" if urgent else "text-slate-600")
button("Save", disabled=busy, aria_label=None if busy else "Save now")
```

`None` and `False` leave an attribute off, and `True` sets it empty, as HTML
boolean attributes expect. `style` also takes a dict: see
[Styling without Tailwind](#styling-without-tailwind).

## Status

Pre-alpha, published on PyPI ([CHANGELOG.md](CHANGELOG.md) lists each
version). The compiler accepts a deliberately
small subset: components,
`state`, nested elements, `className` and attributes (or the classes first,
`div["flex gap-3"](...)`), text children,
f-strings with format specs, arithmetic (`+ - * / // % **`), comparisons
including chains and `in`, `not`/`and`/`or`, conditional expressions, list
and dict literals (including `{**d}` and `[*xs]`), indexing and slices,
list, dict and set comprehensions and generator expressions with several
`for` clauses, `if` filters and unpacking, `:=` in helpers, the common builtins (with
their keyword arguments and `key=` functions), `str.format()` and most
string, list and dict methods, `import math`, `random`, `json` and `datetime`, `Counter` and `defaultdict`, `itertools` and `functools.reduce`, `statistics` and `string`, `re`, `@dataclass` records (fields, defaults, `replace`
and `asdict`), classes (methods, properties, one base class, dunder methods, `Enum`,
`TypedDict` and error classes), computed values (worked out with `+=`,
`if`, loops, `try` and `match` too), functions a component defines for its
handlers and its view, constants, helper functions with
`if`, loops, `try`/`except`, `match`, generators, `*args`/`**kwargs`,
functions inside functions and changes to their own lists and dicts,
conditional rendering, keyed lists, dynamic attributes, components with
props, callbacks, `children` and `*children`, components imported from other files,
state shared across components (`state()` at the top of a file), packages
with an `__init__.py`, calling
JavaScript (`@js` functions and `use=` on elements),
event values and forms, the `spidder.ui` component library, lifetime
functions (`on_mount`, `on_cleanup`, `every`, `after`), `fetch`, `post`,
`put`, `patch` and `delete` with retries and optimistic updates, answers
shown as they arrive (`stream=`), file uploads with progress, reading a picked file (`read_text`), copying text (`clipboard`), pages with `Router` and `navigate`, and `on_*`
handlers that call setters or callback props.

Anything outside that subset is **rejected with a Python line number**, never
silently miscompiled:

```
error: `mising` is not defined in this component
  --> app.py:5:20
  |
5 |         h1("Hi " + mising),
  |                    ^
```

Not yet supported, and the next milestone: the WASM backend.

Known gaps worth knowing about:

- **Light minification.** Release bundles drop comments and indentation but
  do not rename variables, by choice: that keeps the minifier unable to
  change meaning.
- **Imports from outside the entry file's folder** need the folder named
  in `[tool.spidder] paths` (see [Several files](#several-files)).
- **Python's standard library:** only `math`, `random`, `json` and
  `datetime` (most of each, see [Python's `math`](#pythons-math),
  [`random`](#pythons-random), [`json`](#pythons-json) and
  [`datetime`](#pythons-datetime)), [`zoneinfo`](#pythons-zoneinfo),
  [`time` and `uuid`](#pythons-time-and-uuid), `Counter`, `defaultdict`,
  [`deque`](#pythons-deque) and [`namedtuple`](#named-tuples) from
  `collections`, `typing.NamedTuple`, most of
  [`itertools`](#pythons-itertools-and-functoolsreduce), `functools.reduce`
  and [`partial`](#functoolspartial),
  [`statistics`](#pythons-statistics-and-string) and `string`,
  [`re`](#pythons-re), and `quote`, `quote_plus` and `urlencode` from
  `urllib.parse`. Other modules aren't compiled.
- **The CSS of a very large app takes longer to make** than with Tailwind's
  own program: about 0.1 seconds more for 1,000 different class names and 0.3
  to 0.7 for 3,000, or up to 0.6 and 2 on an Intel Mac. It is the same CSS. To
  use that program, download
  [Tailwind's standalone program](https://github.com/tailwindlabs/tailwindcss/releases)
  and set `SPIDDER_TAILWIND` to its path: `spidder build` then runs it.
- **A prop read always costs an effect**, even when the caller passes a
  constant, because the child is compiled once for every caller.
- **A whole float shows its `.0` only where the compiler can tell it is a
  float**, as JavaScript has one number type. It can tell for a float
  literal, `/`, `float()`, `math`'s float functions, `round(x, 2)` of a
  float, arithmetic with a float, a constant or a helper's local set only to
  floats, a helper that returns only floats, and a state started at one
  (`state(0.0)`): `8 / 2` shows `4.0`. It can't tell for a parameter, a
  fetched or parsed value, a mix (`x / 2 if x else 0`), or floats in a list
  or dict, which show as integers: `str([1.0])` is `[1]`. A state started at
  a float and later set to an int shows `2.0` where Python shows `2`. A
  type hint doesn't count, since Python takes an int for `x: float`. Use
  `f"{x:.1f}"` when the decimal point must show. Every other float displays
  as Python's `repr()` writes it, `2e-05` and `1.5e-07` included.

## Why JavaScript first

V1 emits readable JavaScript on purpose. It is debuggable in DevTools and
validates the whole developer experience at a fraction of the cost of a WASM
backend, while the rendering model is already final. Because the analyser and
the IR are independent of the emitter, moving to WASM changes one stage.

Worth being precise about why: the speed win over React comes from skipping
the virtual DOM, **not** from WASM. WASM cannot touch the DOM directly — it
reaches it through a JS glue layer either way. WASM's real benefit is
near-native speed for compute *between* DOM updates.

## Honest trade-offs

- The UI layer is a **typed subset** of Python, not the full dynamic language.
- `pandas`, `numpy` and `PyTorch` are C/Fortran-backed and cannot be compiled
  to the browser. They run server-side and the UI calls them. This is the
  normal shape for data and ML apps, and it is the price of a small bundle.
- A thin auto-generated JS glue layer ships. The promise is "no JavaScript
  *you* write," not "no JavaScript ships."

## Documentation

Written for someone joining the project: assumes Python, not Rust.

- [crates/spidder-compiler/ARCHITECTURE.md](crates/spidder-compiler/ARCHITECTURE.md)
  — a map of the compiler's source: the stages, what each file does, and
  which files to change for common tasks. Read this before changing it.
- [docs/CONCEPTS.md](docs/CONCEPTS.md) — the vocabulary: which words we kept
  from React, which are ours (build, live value, wire, no reruns), and what we
  leave out on purpose.
- [spidder.in/docs](https://spidder.in/docs) and
  [spidder.in/learn](https://spidder.in/learn) — how to use spidder, for
  people building apps with it.

`spidder docs` prints this README, so a `##` or `###` heading here is a page
there. Each example with a component is compiled by `cargo test`. Where one
leaves something out, a comment above it, `<!-- example` and then the
missing lines, gives it to the test (`<!-- example store.py` gives a second
file). Neither GitHub nor `spidder docs` shows the comment.

Code listings in `docs/` are quoted from real compiler output. CI fails if
one is out of date; to refresh it after a change:

```sh
python3 tools/sync-doc-snippets.py docs/CONCEPTS.md   # refresh quoted code
```

## Changes

What each release added is in [CHANGELOG.md](CHANGELOG.md), and what a
version number promises, now and from 1.0, is in [STABILITY.md](STABILITY.md).

## Development

```sh
cargo test                                        # 677 Rust tests
cargo clippy --all-targets -- -D warnings         # CI fails on any warning
./tests/run-browser.sh                            # 2079 checks in Chrome, both builds, and the lines below
./tests/run-browser.sh firefox                    # the same 2079 in Firefox (and `webkit`: Safari's engine)
OLDER=1 ./tests/run-browser.sh webkit             # the same in the Safari engine before today's (or `chrome`, `firefox`): tests/browsers.mjs
node tests/python-semantics.mjs                   # 874 answers checked against CPython
node tests/helpers.mjs                            # 341 helper calls checked against CPython, both runtimes
python3 tools/helpers-oracle.py                   # refresh CPython's answers for them
node tests/stdlib.mjs                             # 1068 standard-library calls (math to re) checked against CPython, both runtimes
python3 tools/stdlib-oracle.py                    # refresh CPython's answers for them
node --enable-source-maps tests/source-maps.mjs   # errors point at the Python line
node tests/class-merge.mjs                        # 33 className merges, source and release
python3 tools/python-oracle.py                    # refresh CPython's answers
node tests/surgical-dom.mjs                       # 8 checks (after compiling counter)
node tests/leaks.mjs                              # nothing stays in memory (after run-browser.sh)
node tests/leaks.mjs --plant                      # and a leak planted on purpose is caught
node tests/breakpoints.mjs                        # breakpoints on Python lines stop where they should
node tests/keep-state.mjs                         # state() keeps its value over a save in spidder dev
node tests/saved-state.mjs                        # saved_state() is there after a reload and in other tabs (or `saved-state.mjs firefox`, `saved-state.mjs webkit`)
node tests/places.mjs                             # every element in spidder dev knows its line of Python
node tests/inspect.mjs                            # Alt+X in spidder dev says which Python makes a part of the page (or `inspect.mjs firefox`, `inspect.mjs webkit`)
node tests/split-pages.mjs                        # spidder build --split loads each page from its own file
node tests/older-apps.mjs                         # apps written for older releases still work: tests/older-apps/README.md
node tests/older-apps.mjs --plant                 # and one that stopped working is caught
cargo run --bin spidder -- examples/tasks.py      # compile an example
cargo run --bin spidder -- dev examples/tasks.py  # serve it with live reload
cargo run --bin spidder -- explain examples/tasks.py   # print its wires
cargo run --bin spidder -- examples/dashboard.py --release   # three files, one bundle
cargo run --bin spidder -- dev examples/gallery.py    # the component library
cargo run --bin spidder -- preview                # serve a built dist/ compressed, at localhost:8080
tools/sync-components.sh                          # a new copy of spidder.ui from spidder-dev/components
python3 tools/sync-doc-snippets.py docs/CONCEPTS.md --check  # docs quote the real output
python3 tools/public-names.py                     # list what people can depend on again: docs/PUBLIC.md
npm ci --prefix bench && node bench/build.mjs && node bench/run.mjs   # benchmarks: bench/README.md
```

The browser suite runs the real compiled output against the real DOM of
Chrome, Firefox and WebKit (Safari's engine), including a seeded stress test
of 5,200 random list operations that checks order, row identity, row content
and disposal after every step. Firefox and WebKit run through Playwright:
`npm ci --prefix tests`, then `npx --prefix tests playwright install firefox
webkit` once. WebKit on Linux is Safari's engine, not Safari on a Mac.

## Releasing

1. If the components changed, release spidder-ui first (see its
   repository), then refresh the built-in copy with
   `tools/sync-components.sh` (or `tools/sync-components.sh <ref>` for a
   chosen commit), list the names again with `python3 tools/public-names.py`,
   run the tests, and commit both. If the release needs a
   newer spidder-ui, raise `spidder-ui>=` in `pyproject.toml`.
2. Set the new version in `pyproject.toml`, `Cargo.toml` (and so
   `Cargo.lock`) and `python/spidder/__init__.py`.
3. Add the version's section to `CHANGELOG.md`, and merge to `main`. That
   publishes it.

Once `check` passes on `main`, `.github/workflows/release.yml` sees a version
with no `vX.Y.Z` tag. It checks every file states the same version, builds
wheels for Linux, macOS and Windows, tests them, and publishes to PyPI with
trusted publishing (no stored token). Then it creates the tag and the GitHub
release, with the CHANGELOG section as the notes. A merge that leaves the
version alone publishes nothing.

## Contributing

Fixes and improvements are welcome. **Start from an issue, and start work
once a maintainer has assigned it to you:** a pull request without an assigned
issue is closed without review. The [contributing guide](CONTRIBUTING.md) has
the rules, then how to build, test and change the compiler.

Components are developed in
[spidder-dev/components](https://github.com/spidder-dev/components), not here.

## Community

- **Chat:** [Discord](https://discord.gg/Gth6aVUfzR), for questions, help and
  what you're building.
- **Bugs and feature requests:**
  [issues](https://github.com/spidder-dev/spidder/issues/new/choose), through
  the forms there.
- **Questions about spidder:**
  [Discussions](https://github.com/spidder-dev/components/discussions).
- **Security problems:** report them privately, as [SECURITY.md](SECURITY.md)
  explains.
- Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

spidder was founded by [Raj Kumar](https://spidder.in/about).

## License

MIT
