# Phase 10 — Dialog, Menu and Table

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-10`

This document continues [PHASE-9.md](PHASE-9.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§4 (what it
promises)** and **§8 (what this does not prove)**.

## 1. What Phase 10 set out to do

`spidder.ui` covered buttons, forms and feedback, but not the three
components people look for next in any app with data: a **dialog** to
confirm something, a **menu** of actions, and a **table** of rows. Each is
harder than it looks, because most of the work is behaviour, not looks:
where focus goes, what the keyboard does, and what a screen reader hears.

The phase also gave the whole library a new look, and **icons**, which the
three new components need.

## 2. The result

```python
from spidder.ui import Dialog, Menu, Table

Menu("Actions", [
    {"label": "New project", "icon": "plus", "shortcut": "N"},
    {"label": "Delete all", "icon": "trash", "danger": True},
], on_select=lambda label: set_confirming(True) if label == "Delete all" else None)

Table(COLUMNS, projects, empty="No projects left")    # click a header to sort

Dialog("Delete all projects?", on_close=lambda: set_confirming(False),
       children=...) if confirming else None
```

(`examples/projects.py`.)

![The projects example with its Actions menu open: three items with icons, a shortcut, the active item highlighted and a red danger item, over a sortable table](images/phase-10-menu.png)

![The same page with the delete dialog open: the page behind is dimmed and blurred, focus is on the dialog's close button](images/phase-10-dialog.png)

All three are written in spidder itself, in `python/spidder/ui.py`, like the
rest of the library. Their behaviour needed four small additions to the
compiler, each of which any app can use as well:

| Addition | What it is for |
|---|---|
| `dialog(modal=True, ...)` | Shown with the browser's `showModal()`: focus stays inside, the rest of the page is inert, Escape closes it |
| `autofocus=True` on any element | Focuses it when it appears, not only on page load; gives focus back when it leaves |
| `on_keydown` on a non-form element | Arrow keys, Home, End and Space no longer scroll the page |
| `sorted(xs, key=lambda x: ..., reverse=...)` | Sorting by a column, stable as in Python |

Also new: the elements `dialog`, `kbd`, `svg`, `path` and `circle`, and the
attributes `tabindex`, `colspan`, `rowspan`, `scope`, `style`, `width`,
`height` and the SVG ones (`view_box`, `d`, `fill`, `stroke`, ...).

The Table's sort is one computed value (see [PHASE-9.md](PHASE-9.md)), and
compiles to one line:

<!-- snippet file=dist/spidder/ui.js start="const shown = __rt.computed(() => (sort_by" end="const shown = __rt.computed" -->
```javascript
const shown = __rt.computed(() => (sort_by.get() ? __rt.sorted(rows(), ((row) => __rt.pyAt(row, sort_by.get())), descending.get()) : rows()));
```
<!-- /snippet -->

## 3. What you write

**Dialog.** Show it conditionally and hide it in `on_close`, which runs on
its close button, on Escape and on a click outside it:

```python
Dialog("Delete project?", on_close=lambda: set_asking(False),
       description="This cannot be undone.", children=[...]) if asking else None
