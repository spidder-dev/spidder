# Phase 8 — Python That Just Works

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-8`

This document continues [PHASE-7.md](PHASE-7.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§4 (how we
know it is Python)** and **§6 (numbers: the one difference)**.

## 1. What Phase 8 set out to do

By Phase 7 spidder could build real apps, but the Python inside a component
was a small subset. Everyday code was rejected: `count - 1`, `price * qty`,
`for i, todo in enumerate(todos)`, `name.strip()`, `items[1:]`,
`f"{price:.2f}"`, and any constant or helper function at the top of a file.
Each rejection makes spidder feel like "not really Python".

Phase 8 makes that code compile, and holds it to one rule: **it behaves
exactly as CPython does**, errors included. `-7 // 2` is `-4`, `round(2.5)`
is `2`, `"ab" * 3` is `"ababab"`, and `1 / 0` raises `ZeroDivisionError`.

## 2. The result

```python
from spidder import component, state, div, p, ul, li
from lib.money import money            # a helper from another file

TAX = 0.2                              # a constant


def initials(name):                    # a helper function
    words = name.split()
    return "".join([word[0].upper() for word in words])


@component
def Invoice():
    name, set_name = state("ada lovelace")
    items, set_items = state([{"name": "Tea", "price": 4.5, "qty": 2}])
    return div(
        p(f"Invoice for {initials(name)}"),
        ul([li(f"{i}. {item['name']:<10} {item['qty']} × {money(item['price'])}", key=item["name"])
            for i, item in enumerate(items, 1)]),
        p(f"Total with tax: {money(sum([x['price'] * x['qty'] for x in items]) * (1 + TAX))}"),
    )
```

Every line here was rejected before this phase. (A component body still
cannot assign plain variables, so the total is written inline; see §9.)

## 3. What now works

| Kind | Now supported |
|---|---|
| Arithmetic | `-` `*` `/` `//` `%` `**`, unary `-` and `+`; `*` repeats strings and lists |
| Builtins | `range` `enumerate` `zip` `min` `max` `sum` `abs` `round` `str` `int` `float` `bool` `any` `all` (plus `len` `list` `reversed` `sorted` from before) |
| String methods | `upper` `lower` `strip` `lstrip` `rstrip` `capitalize` `title` `split` `join` `replace` `startswith` `endswith` `find` `zfill` `isdigit` |
| Dict methods | `get` `keys` `values` `items` |
| Indexing | slices `xs[1:3]`, `s[::-1]`; positions and keys known only at run time, `xs[i]`, `d[key]` |
| Loops | unpacking: `for i, todo in enumerate(todos)`, `for k, v in d.items()`, `for a, b in zip(xs, ys)` |
| f-strings | format specs `{x:.2f}` `{n:05d}` `{x:,}` `{s:>10}` `{x:.1%}` `{x:.3e}`, and `{x!r}` |
| Top of a file | constants (`TAX = 0.2`), helper functions, both importable from other files |

Anything else is still rejected with a line number. An unknown method
names what is supported:

```
error: `.casefold()` is not supported. Supported methods: upper, lower, strip, …
```

## 4. How we know it is Python

Every new operation is carried out by a small runtime function written to
match CPython: `pyFloordiv` for `//`, `pyRound` for `round`, `pyFormat` for
format specs, and so on. "Match CPython" is checked against CPython itself,
not against what we believe Python does:

- **`tools/python-oracle.py`** asks CPython for the answer to 181 cases:
  every operator, builtin and method, with the awkward inputs (negative
  numbers, ties, empty lists, out-of-range slices, wrong types) and
  42 format specs. The answer is either the value or the name of the
  exception raised. The answers are saved in
  `tests/fixtures/data/python-oracle.json`.
- **`tests/python-semantics.mjs`** calls each runtime function with the
  same arguments and requires the same answer. It runs on the runtime
  source *and* the minified release runtime, so minifying cannot change an
  answer: **362 of 362 match CPython 3.14.**
