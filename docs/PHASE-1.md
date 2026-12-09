# Phase 1 — Conditional Rendering and Keyed Lists

**Status:** complete · **Repo:** `TheCodeHeist-Coder/spidder` (private) · **Commits:** `dd9ed76` (conditionals), `01f2fb3` (lists)

This document continues [PHASE-0.md](PHASE-0.md). Same audience: a co-founder
who knows Python well and has not written Rust. Read Phase 0 first if you have
not; this assumes its vocabulary (signal, effect, surgical update).

If you read only three sections, read **§2 (the result)**, **§9 (how we know
it works)** and **§11 (what this does not prove)**.

## 1. What Phase 1 set out to do

Phase 0 proved the core idea on one component with one counter. A real
interface needs two more things before anything else is possible:

1. **Conditional rendering** — show this, or that, depending on state.
2. **Lists** — render a row per item, and keep the rows right as items are
   added, removed, reordered and edited.

These were done first because every later feature depends on them. A component
library without conditionals and lists is a library of static pictures.

Lists were flagged at the end of Phase 0 as **the milestone most likely to
break the design**. Every fine-grained framework finds lists hard: when data
changes, the framework must work out which existing rows to keep, which to
move, which to delete and which to build — cheaply, and without ever showing a
stale or duplicated row. If our model could not handle that, it was better to
learn it now than after building a component library on top.

It held. Nothing in the Phase 0 architecture had to be redesigned.

## 2. The result

Both features work, are tested in a real browser, and do the minimum DOM work.

| | Phase 0 | Now |
|---|---|---|
| Compiler tests | 15 | **48** |
| Checks in a real browser | 0 | **56** |
| Random list operations verified per run | 0 | **5,200** |
| Deliberately injected bugs the tests catch | — | **11 of 11** |

DOM work on a 1,000-row list, counted exactly in Chrome:

| Change to the list | Rows moved or inserted | Elements created |
|---|---|---|
| Swap two rows | **2** | 0 |
| Append one row | 1 | 1 |
| Remove one row | 0 (1 removed) | 0 |
| Edit one row's text | **0** | 0 |
| Move last row to front | 1 | 0 |
| Reverse all 1,000 | 999 (the minimum possible) | 0 |
| Replace every row with new data | 1,000 | 1,000 |

The "swap two rows" line is the one to remember. It is a standard benchmark
operation precisely because simple list implementations rebuild or move far
more than they need to. We move exactly the two rows that changed place.

## 3. Run it yourself

```sh
cargo test                                         # 48 compiler tests
./tests/run-browser.sh                             # 56 checks in headless Chrome
cargo run --bin spidderc -- examples/todos.py      # compile the todo example
python3 -m http.server -d dist                     # then open localhost:8000
```

`run-browser.sh` compiles every example and fixture, runs each test page in
headless Chrome, and exits non-zero if any check fails.

## 4. The rule behind both features

> **Use the Python construct that already means this. Add no new API.**

React needs `{cond && <X/>}` and `items.map(...)` because JavaScript has no
expression-level `if` or list syntax that fits inside JSX. Python has both:

| To express | You write | Not |
|---|---|---|
| show one thing or another | `p("Open") if is_open else p("Closed")` | `show(when=is_open, ...)` |
| show something or nothing | `span("!") if count > 3 else None` | `show(...)` |
| a row per item | `[li(t) for t in todos]` | `for_each(todos, ...)` |

Every Python developer already reads these fluently. There is nothing to learn,
look up or misremember, and editors already understand them.

The cost of this rule is that we must compile Python's real semantics, not a
look-alike. That turned out to be most of the work in this phase (§7).

## 5. Conditional rendering

### 5.1 What you write

```python
div(
    p("Details") if is_open else p("Hidden"),          # swap subtrees
    span("Too many clicks") if count >= 3 else None,   # None renders nothing
    button("Hide" if is_open else "Show"),             # text only
)
```

### 5.2 What it compiles to

Here is the real compiler output for the `examples/toggle.py` conditional,
unedited:

