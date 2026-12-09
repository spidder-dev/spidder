# spidder

Build web UIs in pure Python. Compiled ahead of time to surgical DOM updates — no virtual DOM, no Python interpreter in the browser.

```python
from spidder import component, state, div, h1, button


@component
def Counter():
    count, set_count = state(0)

    return div(
        className="flex flex-col items-center gap-4",
        children=[
            h1("Clicks: " + count, className="text-4xl font-bold"),
            button(
                "Increment",
                className="rounded bg-blue-600 px-4 py-2 text-white",
                on_click=lambda: set_count(count + 1),
            ),
        ],
    )
```

```sh
spidderc examples/counter.py --out-dir dist
```

## How it works

```
your.py
  → ruff_python_parser      parse Python          (off the shelf)
  → analyse                 ComponentIR           ← the hard part
  → codegen                 JavaScript (V1)
                            WebAssembly (V2)
```

The compiler works out at build time which DOM node each value feeds. When a
value changes, exactly that node is written. The component body runs **once**,
at construction — it is never re-run, so nothing is diffed and no virtual tree
exists. This is the Solid.js / Leptos model, reached from Python.

Compare the generated output for the counter above: the `<h1>` text gets its own
text node and its own effect, while the static `"Increment"` label gets neither.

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

A statement-level `if` is rejected, because a component body runs only once:

```
error: statement not supported in a component body: an `if` statement. A component
body runs once, so branch in the view instead: `p("Open") if is_open else p("Closed")`
  --> panel.py:4:5
```

## Lists

A list comprehension renders a list. `key=` on the row element gives each row
a stable identity; without it, rows are keyed by the item itself.

```python
ul([li(todo["text"], key=todo["id"]) for todo in todos])
ul([li(t["text"], key=t["id"]) for t in todos if not t["done"]])   # filtered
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

## Status

Pre-alpha. The compiler accepts a deliberately small subset: components,
`state`, nested elements, static `className` and attributes, text children,
f-strings, `+` (strings, numbers and lists), comparisons including chains and
`in`, `not`/`and`/`or`, conditional expressions, list and dict literals
(including `{**d}`), literal indexing (`d["k"]`, `xs[-1]`), list
comprehensions with `if` filters, `len`/`list`/`reversed`/`sorted`,
conditional rendering, keyed lists, and `on_*` handlers that call a setter.

Anything outside that subset is **rejected with a Python line number**, never
silently miscompiled:

```
error: `mising` is not defined in this component
  --> app.py:5:20
  |
5 |         h1("Hi " + mising),
  |                    ^
```

Not yet supported — the next milestones, roughly in order: props and
component composition, dynamic `className`, arithmetic beyond `+`, `enumerate`,
lifecycle hooks, a router, and the WASM backend.

Known gaps worth knowing about:

- **Bundle size.** Every app ships the whole runtime unminified: about 5 KB
  gzipped today (about 2.6 KB without comments). The compiler should import
  only what an app uses, and the build should minify.
- **`+` on two values of unknown type** (e.g. `a["tags"] + b["tags"]`) uses
  JavaScript's `+`, which is wrong if both are lists. Literals and `state([])`
  values are handled.
- **Floats display as JavaScript prints them**: `1.0` shows as `1`.
- **Missing dict keys** give `None` rather than raising `KeyError`.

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

- [docs/PHASE-0.md](docs/PHASE-0.md) — the compiler spike: what was built, how
  each stage works, and what it does not prove. Start here.
- [docs/PHASE-1.md](docs/PHASE-1.md) — conditional rendering and keyed lists:
  the ownership model, the list-update algorithm, Python semantics, and how the
  tests were checked by breaking the code on purpose.

Both are also PDFs in `docs/`. Code listings in the docs are quoted from real
compiler output, and `./tools/build-pdf.sh` refuses to build if they are out
of date. To refresh them after a change:

```sh
python3 tools/sync-doc-snippets.py docs/PHASE-1.md   # refresh quoted code
./tools/build-pdf.sh                                 # rebuild the PDFs
```

## Development

```sh
cargo test                                        # 48 compiler tests
./tests/run-browser.sh                            # 56 checks in headless Chrome
node tests/surgical-dom.mjs                       # 8 checks (after compiling counter)
cargo run --bin spidderc -- examples/toggle.py    # compile an example
python3 -m http.server -d dist                    # then open localhost:8000
```

The browser suite runs the real compiled output against Chrome's real DOM,
including a seeded stress test of 5,200 random list operations that checks
order, row identity, row content and disposal after every step.

## License

MIT
