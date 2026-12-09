# Phase 0 — What We Built, and Why It Was Built This Way

**Status:** complete · **Repo:** `TheCodeHeist-Coder/spidder` (private) · **Commit:** `77abb97`

This document is for a co-founder joining now. It assumes you know Python well
and have never written Rust. It explains what exists, how to run it, how each
piece works, what we deliberately left out, and what we learned that changes
the plan.

If you read only two sections, read **§2 (the result)** and **§8 (what this does
not prove)**.

---

## 1. What Phase 0 was supposed to answer

Our own technical proposal flagged one risk above all others:

> Stages 2–4 — type analysis, the reactivity graph, and WASM codegen with good
> errors and source maps — are a multi-year effort. A production-grade compiler
> is the real cost of this path.

And it proposed the correct response:

> Prove the riskiest 200 lines first: transpile one component with one reactive
> value and one event handler to working surgical-DOM output. If that feels
> right, expand. That single spike de-risks the whole compiler bet in a week
> instead of a year.

Phase 0 is that spike. It had exactly one job: **find out whether the
architecture on paper actually works when built.**

The specific question was not "can Python be parsed" (that is solved by other
people's code). It was: **can a compiler statically determine which DOM node
each reactive value controls, and emit code that updates only that node?**

That mechanism — the compile-time dependency graph — is the entire company. If
it does not work, nothing else matters. If it does, everything else is
engineering.

---

## 2. The result

It works, and it is measured rather than asserted.

```
$ spidderc examples/counter.py --out-dir dist
compiled examples/counter.py -> dist/counter.js

$ node tests/surgical-dom.mjs
PASS  initial text is "Clicks: 0"
PASS  after 1 click text is "Clicks: 1"
PASS  exactly 1 text write per click
PASS  no elements re-created on update
PASS  after 51 clicks text is "Clicks: 51"
PASS  still zero element re-creation after 51 updates
PASS  equal value does not re-run effect
PASS  unrelated signal does not fire effect
```

Those last four lines are the ones that matter:

| Measurement | Result | Why it matters |
|---|---|---|
| DOM writes per update | exactly **1** | The update is surgical. React would re-run the component and diff a tree. |
| Elements re-created over 51 updates | **0** | The component body truly runs once. Nothing is rebuilt. |
| Effect runs when set to an equal value | **0** | No wasted work on no-op changes. |
| Effect runs when an unrelated signal changes | **0** | The dependency graph is precise, not broad. |

Supporting numbers, all measured on this machine:

- **Output size:** 1,275 bytes gzipped for the counter app *including* the
  entire reactivity runtime (990 B module + 1,861 B runtime, uncompressed).
- **Compile time:** ~3 ms per component (unoptimised debug build).
- **Browser-shipped dependencies:** zero. `runtime.js` imports nothing.
- **Test suite:** 15 compiler tests + 8 behavioural checks, all passing,
  clippy clean.

---

## 3. Run it yourself in two minutes

Requires Rust (any version ≥ 1.98) and Node. Nothing else.

```sh
git clone git@github.com:TheCodeHeist-Coder/spidder.git
cd spidder

cargo test                                        # 15 tests
cargo run --bin spidderc -- examples/counter.py   # compile
node tests/surgical-dom.mjs                       # 8 behavioural checks

python3 -m http.server -d dist                    # open localhost:8000
```

The last command shows the compiled counter running in a real browser.

---

## 4. The one idea the whole product rests on

This section is the conceptual core. Everything else is detail.

### What React does

```
you click
  → React re-runs your component function
  → builds a new tree of plain JS objects (the "virtual DOM")
  → compares it against the previous tree ("diffing")
  → works out the minimal set of real changes
  → applies them
```

The cost scales with **the size of your UI**, not with how much changed. Change
one number in a 1,000-row table and React re-runs the component and diffs
~1,000 rows to discover that one cell moved. `React.memo`, `useMemo` and
`useCallback` exist to manually suppress work this model creates by default.

### What we do

```
at build time (once, on our machine):
  → work out that this <h1>'s text depends on `count`
  → generate code that subscribes exactly that text node to `count`

at run time (in the browser):
  you click
    → `count` notifies its subscribers (a list of one)
    → that one text node is rewritten
    → done
```

The cost scales with **what actually changed**. There is no tree to rebuild and
nothing to compare.

### Why this is credible rather than wishful

We did not invent this. **Solid.js** does it in plain JavaScript and
consistently ranks among the fastest frameworks in the standard
`js-framework-benchmark`, beating React on update-heavy work. **Leptos** does
it in Rust compiled to WebAssembly. The model is shipped, benchmarked and
adopted.

Our contribution is not the rendering model. It is **reaching that model from
Python**. Phase 0 proves we can.

### The honest version of "faster than React"

Say this, and nothing stronger:

> Surgical, fine-grained updates — no virtual DOM. Faster than React by
> design, on par with the fastest frameworks, with native-speed compiled logic
> underneath.

Three claims to **never** make, because an experienced engineer will dismantle
them and we lose the room:

| Claim | Why it is wrong |
|---|---|
| "Faster because WASM is fast" | UI speed is bound by the DOM, which is reached through a JavaScript glue layer either way. WASM does not make DOM writes faster. |
| "2–4× faster than React on real apps" | That is microbenchmark territory. Real apps vary enormously. |
| "No JavaScript ships" | A thin auto-generated glue layer does ship. The promise is "no JavaScript *you* write." |

The win is **architectural** — skipping the diff. Solid proves that in plain
JavaScript with no WASM at all. WASM's real benefit is near-native speed for
compute *between* DOM updates.

---

## 5. How the code is organised

```
spidder/
├── crates/spidder-compiler/        the compiler (Rust)
│   ├── src/ir.rs            111    ComponentIR — the data structures
│   ├── src/analyse.rs       376    Python AST → ComponentIR   ← the moat
│   ├── src/codegen.rs       193    ComponentIR → JavaScript
│   ├── src/error.rs         100    errors with Python line numbers
│   ├── src/lib.rs            38    public API
│   ├── src/runtime.js        71    signals & effects (ships to browser)
│   ├── src/bin/spidderc.rs   67    the CLI
│   └── tests/compile.rs     167    15 tests
├── python/spidder/                 what developers import
│   ├── __init__.py           90
│   ├── reactive.py           37    @component, state()
│   └── elements.py           91    div, h1, button, …
├── examples/counter.py             the reference component
├── tests/surgical-dom.mjs    71    8 behavioural checks
└── pyproject.toml                  maturin packaging
```

**1,412 lines total** (1,194 compiler and tests, 218 Python package). That
number is the point: the spike was cheap. We
answered the central technical question for roughly a day of work instead of
committing a year to a compiler and discovering the answer late.

### The pipeline

```
   your.py
     │
     ▼
┌─────────────────────┐
│ ruff_python_parser  │  OFF THE SHELF — Astral's Python parser
└─────────────────────┘  handles all of Python 3.12 correctly
     │  AST
     ▼
┌─────────────────────┐
│ analyse.rs          │  WE BUILD — this is the valuable part
└─────────────────────┘  finds components, signals, and which node
     │  ComponentIR     each value feeds
     ▼
┌─────────────────────┐
│ codegen.rs          │  WE BUILD — swappable
└─────────────────────┘  JavaScript today, WebAssembly later
     │
     ▼
   dist/counter.js  +  runtime.js
```

**The critical design decision is the split between `analyse` and `codegen`.**
They share only `ComponentIR`. Moving from JavaScript output to WebAssembly
output replaces `codegen.rs` and touches nothing else. We can change our mind
about the hardest, most expensive part of the plan without rewriting the part
that holds the value.

---

## 6. Walking through it with real code

### The input

```python
from spidder import component, state, div, h1, button

@component
def Counter():
    count, set_count = state(0)

    return div(
        className="min-h-screen flex flex-col items-center justify-center gap-4 bg-slate-50",
        children=[
            h1("Clicks: " + count, className="text-4xl font-bold text-slate-800"),
            button(
                "Increment",
                className="rounded bg-blue-600 px-4 py-2 font-semibold text-white hover:bg-blue-700",
                on_click=lambda: set_count(count + 1),
            ),
        ],
    )
```

This is ordinary Python. It imports, it type-checks, your editor autocompletes
it. It is never *executed*, though — see §6.4.

### 6.1 Stage 1 — parsing (someone else's problem, solved)

We call `ruff_python_parser`, the parser behind Ruff, maintained by Astral. It
correctly handles decorators, f-strings, closures, comprehensions, async — all
of Python 3.12 — and is tested against millions of lines of real code.

Writing this ourselves would have cost 12–18 months for a worse result. We call
one function. **This is 5% of a compiler's work and 0% of our effort.**

### 6.2 Stage 2 — analysis (`analyse.rs`, the moat)

This walks the syntax tree and builds our own representation. Three jobs:

**(a) Find components.** Look for functions decorated with `@component`.

**(b) Find reactive values.** `count, set_count = state(0)` is recognised and
recorded as a signal with a name, a setter and an initial value.

**(c) Determine the dependency graph.** This is the valuable step. For every
expression in the view, work out which signals it reads:

```rust
// ir.rs — the dependency rule, in full
pub fn dependencies(&self) -> Vec<String> { … }   // signals this expr reads
pub fn is_dynamic(&self) -> bool {                // does it change over time?
    !self.dependencies().is_empty()
}
```

Applied to the counter:

| Expression | Reads | Verdict |
|---|---|---|
| `"Clicks: " + count` | `count` | **dynamic** → gets an effect |
| `"Increment"` | nothing | **static** → written once, no effect |
| `className="flex …"` | nothing | **static** → written once |

That table is the whole mechanism. Everything surgical follows from correctly
sorting expressions into "can change" and "cannot change."

### 6.3 Stage 3 — code generation (`codegen.rs`)

Here is the actual generated output at the Phase 0 commit, unedited:

> **Note (Phase 1):** the output has since changed in two small ways. The
> runtime is now imported as a namespace (`__rt.effect(...)`), so a user's
> state named `effect` or `signal` cannot shadow it, and values are displayed
> through `__rt.str(...)` rather than `String(...)`, so booleans print as
> Python's `True` rather than JavaScript's `true`. The structure described
> below, with one effect per dynamic value and no virtual DOM, is unchanged.

```javascript
// Generated by spidder. Do not edit.
import { signal, effect } from "./runtime.js";

export function Counter(__target) {
  const count = signal(0);
  const set_count = (v) => count.set(v);

  const __el1 = document.createElement("div");
  __el1.className = "min-h-screen flex flex-col items-center justify-center gap-4 bg-slate-50";
  const __el2 = document.createElement("h1");
  __el2.className = "text-4xl font-bold text-slate-800";
  const __txt3 = document.createTextNode("");
  effect(() => { __txt3.data = ("Clicks: " + String(count.get())); });
  __el2.appendChild(__txt3);
  __el1.appendChild(__el2);
  const __el4 = document.createElement("button");
  __el4.className = "rounded bg-blue-600 px-4 py-2 font-semibold text-white hover:bg-blue-700";
  __el4.addEventListener("click", () => set_count((count.get() + 1)));
  const __txt5 = document.createTextNode("Increment");
  __el4.appendChild(__txt5);
  __el1.appendChild(__el4);

  __target.appendChild(__el1);
  return __el1;
}
```

Read it closely — four things are worth noticing:

1. **One `effect`, for the `<h1>` only.** The dynamic text gets its own text
   node (`__txt3`) and its own effect. When `count` changes, that single line
   runs and writes one node.
2. **`"Increment"` gets no effect.** It is `createTextNode("Increment")` and
   then never touched again. We pay nothing for text that cannot change.
3. **No virtual DOM anywhere.** No tree of objects, no diff, no reconciler.
   Just `createElement` and one subscription per dynamic value. A test asserts
   the strings `diff`, `vdom`, `virtual`, `reconcile` never appear in output.
4. **It is readable.** You can set a breakpoint in it in Chrome DevTools. That
   is a deliberate choice — see §7.

### 6.4 Why the Python never runs

`spidder.state()` and `spidder.div()` raise if you call them:

```python
def state(initial):
    raise RuntimeError(
        "spidder.state() is a compile-time declaration and cannot be called at "
        "run time. Compile this file with `spidderc` instead."
    )
```

This surprises people, so it is worth being clear. Your `.py` file is **source
material the compiler reads**, not a program that executes. The Python
functions exist so the file imports cleanly, type-checks, and autocompletes in
an editor. The compiler reads the *text*, understands the structure, and emits
equivalent DOM code.

This is the same relationship TypeScript has with its type annotations: real
syntax, checked by tooling, erased before anything runs.

### 6.5 The runtime (`runtime.js`, 71 lines)

This is what ships to the browser. It is small enough to read in full, and
dependency-free.

```javascript
let CURRENT = null;        // the effect currently running

export function signal(initial) {
  let value = initial;
  const subscribers = new Set();
  return {
    get() {
      if (CURRENT) {                    // reading inside an effect
        subscribers.add(CURRENT);       // wires the dependency
        CURRENT.sources.add(subscribers);
      }
      return value;
    },
    set(next) {
      if (Object.is(value, next)) return;   // equal value, nothing to do
      value = next;
      for (const sub of subscribers) schedule(sub);   // notify only these
    },
  };
}
```

The trick is `CURRENT`. While an effect runs, it is stored in that variable.
Any `signal.get()` during the run sees it and records the link. That is why
there are no dependency arrays — subscriptions discover themselves.

Two refinements worth noting, both verified by tests:

- **`Object.is` guard** — setting a value to what it already was does nothing.
- **Microtask batching** — a burst of updates coalesces into one flush, so
  setting five signals in one handler does not cause five separate passes.

---

## 7. Decisions we made, and why

These are the choices a co-founder should feel free to challenge. Each one is
reversible except where noted.

### Why emit JavaScript before WebAssembly

Our proposal's end state is Python → WebAssembly. Phase 0 emits JavaScript.
That is deliberate, not a shortcut:

- **It is debuggable.** You can read the output and set breakpoints in it.
  WASM at this stage would mean debugging binary while also debugging the
  compiler logic — two unknowns at once.
- **The rendering model is already final.** The generated JS has no virtual DOM
  and does surgical updates. The *architecture* is proven now; only the
  emission target changes later.
- **The expensive part is reusable.** `analyse.rs` and `ir.rs` — the moat — are
  target-independent.

What WASM buys us later is near-native compute *between* DOM updates. It does
not make DOM writes faster. So it is a real but **incremental** gain, and we
should earn it from demonstrated demand rather than spend months on it upfront.

### Why Rust, stated correctly

Rust is right here, but **not** because "Rust is fast." A compiler runs at build
time; Python or TypeScript could emit identical output. The actual reasons:

1. The WASM-emitting ecosystem lives in Rust (`wasm-bindgen`, `walrus`,
   Leptos's patterns to learn from).
2. `maturin` makes Rust → pip-installable-wheel a solved path.
3. `ruff_python_parser` is a Rust crate.

Use that reasoning if an engineer asks. "Rust is fast" invites the obvious
rebuttal that build time does not matter much.

### Why errors got disproportionate attention

100 of ~1,400 lines are error handling, and a third of the test suite checks
error quality. That is intentional. A compiler with bad errors is **worse than
no framework**, because debugging means staring at generated output.

```
$ spidderc app.py
error: `mising` is not defined in this component
  --> app.py:5:20
  |
5 |         h1("Hi " + mising),
  |                    ^
```

Python file, line, column, caret. Rust-grade diagnostics. And unsupported
constructs name the roadmap instead of just refusing:

```
error: statement not supported in a component body: `for` (list rendering lands in V2)
  --> loop.py:3:5
```

The design rule: **reject clearly, never miscompile silently.** A confusing
error costs a user ten minutes. Code that compiles and then behaves wrongly
costs a user a day and probably costs us that user.

### Why `maturin` is in the build from day one

`pyproject.toml` uses `maturin`, which packages the Rust compiler as a binary
*inside* the Python wheel. A user runs `pip install spidder` and never learns
Rust exists.

Without this, installation requires a Rust toolchain — and adoption dies at the
first install for a data scientist. Our proposal never mentioned it. Retrofitting
distribution is painful, so it is wired in now.

### Scope: rejected more than we accepted

V1 accepts components, `state`, nested elements, static `className`, static
attributes, text children, `+` concatenation, f-strings, and `on_*` handlers
calling a setter.

Everything else is **rejected with a line number**: conditionals, loops, props,
imports inside components, dynamic `className`, attribute access, comprehensions.

A deliberately small accepted set with excellent errors beats a large one that
miscompiles at the edges. We widen it from here, test by test.

---

## 8. What this does **not** prove

The most important section. Overstating Phase 0 would be the easiest way to
mislead ourselves.

**Scale is untested.** One component, one signal, one handler. No nesting
across components, no composition.

**The hard rendering problem is untouched.** Keyed lists are the genuinely
difficult part of any fine-grained framework — mapping changing data to
existing DOM rows, with inserts, removals and reordering. Our own proposal
concedes "no diffing" is ~95% true and lists still need bookkeeping. We have
not written that yet.

**The multi-year estimate still stands.** Our proposal's 12–18 months was about
type inference, WASM codegen quality, source maps and hot reload. Phase 0
touches **none** of those. It validates the *model*, not the schedule.

**No WASM exists.** Not one line. The V1→V2 swap is designed for but unproven.

**No performance comparison against React has been run.** Our numbers measure
DOM writes and element creation — the mechanism. They are not a benchmark. We
should not quote a speed multiple until we have run one.

**Upstream risk.** `ruff_python_parser` is published as version `0.0.23` and
described by its authors as "an internal component crate of Ruff." Astral
develops it in-repo and publishes placeholder versions. It works well, but we
have no API-stability guarantee. If it churns or is withdrawn, we vendor it or
pin hard — worth knowing before years of work sit on top.

So: **the architecture is de-risked. The engineering is not.**

---

## 9. What changed in our understanding

Three things worth carrying into Phase 1.

**The spike was cheaper than predicted.** Our proposal budgeted a week to
de-risk the compiler bet. It took roughly a day, because ~70% genuinely does
exist as open-source crates — the proposal was right about that. 118 transitive
dependencies do the parsing; we wrote the analysis.

**Writing the compiler first produced a better API than designing the API
first.** The original Phase 0 plan was "write the README before the code." We
inverted it: build the thing, let working output settle the API, then write the
README to match. Guessing at an API you cannot execute tends to produce one
that is awkward to compile. **The README is now a draft to harden, not frozen.**

**Our documents contain a contradiction we must resolve before pitching.**
`Idea.pdf` slide 11 picks "server-driven first" as our bet. The Core proposal
and the architecture deep-dive commit to compile-to-WASM. Those are different
companies with different timelines — months versus years. Phase 0 followed the
compiler path. **We should decide explicitly and make all material agree.** A
sharp engineer will spot the inconsistency immediately.

Related: speed should not be our headline. Our own slide 06 names "beat React
at raw speed" as *the trap*, and slide 08 identifies the empty column as
**"beautiful by default."** Nobody abandons Streamlit because it is slow; they
abandon it because every app looks identical. Phase 0 earns us the right to say
"and it is not slow" — a credential, not the pitch.

---

## 10. Phase 1 — the proposed next step

In dependency order, because each genuinely needs the previous one:

| # | Milestone | Why it is next | Risk |
|---|---|---|---|
| 1 | **Conditional rendering** | Smallest real extension to the model; needs effects that create and destroy nodes. | Low |
| 2 | **Keyed lists** | The hard one. Decides whether the model holds for dense, data-heavy UIs — our target market. | **High** |
| 3 | **Props & composition** | Without it there is no component library, only single components. | Medium |
| 4 | **Component library** | The actual differentiator per our own market analysis. | Design-led |

**Recommendation: do keyed lists second, not later.** It is the piece most
likely to invalidate assumptions, and finding that out before building a
component library on top is much cheaper than after.

Deferred on purpose: WASM backend, type inference, source maps, hot reload,
router, SSR. All are real work; none are needed to learn whether developers
want this.

---

## 11. Quick reference

```sh
cargo test                                        # 15 compiler tests
cargo run --bin spidderc -- examples/counter.py   # compile the example
node tests/surgical-dom.mjs                       # 8 behavioural checks
cargo clippy --all-targets                        # lints (currently clean)
python3 -m http.server -d dist                    # view at localhost:8000
```

| Term | Plain English |
|---|---|
| **AST** | The tree-shaped representation of parsed code. |
| **IR** | Our own simplified structure, between parsing and output. |
| **Signal** | A value that can change, which knows who depends on it. |
| **Effect** | Work that re-runs when a signal it read changes. Ours write one DOM node. |
| **Surgical DOM** | Updating exactly the node that changed. No copy, no diff. |
| **Virtual DOM** | React's in-memory UI copy, compared against the previous one. We have none. |
| **Transpiler / compiler** | Translates one language to another. Ours: Python → JavaScript (later WASM). |
| **maturin** | Packages a Rust binary inside a Python wheel, so `pip install` suffices. |

**Repo:** https://github.com/TheCodeHeist-Coder/spidder (private — ask for access)