<!-- snippet file=dist/toggle.js start="__rt.when(() => is_open.get()" end="^  \}\);$" -->
```javascript
const __show7 = __rt.when(() => is_open.get(), () => {
  const __el8 = document.createElement("div");
  __el8.className = "rounded bg-slate-100 p-4";
  const __el9 = document.createElement("h2");
  __el9.className = "text-lg font-semibold";
  const __txt10 = document.createTextNode("Details");
  __el9.appendChild(__txt10);
  __el8.appendChild(__el9);
  const __el11 = document.createElement("p");
  const __txt12 = document.createTextNode("");
  __rt.effect(() => { __txt12.data = ("Count is " + __rt.str(count.get()) + ", open is " + __rt.str(is_open.get())); });
  __el11.appendChild(__txt12);
  __el8.appendChild(__el11);
  return __el8;
}, () => {
  const __el13 = document.createElement("p");
  __el13.className = "text-slate-500";
  const __txt14 = document.createTextNode("Details are hidden.");
  __el13.appendChild(__txt14);
  return __el13;
});
```
<!-- /snippet -->

Each branch is a function — `() => { ... }` — handed to the runtime's
`when`. That one detail gives three properties:

- **A hidden branch is never built.** Its function simply is not called.
  A large panel that starts closed costs nothing until it opens.
- **Only true/false flips trigger a swap.** In `count >= 3`, going from 3 to 4
  keeps the condition true, so the runtime does nothing. It tracks the
  *truthiness* of the condition, not its inputs.
- **Updates inside an open branch stay surgical.** The `Count is ...` text has
  its own effect, exactly as in Phase 0. Changing `count` rewrites that one
  text node; the branch is not rebuilt.

### 5.3 A small optimisation: text-only conditions

When both sides are plain text, swapping nodes would be wasteful. The compiler
keeps one text node and rewrites it instead:

<!-- snippet file=dist/toggle.js start="\"Hide details\" : \"Show details\"" end="Show details" -->
```javascript
__rt.effect(() => { __txt4.data = __rt.str((is_open.get() ? "Hide details" : "Show details")); });
```
<!-- /snippet -->

The general principle: **swap subtrees only when the shape changes; rewrite
text when only the words change.**

### 5.4 The hard part: ownership

Showing and hiding nodes is easy. The subtle problem is what happens to a
branch's **effects** when the branch disappears.

When the "Details" panel closes, its nodes leave the page. But the effect that
updated `Count is ...` is still subscribed to `count`. Without cleanup, every
later click would keep writing to a text node nobody can see. That is a memory
leak and wasted work — and it gets worse every time the panel is toggled.

The fix is **ownership**: every effect belongs to the scope that created it.
When a branch is removed, its scope is disposed, which stops every effect
inside it.

There is one non-obvious case: a branch whose content is itself a conditional,
like `(A if inner else B) if outer else None`. If `inner` flips *after* the
outer branch opened, the outer branch no longer knows which node is on screen.
So each conditional registers its own cleanup with its parent scope:

<!-- snippet file=crates/spidder-compiler/src/runtime.js start="If the scope containing this conditional is torn down" end="^  \}$" -->
```javascript
// If the scope containing this conditional is torn down, remove our nodes
// too. A nested conditional relies on this when its parent branch closes.
if (OWNER) {
  OWNER.push(() => {
    clear();
    anchor.remove();
  });
}
```
<!-- /snippet -->

Without these few lines, closing the outer branch would leave `B` stranded on
the page. We know this precisely because we removed them on purpose and four
tests failed (§9).

### 5.5 An `if` statement is rejected — with the fix

A component body runs **once** (Phase 0, §6). An `if` statement in the body
would therefore be evaluated once and never again, which is never what the
author meant. So it is rejected, and the error teaches the working form:

<!-- snippet compile=tests/fixtures/errors/if_statement.py -->
```text
error: statement not supported in a component body: an `if` statement. A component body runs once, so branch in the view instead: `p("Open") if is_open else p("Closed")`
  --> if_statement.py:6:5
  |
6 |     if is_open:
  |     ^
```
<!-- /snippet -->

## 6. Keyed lists

