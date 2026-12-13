# Phase 4 — Forms and a Component Library

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-4`

This document continues [PHASE-3.md](PHASE-3.md), for the same reader: a
co-founder who knows Python well and has not written Rust. It uses the
vocabulary in [CONCEPTS.md](CONCEPTS.md) (build, live value, wire).

If you read only three sections, read **§2 (the result)**, **§4 (event
values)** and **§8 (what this does not prove)**.

## 1. What Phase 4 set out to do

Phase 3 ended with two items at the top of its roadmap:

1. **Event values and form input.** Handlers could not read what someone
   typed, so no app could have a text box: the first thing anyone builds.
2. **A component library.** Our own market analysis names "beautiful by
   default" as the empty column, and Phase 3 made a library possible.

Both are done. The library depends on the first item: half its components
are form controls.

## 2. The result

| | Before | Now |
|---|---|---|
| Rust tests | 117 | **131** |
| Browser checks (both builds) | 233 | **307** |
| Deliberately injected bugs the tests catch | 10 of 10 | **8 of 8** new ones (§7) |

What you can write now:

```python
form(
    on_submit=lambda: (set_todos(todos + [text]), set_text("")) if text else None,
    children=[
        input(value=text, on_input=lambda t: set_text(t)),
        button("Add", type="submit"),
    ],
)
```

and, with the library:

```python
from spidder.ui import Button, Card, TextField

Card("Profile", children=[
    TextField(name, on_input=lambda v: set_name(v), label="Name"),
    Button("Save", on_click=lambda: set_saved(True)),
])
```

## 3. Run it yourself

```sh
cargo test                                             # 131 Rust tests
./tests/run-browser.sh                                 # 307 browser checks, both builds
cargo run --bin spidderc -- dev examples/gallery.py    # the library, live
```

## 4. Event values, not event objects

### 4.1 What you write

A handler lambda may take **one parameter, and it receives the event's
value**:

| Event | The parameter is |
|---|---|
| `on_input`, `on_change` on a text field or textarea | the text, a `str` |
| the same on a `select` | the option picked, a `str` |
| the same on a checkbox or radio | whether it is ticked, a `bool` |
| the same on a `type="number"` or range input | a number, or `None` when empty |
| `on_keydown`, `on_keyup` | the key's name, e.g. `"Enter"` |

```python
input(value=name, on_input=lambda text: set_name(text))
input(type="checkbox", checked=done, on_change=lambda ticked: set_done(ticked))
input(on_keydown=lambda key: submit() if key == "Enter" else None)
```

### 4.2 Why a value and not an event object

React hands a handler an event object, and you dig the value out:
`e.target.value`, or `e.target.checked` for a checkbox. That is three
concepts (event, target, which property) for one thing you want, and the
property to read changes with the kind of input.

The compiler knows which event a handler is attached to, so it can hand over
the one value that event means. The rule fits in a table, and the Python
stays free of browser objects. `on_click` gives no value, so a click handler
taking a parameter is a compile error that lists the events that do:

<!-- snippet compile=tests/fixtures/errors/click_value.py -->
```text
error: `on_click` does not give a value, so its lambda takes no parameter: `on_click=lambda: ...`. A value comes with `on_input` and `on_change` (what was typed or picked), `on_keydown` and `on_keyup` (the key) and `on_drop` (the files dropped)
  --> click_value.py:7:35
  |
7 |     return button("Add", on_click=lambda e: set_count(count + 1))
  |                                   ^
