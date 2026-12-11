# Phase 9 — Computed Values

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-9`

This document continues [PHASE-8.md](PHASE-8.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§4 (what it
promises)** and **§8 (what this does not prove)**.

## 1. What Phase 9 set out to do

After Phase 8, the most common thing spidder still rejected was a plain
assignment in a component:

```python
total = sum([i["price"] * i["qty"] for i in items])     # rejected before
```

Almost every real component works something out from its state: a total, a
filtered list, whether a form is valid. Without assignments, the expression
had to be repeated everywhere it was shown, or moved into a helper.

Phase 9 makes such an assignment a **computed value**: a live value worked
out from the values above it, kept up to date with no dependency list.

## 2. The result

```python
TAX = 0.2

@component
def Cart():
    items, set_items = state([{"id": 1, "name": "Tea", "price": 4.5, "qty": 2}])
    count = sum([i["qty"] for i in items])
    total = sum([i["price"] * i["qty"] for i in items])
    tax = total * TAX
    return div(
        ul([li(f"{i['qty']} × {i['name']}", key=i["id"]) for i in items]),
        p(f"{count} items: {total:.2f} + {tax:.2f} tax = {total + tax:.2f}"),
        ...
    )
```

(`examples/cart.py`.) Each assignment becomes one line of JavaScript:

<!-- snippet file=dist/cart.js start="const count = __rt.computed" end="const tax = __rt.computed" -->
```javascript
const count = __rt.computed(() => __rt.pySum(items.get().map((i) => i["qty"])));
const total = __rt.computed(() => __rt.pySum(items.get().map((i) => __rt.pyMul(i["price"], i["qty"]))));
const tax = __rt.computed(() => __rt.pyMul(total.get(), TAX));
```
<!-- /snippet -->

`spidder explain` shows the chain from `items` to the page:

<!-- snippet explain=examples/cart.py -->
```text
cart.py

Cart (line 13)
  items  state, line 14
    → `count`, computed                        line 15
    → `total`, computed                        line 16
    → which rows the list in <ul> has          line 19
  count  computed, line 15
    → text in <p>                              line 20
  total  computed, line 16
    → `tax`, computed                          line 17
    → text in <p>                              line 20
  tax  computed, line 17
    → text in <p>                              line 20
  i  row item of the list in <ul>, line 19
    → text in <li>                             line 19  (in each row)