### 6.1 What you write

A list comprehension renders a list. `key=` gives each row a stable identity:

<!-- snippet file=examples/todos.py start="p(\"Nothing to do.\"" end="for todo in todos" -->
```python
p("Nothing to do.", className="text-slate-500") if not todos else ul(
    className="flex flex-col gap-1",
    children=[
        li(
            className="flex items-center justify-between rounded border px-3 py-2",
            key=todo["id"],
            children=[
                span(todo["text"]),
                span("done" if todo["done"] else "open", className="text-xs"),
                button(
                    "Toggle",
                    className="text-sm underline",
                    on_click=lambda: set_todos([
                        {**t, "done": not t["done"]} if t["id"] == todo["id"] else t
                        for t in todos
                    ]),
                ),
                button(
                    "Delete",
                    className="text-sm text-red-600",
                    on_click=lambda: set_todos(
                        [t for t in todos if t["id"] != todo["id"]]
                    ),
                ),
            ],
        )
        for todo in todos
```
<!-- /snippet -->

Without `key=`, rows are keyed by the item itself, which suits lists of
strings or numbers.

### 6.2 Lists are values

To change a list, build a new one and pass it to the setter:

```python
set_todos(todos + [new])                                              # add
set_todos([t for t in todos if t["id"] != todo["id"]])                # remove
set_todos([{**t, "done": True} if t["id"] == todo["id"] else t
           for t in todos])                                           # edit one
set_todos(list(reversed(todos)))                                      # reorder
```

Changing a list in place — `todos.append(x)` — is the most common bug in React
code: the list changes, but nothing tells the UI, so the screen silently stays
stale. React does not detect it. Because we compile, we can, and we refuse it
with the fix:

<!-- snippet compile=tests/fixtures/errors/append.py -->
```text
error: `todos.append(...)` changes the value in place, so the UI never hears about it. Build a new value and pass it to the setter instead: `set_todos(todos + [item])`
  --> append.py:6:43
  |
6 |     return button("Add", on_click=lambda: todos.append("milk"))
  |                                           ^
```
<!-- /snippet -->

### 6.3 What it compiles to

The real output for the todo list, unedited:

<!-- snippet file=dist/todos.js start="__rt.each(() => todos.get()" end="^    \}\);$" -->
```javascript
const __list17 = __rt.each(() => todos.get(), (todo) => todo["id"], (todo) => {
  const __el18 = document.createElement("li");
  __el18.className = "flex items-center justify-between rounded border px-3 py-2";
  const __el19 = document.createElement("span");
  const __txt20 = document.createTextNode("");
  __rt.effect(() => { __txt20.data = __rt.str(todo.get()["text"]); });
  __el19.appendChild(__txt20);
  __el18.appendChild(__el19);
  const __el21 = document.createElement("span");
  __el21.className = "text-xs";
  const __txt22 = document.createTextNode("");
  __rt.effect(() => { __txt22.data = __rt.str((__rt.truthy(todo.get()["done"]) ? "done" : "open")); });
  __el21.appendChild(__txt22);
  __el18.appendChild(__el21);
  const __el23 = document.createElement("button");
  __el23.className = "text-sm underline";
  __el23.addEventListener("click", () => set_todos(todos.get().map((t) => (__rt.eq(t["id"], todo.get()["id"]) ? ({...t, "done": (!__rt.truthy(t["done"]))}) : t))));
  const __txt24 = document.createTextNode("Toggle");
  __el23.appendChild(__txt24);
  __el18.appendChild(__el23);
  const __el25 = document.createElement("button");
  __el25.className = "text-sm text-red-600";
  __el25.addEventListener("click", () => set_todos(todos.get().filter((t) => (!__rt.eq(t["id"], todo.get()["id"])))));
  const __txt26 = document.createTextNode("Delete");
  __el25.appendChild(__txt26);
  __el18.appendChild(__el25);
  return __el18;
});
```
<!-- /snippet -->

`__rt.each` receives three things: a function returning the list, a key
function (`(todo) => todo["id"]`), and a row builder. Inside the row, `todo` is
read through `todo.get()` — the row's item is itself a signal (§6.5).

