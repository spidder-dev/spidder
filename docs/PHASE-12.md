# Phase 12 — Helpers That Are Plain Python

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `helper-statements`

This document continues [PHASE-11.md](PHASE-11.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§4 (what it
promises)** and **§8 (what this does not prove)**.

## 1. What Phase 12 set out to do

Until now a helper function held assignments and one final `return`. No
`if`, no loop, no `try`. Every real app has logic that needs them: totals
that skip cancelled orders, validation that rejects bad input, counting
words. That limit was the first wall someone writing a real app would hit,
so it is the first item of the road to a production-ready spidder.

Phase 12 makes a helper's body plain Python: branches, loops, errors, and
lists and dicts it builds up itself.

## 2. The result

<!-- snippet file=tests/fixtures/parts/logic.py start="def summary(orders):" end="^    return " -->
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
<!-- /snippet -->

compiles to

<!-- snippet file=dist/parts/logic.js start="export function summary(orders) {" end="^}$" -->
```javascript
export function summary(orders) {
  let counts, total, order;
  counts = ({});
  total = 0;
  for (order of __rt.list(orders)) {
    if ((order["status"] === "cancelled")) {
      continue;
    }
    __rt.pySetAt(counts, order["status"], (__rt.pyGet(counts, order["status"], 0) + 1));
    try {
      total = (total + __rt.pyFloat(order["amount"]));
    } catch (__e1) {
      if (__rt.pyCatches(__e1, ["ValueError"])) {
      } else {
        throw __e1;
      }
    }
  }
  return ({"counts": counts, "total": total});
}
```
<!-- /snippet -->

and gives CPython's answer: `{"counts": {"paid": 2, "new": 1}, "total": 12.5}`
for the same four orders.

## 3. What you write

| Python | Notes |
|---|---|
| `if` / `elif` / `else` | Python's truthiness: an empty list is false |
| `for x in items:`, `for i, x in enumerate(items):` | over lists, strings, dicts (their keys), `range`, `zip`, `.items()` |
| `while test:` | |
| `break`, `continue`, `pass` | |
| `return value`, several of them | falling off the end returns `None` |
| `x += 1`, and `-= *= /= //= %= **=` | |
| `a, b = b, a + b`, `first, second = pair` | the wrong number of values raises `ValueError` |
| `try` / `except` / `finally` | `except (KeyError, ValueError) as e`, bare `except:` |
| `raise ValueError("...")`, bare `raise` in `except` | |
| `rows.append(x)`, `extend`, `insert`, `pop`, `remove`, `clear` | on a list the helper made |
| `d.update(other)`, `d.pop(key)`, `d.clear()` | on a dict the helper made |
| `xs[i] = v`, `d[key] = v`, `counts[k] += 1`, `del d[key]` | on a list or dict the helper made |

The errors `raise` and `except` can name: `Exception`, `ArithmeticError`,
`LookupError`, `ValueError`, `TypeError`, `KeyError`, `IndexError`,
`ZeroDivisionError`, `OverflowError`, `RuntimeError`, `NotImplementedError`,
`NameError` and `UnboundLocalError`.

Still rejected, each with a message that says what to do instead: nested
functions, classes, `with`, `match`, `assert`, `global`, `else` on a loop or
a `try`, and a line that computes a value and drops it.

## 4. What it promises

**A helper's locals are Python's locals.** A name assigned anywhere in a
function is local to all of it. Reading one before it is set raises
`UnboundLocalError`, as Python does, even when a constant of the same name
exists at the top of the file. The compiler follows which names are
certainly set at each line (through both branches of an `if`, around loops
that may run no times, into `except` blocks), and checks at run time only
the reads that might come first. `return y` after `if x: y = 1` is guarded;
after `if x: y = 1 else: y = 2` it is not.

**A helper changes only what it made.** A list or dict counts as made by
the helper if every assignment to its name makes a new one: `[]`, `{}`, a
comprehension, `list(...)`, `sorted(...)`, `{**d}`. A parameter, or another
name for one, belongs to the caller. Python would change the caller's value
too, and in spidder that value may be a component's live value, which only
its setter may change. So it is a compile error:

<!-- snippet compile=tests/fixtures/errors/change_outside.py -->
```text
error: `items.append()` changes `items`, which this function did not make: Python would change the caller's value too, and spidder never changes a live value in place. Change a copy: `mine = list(items)`
  --> change_outside.py:5:5
  |
5 |     items.append(sum(items))
  |     ^
```
<!-- /snippet -->

**Errors are Python's errors.** The runtime raises errors named as Python
names them, and `except` matches by name and by family: `except LookupError`
catches a `KeyError`, `except ArithmeticError` a `ZeroDivisionError`. Each
change raises what Python's raises: `pop` from an empty list is an
`IndexError`, `remove` of a missing item a `ValueError`, `counts[k] += 1`
on a missing key a `KeyError`.

## 5. Problems found along the way

**`+` on two values of unknown kind was JavaScript's `+`.** The compiler
picks what `+` means from what it knows of each side. When it knew neither,
as with a helper's parameters, it wrote JavaScript's `+`, so two lists
became a string: `[1] + [2, 3]` gave `"12,3"`. Loops make that case
common, so it is fixed here: with neither side known, `+` is the runtime's
`pyAdd`, which adds numbers, joins strings and lists, and raises
`TypeError` otherwise. `count + 1` and `"Hi " + name` still compile to `+`.

**`counts["k"] += 1` on a missing key gave 1.** A literal key read gives
`None` when the key is missing (a known difference, §8), and `None + 1` in
JavaScript is 1. A `+=` on an item now reads it the strict way, which
raises `KeyError` as Python does.

**`"caught " + e` works in spidder but not in Python.** `e` holds the
error's message, so joining it to a string works; in Python `e` is an
exception object and that line raises `TypeError`. Code written for Python
uses `str(e)` or `f"{e}"`, which give the same in both.

## 6. How we know it works

- **106 helper calls against CPython.** `tests/fixtures/parts/logic.py`
  holds 51 helpers using every statement above. `tools/helpers-oracle.py`
  runs 106 calls of them in CPython and records each value, or the name of
  the error raised. `tests/helpers.mjs` runs the same calls on what spidder
  compiled, on the runtime source and on the minified release runtime: 212
  of 212 agree.
- **The check can fail.** Breaking two things in the compiled output (the
  `UnboundLocalError` guard, and `pyAdd`) made 6 calls fail, each with the
  difference spelled out.
- **A release build keeps what it needs.** `tests/browser/logic.html` shows
  four helpers' results in Chrome, from the development build and from the
  release bundle, which keeps only the runtime the app uses.
- **Every earlier test still passes.** The 21 browser pages in both builds,
  the 434 Python semantics answers, the DOM-write counts, and the Rust tests,
  with 5 new ones for statements and their errors.

## 7. Size

A helper compiles to about the JavaScript you would write by hand. Apps
that use none of the new statements are unchanged, except where `+` joins
two values of unknown kind: of the 56 Learn and practice demos on
spidder.in, two (`invoice` and the practice `board`) now ship `pyAdd`,
about 0.27 KB gzipped measured alone.

## 8. What this does not prove

**`e` is the message, not an exception object.** `str(e)` and `f"{e}"`
give Python's text, but `e.args` and `type(e)` are not supported.

**`xs += more` on a list makes a new list.** For a list the helper made,
this is invisible. For a list it was given, Python changes the caller's
list in place; spidder makes a new one and leaves the caller's alone.

**Dict keys are strings.** `d[1] = "a"` then `d["1"]` finds it in spidder,
not in Python; and a dict whose keys look like numbers lists those keys
first. This was true before, and now applies to dicts a helper builds.

**A literal key that is missing still reads as `None`.** `d["missing"]`
gives `None` instead of raising `KeyError`; `d[key]` raises, as before.

**Comparing values of different kinds does not raise.** `1 < "a"` raises
`TypeError` in Python; spidder compares them as JavaScript does.

**No tuples, sets, classes or generators yet.** They are the next items
on the road.

**Speed was not measured.** A helper is a plain JavaScript function, and
reads that might come before a value are checked with one call each.

## 9. Next

| # | Milestone | Why |
|---|---|---|
| 1 | State shared across components | A logged-in user, a cart, a theme, without passing props through every layer. |
| 2 | Calling JavaScript | A way forward when spidder lacks something: charts, maps, payments. |
| 3 | Tuples, sets, `@dataclass` records, `map`, `filter`, `isinstance` | Python written the way Python programmers write it. |
| 4 | Source maps | An error in a running app points at the Python line. |
| 5 | Tailwind without a connection | `spidder dev` works offline. |

## 10. Quick reference

```python
def parse(text):
    try:
        n = int(text)
    except ValueError as e:
        return f"not a number: {e}"
    if n < 0:
        raise ValueError("negative")
    return n

def tally(words):
    counts = {}                      # made here, so it can change
    for word in words:
        if word in counts:
            counts[word] += 1
        else:
            counts[word] = 1
    return counts
```

New terms: **made here** (a list or dict every assignment of which builds a
new one, so the helper may change it in place), **certainly set** (a local
assigned on every path to a line, so reading it there needs no check).