1 component · 5 live values · 8 wires
5 elements and 1 text node are built once and never written again.
When a value changes, only its wires are written. No component re-runs.
```
<!-- /snippet -->

## 3. What you write

- **Any expression**, assigned to one name: `total = ...`, or with a type
  hint, `total: float = ...`.
- **It can read** state, props, fetched data, other computed values above
  it, constants and helpers. As in Python, only names defined above it.
- **It can be used** anywhere a value can: text, classes and attributes,
  conditions, the source of a list, props passed to a child, and handlers
  (`on_click=lambda: set_note(f"total was {total}")` reads its current value).
- **In child components and list rows too:** `cost = item["price"] * item["qty"]`
  inside a row component is worked out per row, from its props.

What is rejected, with a line number:

| You write | Why | Message |
|---|---|---|
| `label = label.strip()` where `label` is a prop | a prop keeps its name | "give the computed value its own, e.g. `clean_label = label.strip()`" |
| `total = ...` twice, or reusing a state name | a value is set once | "`total` is already defined in this component" |
| `a, b = ...` or `a = b = ...` | one name per value | "to take values apart, index them: `first = parts[0]`" |
| reading a name defined below | Python's order | "`later` is not defined in this component" |

## 4. What it promises

These are the reasons a computed value is more than shorthand, and each is
checked by `tests/browser/computed.html`:

1. **Recalculated once per change.** When `items` changes, `total` runs
   once, however many places show it.
2. **Before anything that shows it.** A text showing both `count` and
   `total` is written **once** per change, with both new values, never once
   with a stale `total` and again with the new one. (The page counts writes
   with a `MutationObserver`.)
3. **An equal result writes nothing.** Renaming an item changes `items`
   but not `total`, so the text showing the total is not touched. This holds
   for lists and dicts too: a computed list that comes out equal is not
   written.
4. **An unrelated change costs nothing.** Changing a note does not
   recalculate the total.
5. **It stops with its component.** After unmounting, a change to its
   inputs recalculates nothing.

How 1 and 2 work: the runtime keeps a separate queue for computed values and
always empties it first. A computed value that changes queues what reads it,
which runs in the same pass. Before this phase, updates queued during a pass
waited for the next one; now everything settles in one pass.

## 5. Problems found along the way

- **`explain` called computed values "state".** The label is now
  "computed", and what a computed value reads shows a wire to it.
- **The first message for `label = label.strip()` was wrong.** It reused the
  state error, "`label` is both a prop and a state value". Computed values now
  have their own message, with the rename to make.
- **A weak test.** The first disposal check only showed the component had
  left the page, which proves nothing about its computed values. It now
  counts recalculations before and after unmounting.
- **Every app shipped computed values.** The release build finds what to
  include by the names a function mentions, and the scheduler's check of a
  queued item mentioned `.computed`, so `computed()` (and the `eq` and
  `every` it uses) were added to every app: the counter grew from 1,513 B
  to 1,909 B gzipped. The flag is now named `derived`, and a bundle test
  checks that an app without computed values does not ship them.
- **An untested promise.** Numbers that come out equal were already ignored
  by the existing equality check, so the new comparison for lists and dicts
  had no test that could fail. A computed list that comes out equal is now
  checked.

## 6. How we know it works

- `tests/browser/computed.html`: 27 checks per build. A cart with a chain
  of computed values, computed values in a conditional, a class, a filtered
  list, list rows and a handler. It also counts text writes after each
  click, and runs the runtime directly to count recalculations.
- Compiler tests for the generated code, kinds (a computed list's truthiness
  follows Python) and each error; an `explain` test for the chain; and a
  bundle test that an app without computed values does not ship them (§5).
- Every earlier test still passes, in both builds, including the seeded
  stress test of 5,200 list operations, which now runs on the new scheduler.

Bugs introduced on purpose, one at a time, each of which a test had to
catch:

| Bug introduced on purpose | Caught by |
|---|---|
| Ordinary effects run before computed values | computed page (a text is written twice) |
| A computed list that comes out equal is set anyway | computed page |
| Computed values are not stopped when their component leaves | computed page |
| Computed values are emitted as constants, never recalculated | compiler tests |
| A computed value may be defined twice | compiler tests |
| `explain` leaves out the wire to a computed value | explain test |

A seventh, "disposal leaves a computed value in the queue", changed
nothing, and that is correct: a disposed value is never run (the runtime
checks before running anything), so removing it from the queue only drops a
reference a moment earlier. The line is kept, to match the ordinary queue.

## 7. Size

A computed value costs one `__rt.computed(...)` line, and the `computed`
function is only shipped to apps that use it (a bundle test checks this).
The new scheduler loop adds about 60 bytes, gzipped, to every app:

| Release bundle (gzipped) | Before | After |
|---|---|---|
| `examples/counter.py` | 1,513 B | 1,573 B |
| `examples/tasks.py` | 3,953 B | 4,017 B |
| `examples/cart.py` (uses computed values) | — | 4,860 B |

## 8. What this does not prove

**Computed values are recalculated eagerly.** When `items` changes, `total`
is worked out even if nothing showing it is on the page at that moment (for
example, inside a hidden branch). It is cheap for the values components
compute, but a very expensive computation would be better as a helper called
only where needed.

**No unpacking.** `first, last = name.split()` is rejected; index instead.

**Assignments still cannot build views.** `header = h1("Title")` is
rejected; a part of a view is a component.

The earlier gaps still stand (see [PHASE-8.md](PHASE-8.md) §9): whole-valued
floats display as integers, and no speed comparison against React has been
run.

## 9. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Release 0.3.0 | Sending data, everyday Python and computed values reach users. |
| 2 | More of the library: dialog, menu, table | The components people look for next. |
| 3 | A router | Apps with more than one page. |

## 10. Quick reference

```python
count = len(items)                                   # a computed value
total: float = sum([i["price"] for i in items])      # with a type hint
visible = [t for t in todos if query in t["text"]]   # a computed list
is_valid = len(name.strip()) > 0 and "@" in email    # for a disabled button
```

New term in this phase: **computed value** (see [CONCEPTS.md](CONCEPTS.md)).