### 6.4 How the runtime updates a list

When the list changes, `each` does four steps:

**1. Match.** Each new item is matched to an existing row with the same key.
A matched row is kept and given its new item:

<!-- snippet file=crates/spidder-compiler/src/runtime.js start="const reused = pool.get(key)?.shift();" end="return \{ key, item, node: null" -->
```javascript
const reused = pool.get(key)?.shift();
if (reused) {
  reused.item.set(item); // Equal items cost nothing (Object.is).
  return reused;
}
return { key, item, node: null, dispose: null, position: -1 };
```
<!-- /snippet -->

**2. Dispose.** Rows whose keys no longer exist are disposed — effects
stopped, nodes removed — using the same ownership mechanism as conditionals.

**3. Build.** Rows are built only for keys that are genuinely new.

**4. Move as little as possible.** This is the step that decides performance.
Suppose the rows were `A B C D E` and are now `A D B C E`. Only `D` moved;
`A B C E` are still in the same order relative to each other. The runtime finds
the **longest run of kept rows that are already in order** and leaves those
alone, moving only the rest — here, just `D`.

Finding that run is a classic algorithm, the *longest increasing subsequence*,
which runs in O(n log n). Vue 3 and Inferno use the same approach. The
placement loop:

<!-- snippet file=crates/spidder-compiler/src/runtime.js start="// Walk backwards, placing each row before its successor" end="^    \}$" -->
```javascript
// Walk backwards, placing each row before its successor. Rows on the
// longest already-ordered run are left where they are.
const stays = longestIncreasing(next.map((row) => row.position));
let successor = anchor;
for (let i = next.length - 1; i >= 0; i--) {
  const row = next[i];
  if (!stays[i]) parent.insertBefore(row.node, successor);
  successor = row.node;
}
```
<!-- /snippet -->

That is how swapping two rows among 1,000 moves exactly two (§2).

### 6.5 Rows are reactive

When a todo is edited, the new list contains a **new dict** for that item
(`{**t, "done": True}`), with the same key. The row is kept, because the key
matches — but the row must now show the new data.

The easy implementation keeps the row and goes on showing the old item, unless
each field is made reactive by hand. Leptos's `<For>` works that way by
design: a row whose key is unchanged is not re-rendered, even if its data
changed.

Here, each row's item is a signal. Giving a kept row its new item notifies
only the effects that read it — so editing one todo rewrites only that row's
changed text, and nothing else on the page. Immutable updates, which are the
natural Python style for this, simply work.

### 6.6 Duplicate keys

Keys should be unique, but a list of plain strings like `["a", "b", "a"]` is
legitimate, and keys by value. Each key therefore holds a queue of rows matched
in order, so duplicates render correctly. With an explicit `key=`, a duplicate
is almost certainly a bug, so the runtime warns once in the console.

## 7. Making Python mean Python

Lists made a set of differences between Python and JavaScript reachable for
the first time. Generated JavaScript that runs but behaves differently from the
Python the developer wrote is the worst kind of bug — the code looks right. Each
difference is now handled:

| Python code | Python says | Plain JavaScript would say |
|---|---|---|
| `not []` | `True` — empty lists are falsy | `false` — arrays are always truthy |
| `[1] == [1]` | `True` — compared by value | `false` — compared by reference |
| `[] or "default"` | `"default"` | `[]` |
| `sorted([10, 9, 100])` | `[9, 10, 100]` | `[10, 100, 9]` — sorted as text |
| `f"{flag}"` | `True` | `true` |
| `str(["a", 1, None])` | `['a', 1, None]` | `a,1,` |
| `xs[-1]` | last item | `undefined` |

The runtime has small helpers that implement Python's rules. But calling a
helper for every `not` would make the generated code slower and harder to read,
and is unnecessary for booleans, numbers and strings — where JavaScript already
agrees with Python.

So the compiler does a small **kind inference**: a signal's kind comes from its
initial value. `state(False)` holds a scalar, `state([])` holds a list. Where
the compiler can prove JavaScript agrees, it emits plain JavaScript (`!is_open`);
where it cannot, it emits the helper (`!__rt.truthy(todos)`). The same idea
decides what `+` means: `todos + [new]` is list concatenation, while
`"Hi " + name` is string concatenation.