- **`tests/fixtures/python.py`** is a component using all of the above,
  including constants, helpers and a helper imported from another file. The
  oracle runs that same file in CPython: it evaluates each line's
  expression with the component's state, and each button's lambda. The
  browser page `tests/browser/python.html` then compiles the file, clicks
  the same buttons, and compares all 18 lines with CPython after every
  click: 108 checks per build.

Three details that differ between JavaScript and Python, each now handled:

| Python | Plain JavaScript would give | spidder |
|---|---|---|
| `-7 // 2` is `-4` | `Math.trunc` gives `-3` | `-4` |
| `-7 % 3` is `2` | `-1` | `2` |
| `round(0.125, 2)` is `0.12` (ties go to the even digit) | `toFixed` gives `0.13` | `0.12` |
| `f"{0.125:.2f}"` is `'0.12'` | `'0.13'` | `'0.12'` |
| `"a b ".split()` is `['a', 'b']` | `split(" ")` gives `['a', 'b', '']` | `['a', 'b']` |
| `1 / 0` raises `ZeroDivisionError` | `Infinity` | raises `ZeroDivisionError` |

## 5. Constants and helper functions

A constant at the top of a file becomes a JavaScript `const`. A plain
`def` (one without `@component`) becomes a JavaScript function. Its body
can hold assignments and must end in `return`; to choose a value, use
`a if test else b`.

*Since [Phase 12](PHASE-12.md), a helper's body is plain Python: `if`,
loops, `try` and changes to its own lists and dicts, with every local
declared at its top. The listing below is today's output.*

<!-- snippet file=dist/parts/fmt.js start="export const SEP" end="^}$" -->
```javascript
export const SEP = " · ";

export function money(amount, places = 2) {
  let rounded;
  rounded = __rt.pyRound(amount, places);
  return ("$" + __rt.str((__rt.pyFormat(rounded, ",.2f", false))));
}
```
<!-- /snippet -->

- **Calls are checked like component calls.** Keyword arguments are put in
  place at compile time, and a missing, extra, unknown or repeated argument
  is a compile error with a line number:

  ```
  error: `money()` takes 2 positional arguments but 3 were given
  ```

- **Live values flow through helpers.** `p(money(price))` updates when
  `price` changes. A helper cannot read state itself, so what it depends on
  is exactly its arguments, and `spidder explain` shows the wire from
  `price` to that `<p>`.
- **They cross files.** `from lib.money import money, TAX` works like a
  component import. A file may hold only helpers and constants; the file you
  compile still needs a component to mount. A release bundle ships a helper
  file when something it ships imports from it.
- **Python's rules on order hold.** A constant can only use what is defined
  above it (`A = B` before `B = 1` is an error), while a helper's body can
  call helpers defined anywhere in the file, since it runs later.
- **Names that are taken stay taken.** A helper cannot be called `span` or
  `max`; inside a component, a prop or a state value with the same name as a
  constant shadows it, as a local name would in Python.

## 6. Numbers: the one difference

JavaScript has a single number type, so spidder cannot tell `4.0` from `4`.
The value is always right; only the **display** of a whole-valued float
differs:

| Python | spidder |
|---|---|
| `str(8 / 2)` → `'4.0'` | `'4'` |
| `str(float("2"))` → `'2.0'` | `'2'` |
| `f"{100.0:.3}"` → `'1e+02'` | `'100'` |

Everywhere else, including every case in §4's oracle except the last line
above, the answers agree. When the decimal point matters, format it: `f"{x:.1f}"` gives
`'4.0'` in both. Integers beyond 2^53 lose precision, as in any JavaScript.

## 7. Problems found along the way

- **The error message still listed four builtins.** After `range`, `min`
  and the rest were added, an unsupported call still said "Supported
  builtins: len, list, reversed, sorted". A test written for this phase
  caught it.
- **Two old tests asserted limitations this phase removes** (slices and
  `max` were rejected). They now test the new behaviour instead.
- **A helper named `label` was reported as "a component cannot be named
  `label`"**: right to reject, since `label` is an HTML element, but wrong
  about what was being named. Helpers and constants now have their own
  message.
- **"No component in this file" moved.** A file of helpers only is now
  valid, because other files import from it. The error is kept for the file
  you compile, which needs something to mount.