```

`size` is `"sm"`, `"md"` or `"lg"`.

**Menu.** `items` is a list of dicts, each with a `"label"`, and optionally
an `"icon"` (an `Icon` name), a `"shortcut"` shown on the right, and
`"danger": True`. `on_select` receives the label picked. `align="end"` lines
it up with the button's right edge.

**Table.** `columns` is a list of dicts: `{"key": "age", "label": "Age"}`,
plus `"align": "right"` for numbers and `"sortable": False`. `rows` is a list
of dicts. With no rows it shows `empty`.

**Icon.** `Icon("check")` draws one of 24 icons in the current text colour:
check, x, plus, minus, the chevrons, arrow-right, info, success, warning,
error, search, mail, user, settings, edit, copy, trash, download, more and
calendar. `Button` takes `icon=` (before the label) and `end_icon=` (after it).

**Smaller additions:** `Button(loading=True)` shows a spinner and is
disabled, made for `loading=saving` with `post`; `AsyncView(on_retry=reload)`
adds a Retry button to the error; `Badge(dot=True)` adds a status dot; and
`Stack(justify="end")` lines up a row of buttons.

What is rejected, with a line number:

| You write | Why | Message |
|---|---|---|
| `div(modal=True)` or `dialog(modal=open)` | only a dialog can be modal, and opening is done by showing it | "`modal=True` only works on `dialog(...)`, and only as the literal `True`" |
| `sorted(rows, key=len)` | a key is a lambda | "`sorted()` takes a list, and optionally `key=lambda x: ...` and `reverse=`: this one has a `key=` that is not a lambda" |
| `sorted(rows, key=lambda a, b: a)` | a key takes one value | "... this one has a `key=` lambda that does not take one argument" |

## 4. What it promises

Each is checked by `tests/browser/library.html`, in both builds:

**Dialog**

1. **It is modal.** It opens with `showModal()`, so the page behind cannot
   be clicked or reached with Tab.
2. **Focus moves in, and comes back.** On opening, focus goes inside it; on
   closing, by any route, focus returns to what opened it.
3. **Three ways to close, one `on_close`.** Escape, the close button and a
   click outside each run it once. A click inside does not.
4. **It is named.** Screen readers announce its title.

**Menu**

5. **Keyboard first.** Focus moves into the open menu. Up and Down move
   through it, wrapping round; Home and End jump; Enter or Space picks;
   Escape and Tab close it without picking. Focus returns to its button.
6. **The page stays still.** The arrow keys and Space do not scroll the page
   while the menu has them.
7. **A click outside closes it.**

**Table**

8. **Sorting as Python sorts.** One click sorts by a column, a second
   reverses, a third restores the original order. Numbers sort as numbers,
   and equal values keep their order, reversed too, as Python's stable sort
   does (`tests/python-semantics.mjs` checks `sorted` against CPython).
9. **Sorting moves rows, it does not rebuild them.** The page checks that a
   row's element after sorting is the same element as before.
10. **The sorted column is announced** (`aria-sort`).

**All of them**

11. **Apps that do not use them pay nothing.** The focus and key helpers
    are only shipped to apps that use them (a bundle test checks this).

## 5. Problems found along the way

- **`AsyncView` could not ask whether it had `on_retry`.** The compiler
  refused `... if on_retry else None`, because a callback could only be
  called or passed on. A callback prop alone in a condition is now allowed,
  true when the caller passed one, as in Python. Anywhere else it is still
  refused.
- **The Table's row key came from a prop.** `key=row[row_key]` reads
  `row_key`, and a list key may only read the row's item, so it stays stable.
  The `row_key` parameter was dropped: rows are now keyed by the row itself,
  so sorting (which reorders the same dicts) moves their elements, and a
  test checks it.
- **Focus did not come back after the close button.** The runtime gave
  focus back while the dialog was still on the page, and while an open modal
  is on the page everything else is inert and cannot take focus. Focus is
  now given back just after the dialog leaves. The first test closed the
  dialog the way Escape does (closing it first), so it did not see this. A
  check on the close-button route was added, and fails without the fix.
- **Headless Chrome drops dialog events.** Under the virtual time the test
  runner uses, Chrome 158 delivers a dialog's `close` event late or not at
  all, even on a bare page with no spidder in it. A late one closed the
  *next* dialog the test opened. The test now sends the event itself, which
  checks spidder's part (that `on_close` follows `close`); the browser's part
  is the browser's.
- **Every app shipped the Menu's key helper.** The runtime function was
  named `keys`, and the release build keeps a function when its name appears
  as a word in code it keeps, here `Object.keys`. Renamed to `widgetKeys`; a
  bundle test checks that an app without key handlers ships neither it nor
  the key list it uses, and fails under the old name.
- **The Menu's chevron covered its label.** It was laid over the button
  rather than placed in it. `Button` now takes `end_icon=`, which the Menu
  uses. A screenshot showed this; no test did.
- **The Menu's description promised the down arrow opens it.** Nothing
  did; Enter and Space do, because it is a real button. The description now
  says so.

## 6. How we know it works

- `tests/browser/library.html`: 73 checks per build, 43 of them new. A real
  app (`tests/fixtures/library.py`) with a Dialog, Menu, Table, Icon, a
  loading Button and an `AsyncView` with `on_retry`, driven with real clicks,
  key presses and focus, including where focus is after each step.
- Compiler tests for SVG elements (made in the SVG namespace, `class`
  written as an attribute), `modal=True` and its errors, which elements get
  the scroll-stopping key handler, `sorted` with `key=` and `reverse=` and
  its errors, and a callback in a condition.
- Six new `sorted` cases in the CPython oracle (`tools/python-oracle.py`),
  including mixed types (a `TypeError`, as in Python).
- Every earlier test still passes, in both builds.

Bugs introduced on purpose, one at a time, each of which a test had to
catch:

| Bug introduced on purpose | Caught by |
|---|---|
| Focus is given back before the dialog leaves | library page (2 checks) |
| A modal dialog is shown with `show()` instead of `showModal()` | library page |
| Arrow keys on the menu are not stopped from scrolling | library page |
| `sorted(..., reverse=True)` reverses a stable sort (equal values swap) | library page |
| The key helper is named `keys` again | bundle test |

The last row is worth a note: Python's `sorted(reverse=True)` keeps equal
values in their original order, which is *not* the same as sorting and then
reversing. The Table sorts people by age; two of the same age must not swap
places when the order is flipped.

## 7. Size

Apps that do not use `spidder.ui` are unchanged, to the byte. Apps that do
are larger, mostly because of the new look (icons in `Alert`, `Spinner` and
`Toast`, and longer class lists):

| Release bundle (gzipped) | Before | After |
|---|---|---|
| `examples/counter.py` | 1,573 B | 1,573 B |
| `examples/tasks.py` | 4,014 B | 4,014 B |
| `examples/cart.py` | 4,855 B | 4,855 B |
| `examples/team.py` (AsyncView, Badge, Button, Card) | 5,446 B | 7,296 B |
| `examples/gallery.py` (nine components) | 5,867 B | 8,590 B |
| `examples/projects.py` (Dialog, Menu, Table and more) | — | 10,292 B |

## 8. What this does not prove

**Icons are all-or-nothing.** The icon set is one dict, so an app using any
icon ships all 24 paths (about 600 B gzipped). Shipping only the icons used
would need the compiler to follow constant keys into a dict.

**The Menu is not a full ARIA menu.** The active item is shown, and the menu
has focus, but the active item is not announced to screen readers as it
moves (that needs `aria-activedescendant` and ids). There are no submenus,
no typing a letter to jump, and items cannot be disabled.

**The Table sorts by raw value.** A column of mixed numbers and text fails
to sort, with Python's `TypeError`, as `sorted` would in Python. There is no
custom cell rendering (a cell shows `str(value)`), no pagination and no
selection.

**Escape was not pressed by a real keyboard.** Headless Chrome's own Escape
handling could not be tested (see §5); the test sends the `close` event that
Escape causes.

The earlier gaps still stand (see [PHASE-9.md](PHASE-9.md) §8).

## 9. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Release 0.4.0 | Dialog, Menu, Table and the new look reach users. |
| 2 | A router | Apps with more than one page. |
| 3 | Custom table cells | A badge or a button in a row, not only text. |

## 10. Quick reference

```python
Dialog("Title", on_close=lambda: set_open(False), children=[...]) if open else None
Menu("Actions", [{"label": "Edit", "icon": "edit"}], on_select=lambda l: set_picked(l))
Table([{"key": "name", "label": "Name"}], rows, empty="Nothing yet")
Button("Save", icon="check", loading=saving, on_click=lambda: save(form))
sorted(rows, key=lambda r: r["age"], reverse=True)     # stable, as in Python
```

No new terms in this phase.