Display formatting is checked against **CPython itself**, not against our
expectation of it. That caught a real bug: our first version quoted
`"it's"` wrongly, because Python chooses double quotes when a string contains
a single quote — a rule we had misremembered.

## 8. Problems found along the way

Building these features surfaced six existing or new problems, all fixed:

| Problem | Effect | Fix |
|---|---|---|
| A state named `effect` or `signal` | **Crashed the app.** It shadowed the runtime function of the same name. | The runtime is imported as a namespace, `__rt`. |
| A state named `document` | Broke every element. The output depends on the browser's `document`. | The compiler renames it. |
| `f"{flag}"` | Printed `true`, not Python's `True`. | Python-style formatting helper. |
| One effect throwing an error | Stopped every other pending update. | Errors are reported and the rest continue. |
| `max(1, 2)` in a view | Reported "unsupported element `max`" and listed 30 HTML tags. | Python builtins are recognised and reported as unsupported calls. |
| Error message for unknown expressions | Listed supported features — and was already out of date. | Removed the list; it would keep drifting. |

There was also one **upstream change**: the `0.0.23` release of
`ruff_python_parser` stores comparisons differently from earlier releases. It
cost one line to fix — but it is the dependency risk Phase 0 §8 predicted,
arriving on schedule.

## 9. How we know it works

Phase 0 counted DOM writes against a hand-written fake DOM. That was enough
for one counter, but not for this: conditionals and lists depend on real
browser behaviour — document fragments, insertion markers, node moves — that a
fake DOM can get subtly wrong. Testing changed in four ways.

### 9.1 A real browser

Every browser check runs the **real compiled output** in **headless Chrome**
against Chrome's real DOM. `tests/run-browser.sh` runs them all.

### 9.2 A randomised stress test

Bugs in list updating hide in particular sequences of operations that nobody
thinks to write by hand. So a stress test performs **5,200 random operations**
— insert, delete, move, shuffle, reverse, edit, clear, replace, and lists with
duplicate values — and after **every** step checks that:

- the rows on screen are in the right order with the right content,
- every row whose key survived is the *same* element, not a rebuilt one,
- no removed row ever reacts to anything again.

The randomness is seeded, so any failure names a seed and a step and can be
replayed exactly.

### 9.3 Exact counts, not upper bounds

The DOM-operation table in §2 is asserted *exactly*. This was a lesson from
this phase: the first version asserted "at most two moves", and a measurement
bug made every count read **zero** — including "append one row", which cannot
be zero. Every check passed while measuring nothing. Exact assertions make a
broken measurement fail instead of pass.

### 9.4 Breaking the code on purpose

A test suite that has never failed has not shown it *can* fail. So for each
guarantee, we removed the code responsible and confirmed the right test turned
red:

| Bug introduced on purpose | Caught by |
|---|---|
| Effects not owned by their branch | branch-removal test |
| Nested conditional not cleaned up by its parent | 4 nested-conditional tests |
| A disposed effect can still run | branch-removal test |
| Condition rebuilds on every change, not just on flips | "3 → 4 leaves the branch alone" test |
| Booleans printed JavaScript-style | 3 display tests |
| No minimal moves (every row moved) | 6 DOM-count tests |
| Kept rows not given their new item | stress test, edit tests |
| Rows placed at the end instead of in position | stress test, 10 checks |
| Duplicate keys reuse one row twice | 19 checks |
| **Removed rows never disposed** | stress test — **after a fix to the test** |
| **Compiler skips truthiness on a conditional** | truthiness tests — **after a fix to the test** |

The last two **initially went undetected**. Both were holes in the tests, not
the code, and both taught something:

- **The leak was invisible.** Test rows only read their own data, and a removed
  row's data never changes again, so a leaked row had nothing to react to. Real
  rows read outer state too — a theme, a selection. Once test rows did as well,
  the same bug produced **19,627 updates to rows no longer on the page**.
