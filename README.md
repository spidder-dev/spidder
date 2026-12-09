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

## Status

Pre-alpha. The compiler accepts a deliberately small subset: components,
`state`, nested elements, static `className` and attributes, text children,
`+` concatenation, f-strings, comparisons (including chains like
`0 < n < 10`), `not`, `and`/`or`, `is None`, conditional rendering, and `on_*`
handlers that call a setter.

Anything outside that subset is **rejected with a Python line number**, never
silently miscompiled:

```
error: `mising` is not defined in this component
  --> app.py:5:20
  |
5 |         h1("Hi " + mising),
  |                    ^
```

Not yet supported — the next milestones, roughly in order: keyed lists, props
and component composition, arithmetic beyond `+`, lifecycle hooks, a router,
and the WASM backend.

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

- [docs/PHASE-0.md](docs/PHASE-0.md) — what Phase 0 built and why, in depth.
  Start here if you are joining the project.
  Also as a PDF: [docs/PHASE-0.pdf](docs/PHASE-0.pdf) (17 pages, A4).
  Regenerate it with `./tools/build-pdf.sh` after editing the Markdown.

## Development

```sh
cargo test                                        # 29 compiler tests
./tests/run-browser.sh                            # 25 checks in headless Chrome
node tests/surgical-dom.mjs                       # 8 checks (after compiling counter)
cargo run --bin spidderc -- examples/toggle.py    # compile an example
python3 -m http.server -d dist                    # then open localhost:8000
```

The browser suite runs the real compiled output against Chrome's real DOM.

## License

MIT