```
<!-- /snippet -->

`on_input` on a `div` is an error too: only form controls have something
typed into them.

### 4.3 Doing more than one thing

A handler is still one Python expression, so two new forms of body cover
what real handlers need:

| You write | It means |
|---|---|
| `lambda: (add(), set_text(""))` | both calls, in order |
| `lambda: add() if text else None` | the call only if `text` is truthy |
| `lambda key: add() if key == "Enter" else clear()` | one or the other |

The two `set` calls in a tuple are applied together. Effects run once after
the handler, not once per call.

### 4.4 Forms behave

- **Submitting a form never reloads the page.** Browsers reload by default,
  which no Python developer expects, so the compiler stops it. Pressing
  Enter in a field submits the form, as users expect.
- **A field shows state, and keeps up after the user touches it.** Phase 2
  writes `value` and `checked` as live properties, so resetting state
  resets the field even after someone typed in it.
- **A `select` starts on the right option.** Found by the new browser test:
  the select's `value` was set before its options existed, so the browser
  showed the first option instead. The value is now written after the
  options.

## 5. `spidder.ui`, the component library

### 5.1 What is in it

| Component | For |
|---|---|
| `Button(label, on_click, variant, size, disabled, type)` | actions; `variant` is primary, secondary, danger or ghost |
| `Badge(label, tone)` | small status labels |
| `Card(title, children, description)` | panels |
| `Stack(children, gap, horizontal)` | spacing things in a column or row |
| `TextField(value, on_input, label, placeholder, type, hint)` | text input |
| `Checkbox(checked, on_change, label)` | yes/no; the label toggles it too |
| `Switch(checked, on_change, label)` | on/off |
| `Select(value, options, on_change, label)` | one of a list |
| `Tabs(tabs, selected, on_select)` | switching views |
| `Alert(title, children, tone)` | messages: info, success, warning, error |

A settings page built from nothing else, with no classes of its own
(`examples/gallery.py`):

![The gallery example: a settings page with tabs, a card of text fields and a select, and three buttons](images/phase-4-gallery.png)

### 5.2 Written in spidder

The library is one Python file of ordinary components, `spidder/ui.py`,
written in exactly the subset you write. Nothing in it is special-cased:

- **It ships inside the compiler**, so `from spidder.ui import Button`
  works wherever `spidderc` is installed. It is compiled with your app, like
  your own files.
- **Every call is checked.** A wrong prop on `Button` is a compile error at
  your line; a `TextField` handler that forgets its parameter is an arity
  error, because `on_input` is typed `Callable[[str], None]`.
- **It is real Python**, so editors autocomplete it and show each
  component's docstring.
- **It looks consistent by default.** It uses one palette (slate, with green,
  amber, red and blue for meaning) and one corner radius. Keyboard users get
  visible focus rings, and screen readers get the ARIA roles they need: a
  switch says it is a switch and whether it is on.

That the library could be written at all, with no compiler changes beyond
this phase's form support, is the real test of Phases 1–3.

### 5.3 A release build ships only what you use

Phase 3's release bundles kept every component of every file. For a library
that means shipping all of it to use one button. Release builds now follow
component calls from the entry file, across files and into `children`, and
keep only the components reached:

| App | Release bundle, gzipped |
|---|---|
| A counter using only `Button` | 1,997 B (`Button` and nothing else from the library) |
| `gallery.py`, using all ten | 5,632 B |

## 6. Problems found along the way

- **The select showed the wrong option** (§4.4): caught by the first run of
  the forms browser test.
- **A claim that was not true yet.** The library's docstring said "a release
  build includes only the ones you use" before that was implemented. Measuring
  the gallery bundle showed the claim was false, which led to §5.3.
- **Tabs stretched across the page.** Found by looking at a screenshot, not by
  a test: tests check behaviour, not looks. Fixed with one class.
- **A test that could hang instead of fail** (§7): fixed with a time limit per
  page.

## 7. How we know it works

- `tests/browser/forms.html` drives real browser events: typing, ticking,
  picking, pressing keys and submitting. It checks that the page does not
  reload, and that state flows back into controls after the user touched
  them.
- `tests/browser/library.html` exercises every library component: values,
  callbacks, variants, disabled buttons, ARIA attributes, and children
  inside `Card`.
- `tests/library.rs` covers loading the library, call checking against it,
  misspelled imports, and shipping only what is used.
- As before, every browser page runs against the development build and the
  release bundle.

Bugs introduced on purpose:

| Bug introduced on purpose | Caught by |
|---|---|
| Checkboxes give their text instead of ticked/unticked | forms and library pages |
| Number inputs give text, not numbers | forms page |
| A submitted form reloads the page | compiler tests + forms page |
| A select's value set before its options | forms and library pages |
| A tuple runs only its first call | compiler tests + forms page |
| The `else` of a conditional handler ignored | compiler tests + forms page, **after a fix to the tests** |
| Release bundles ship every library component | library tests |
| Components used only inside `children` dropped | library tests + library page (release) |

The `else` bug **first went undetected**: every handler in the tests ended in
`else None`, so no test ever took a real `else` branch. A key handler that
records Escape differently now does, in both the compiler and browser tests.

Running these also found a flaw in the test script itself. With the
"form reloads the page" bug, the forms page reloaded itself on every submit
and started its test again, forever, and the run hung for two hours rather
than failing. Each page now has a three-minute limit, and a page that never
finishes is reported as a failure.

## 8. What this does not prove

**The library is a start, not a design system.** Ten components, one theme,
no dark mode, and no way to restyle a component except by writing your own.
Dialogs, menus, tooltips and tables, which need focus management and
positioning, are not attempted yet.

**It is styled with Tailwind's classes**, loaded from Tailwind's CDN in the
dev server. A production app needs Tailwind in its build, which spidder does
not set up for you yet.

**Event values cover forms, not everything.** There is no mouse position,
no drag and drop, no files from a file input, and no way to stop an event
from bubbling.

**A `select` whose options are a list that later changes** keeps its value
only if the new options include it, as browsers do.

The earlier gaps still stand: only components cross files, and no speed
comparison against React has been run.

## 9. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Lifecycle (`on_mount`, `on_cleanup`) without dependency lists | Timers, fetching and subscriptions need a start and an end. |
| 2 | Fetching data | Most real apps show data from a server. |
| 3 | More of the library: dialog, menu, table | The components people look for next, and the hard ones. |
| 4 | Importing constants and helpers | Real libraries share more than components. |

## 10. Quick reference

```sh
cargo test                                          # 131 Rust tests
./tests/run-browser.sh                              # 307 browser checks (both builds)
spidderc dev examples/gallery.py                    # see the library
python3 tools/sync-doc-snippets.py docs/PHASE-4.md --check   # doc matches code
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **Event value** | What an event means for its element: the text typed, the box ticked, the key pressed. |
| **Form control** | An element someone types into or picks from: `input`, `textarea`, `select`. |
| **Component library** | Ready-made components you import instead of styling your own. |
| **ARIA** | Attributes that tell screen readers what an element is and its state. |