- **The positive form `x if items else y` was untested.** Only `if not items`
  was. And it turned out the compiler never applied Python's truthiness there:
  it worked only because the runtime happened to compensate. That is the same
  rule split across two places — so the compiler now owns it, and a test pins
  it.

All eleven are now caught.

## 10. What it cost

### 10.1 Bundle size

Every app ships the whole runtime. It grew with each feature:

| | Runtime, gzipped | Counter app total, gzipped |
|---|---|---|
| Phase 0 | 885 B | 1,275 B |
| + conditionals | 2,061 B | 2,441 B |
| + lists and Python semantics | 4,790 B | **5,167 B** |
| Runtime without comments (estimate) | ≈2,600 B | — |

**The counter app is now four times its Phase 0 size**, even though it uses
neither conditionals nor lists. Two reasons, both fixable:

1. Every app carries every runtime function, used or not. The compiler knows
   exactly which ones an app uses, so it can import only those.
2. Nothing is minified yet; the comments ship too.

For perspective, React and ReactDOM together are in the tens of kilobytes
gzipped, so this remains small. But the trend matters, and it is on the
roadmap rather than left to grow.

### 10.2 Code

| File | Phase 0 lines | Now |
|---|---|---|
| `analyse.rs` (the moat) | 376 | 943 |
| `codegen.rs` | 193 | 360 |
| `ir.rs` | 111 | 312 |
| `runtime.js` | 71 | 434 |
| compiler tests | 167 | 640 |

Most of the analyser's growth is Python semantics (§7) and error messages, not
the rendering features themselves.

## 11. What this does not prove

**Composition is untested.** Everything still lives in one component. Props,
child components and reuse — the basis of a component library — are next, and
may surface problems these features did not.

**No comparison against React has been run.** §2 counts DOM operations, which
shows the algorithm does minimal work. It is not a speed benchmark against
another framework, and we should not quote a speed multiple until we run one.

**The generated code is not minified, and bundles are growing** (§10.1).

**Known semantic gaps**, all documented in the README:

- `+` on two values of unknown type, such as two dict fields that hold lists,
  uses JavaScript's `+` and joins them as text.
- Floats display as JavaScript prints them: `1.0` shows as `1`.
- A missing dict key gives `None` instead of raising `KeyError`.
- Dynamic `className` is not supported yet — the first thing anyone building a
  todo list wants, to strike through finished items.

**One example is not valid Python.** `h1("Clicks: " + count)` in the counter
adds a string to an integer. It compiles, but Python would raise `TypeError`,
and editors underline it. The examples should use `f"Clicks: {count}"`.

## 12. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Dynamic `className`; fix the examples to use f-strings | Small, and immediately visible to anyone trying the todo example. |
| 2 | **Props and component composition** | Without it there is no component library — the actual differentiator. |
| 3 | Import only used runtime functions; minify | Reverses the bundle-size trend before it compounds. |
| 4 | Component library | Per our own market analysis, "beautiful by default" is the empty column. |

## 13. Quick reference

```sh
cargo test                                          # 48 compiler tests
./tests/run-browser.sh                              # 56 browser checks
cargo clippy --all-targets                          # lints (clean)
python3 tools/sync-doc-snippets.py docs/PHASE-1.md --check   # doc matches code
./tools/build-pdf.sh                                # rebuild the PDFs
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **Branch** | One side of a conditional: what shows when it is true, or false. |
| **Ownership / scope** | Every effect belongs to the part of the page that created it, and is stopped when that part is removed. |
| **Key** | A row's identity, used to tell "this row moved" from "this is a new row". |
| **Reconciliation** | Working out which rows to keep, move, remove and build when a list changes. |
| **Longest increasing subsequence** | The longest run of rows already in the right order — the rows that do not need to move. |
| **Kind inference** | The compiler working out whether a value is a scalar, list or dict, to decide where Python's rules need help. |
| **Mutation testing** | Breaking code on purpose to check the tests notice. |
| **Truthiness** | Whether a value counts as true in an `if`. Python and JavaScript disagree for empty lists and dicts. |