- **Phase 3's doc quoted an error that changed** ("has no component" is now
  "defines no", since an import can be a helper). The snippet check caught
  it, and the quote was refreshed from the compiler.
- **Formatted text was wrapped in `str()` twice.** `f"{x:.2f}"` produced
  `__rt.str(__rt.pyFormat(...))`. Parts that are already text are no longer
  wrapped.

## 8. How we know it works

- The CPython oracle and the browser page described in §4.
- Compiler tests for the generated code of each new form and for every new
  error message, and project tests for helpers and constants across files
  and in a release bundle.
- Every earlier test still passes, in both builds.

Bugs introduced on purpose, one at a time, each of which a test had to
catch:

| Bug introduced on purpose | Caught by |
|---|---|
| `//` truncates toward zero (`-7 // 2` gives `-3`) | CPython check |
| `%` takes the dividend's sign | CPython check |
| Ties round up instead of to the even digit | CPython check |
| Slices with a negative step stop one item early | CPython check |
| `split()` keeps leading whitespace | CPython check |
| The `0` in `{n:05d}` is ignored | CPython check |
| A negative index is not counted from the end | CPython check |
| `round(x, -2)` uses the wrong scale | CPython check |
| `for i, t in ...` does not unpack | compiler tests |
| Keyword arguments to a helper land in the wrong place | compiler tests |
| A release bundle leaves out a file of helpers | project tests |
| A name assigned twice in a helper is declared twice | compiler tests (see below) |

The last one was **missed** at first: no helper in any test assigned a name
twice, and in JavaScript declaring it twice is a syntax error. A compiler
test now checks it, and the browser fixture has a helper that reassigns a
name and a parameter. With those, all 12 are caught.

## 9. What this does not prove

**Assignments inside a component are still not supported.** A component
body holds `state`, `fetch`, the lifetime functions and its `return`;
`total = price * qty` there is rejected. Put the expression inline, or in a
helper: `subtotal(items)`.

**Helpers are expressions with names.** No `if` statements, loops, `try`
or nested functions in a helper; use conditional expressions and
comprehensions.

**Not every builtin and method.** The common ones are in §3; others
(`map`, `filter`, `isinstance`, `str.format`, `%`-formatting, sets, tuples
as a separate type) are rejected with a clear message. Format specs cover
fill, alignment, sign, width, `,`, precision and the types `d f e % s`;
`x`, `b`, `g` and nested specs are not supported.

**Whole-valued floats display as integers** (§6).

**`d["missing"]` with a literal key still gives `None`** instead of raising
`KeyError`, as before. A key known only at run time (`d[key]`) raises, as
Python does.

The earlier gaps still stand: the dev server needs a connection for
Tailwind, and no speed comparison against React has been run.

## 10. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Release 0.3.0 | Sending data (Phase 7) and everyday Python (this phase) reach users. |
| 2 | More of the library: dialog, menu, table | The components people look for next. |
| 3 | Values computed in a component body | `total = price * qty`, the most common thing still rejected. |
| 4 | A router | Apps with more than one page. |

## 11. Quick reference

```python
f"{n - 1} {price * qty} {total / n} {i // 2} {i % 2} {x ** 2} {-n}"
f"{price:,.2f} {n:05d} {name:>10} {ratio:.1%} {value!r}"
range(5)  enumerate(xs, 1)  zip(a, b)  min(xs)  max(a, b)  sum(xs)
round(x, 2)  abs(x)  int("42")  float("2.5")  str(n)  any(xs)  all(xs)
name.strip().title()  ", ".join(tags)  text.split(",")  d.get("k", 0)
xs[1:]  s[::-1]  xs[i]  d[key]
[f"{i}. {t}" for i, t in enumerate(todos, 1)]
[f"{k}={v}" for k, v in scores.items()]
```

```python
TAX = 0.2                               # constants and helpers at the top
def money(amount, places=2):
    rounded = round(amount, places)
    return "$" + f"{rounded:,.2f}"

from lib.money import money, TAX        # and from other files
```

```sh
python3 tools/python-oracle.py          # refresh CPython's answers
node tests/python-semantics.mjs         # check the runtime against them
```
