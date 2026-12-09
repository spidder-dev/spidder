# Phase 2 — Components, Props and Dynamic Attributes

**Status:** complete · **Repo:** `TheCodeHeist-Coder/spidder` (private)

This document continues [PHASE-1.md](PHASE-1.md). Same audience: a co-founder
who knows Python well and has not written Rust. It assumes the vocabulary of
the earlier phases (signal, effect, surgical update, ownership, key).

If you read only three sections, read **§2 (the result)**, **§6.3 (why props
are getters)** and **§10 (what this does not prove)**.

## 1. What Phase 2 set out to do

Phase 1 ended with two items at the top of its roadmap:

1. **Dynamic `className`**: small, but the first thing anyone building a todo
   list asks for, to strike through finished items.
2. **Props and component composition**: without them there is no component
   library, and a component library is the product.

Phase 1 also flagged composition as **untested**: everything so far lived in
one component, and "props, child components and reuse may surface problems
these features did not."

They did not. As in Phase 1, nothing in the architecture had to be
redesigned: a child component reads its props the same way it reads its own
state, so the existing surgical-update machinery carries across component
boundaries unchanged.

## 2. The result

| | Phase 1 | Now |
|---|---|---|
| Compiler tests | 48 | **79** |
| Checks in a real browser | 56 | **101** |
| Deliberately injected bugs the tests catch | 11 of 11 | **13 of 13** new ones (§8) |

What a component can do now:

- take **props**, with defaults and type hints, positionally or by keyword
- take **callbacks** (`on_*` or `Callable`) with arguments, and pass them on
- take **`children`**, which it places anywhere in its view
- be a **keyed list row**
- set **any attribute dynamically**, including `className`, `disabled` and
  `aria_label`

DOM work through props, on 1,000 component rows that all read a shared
`selected` prop, counted exactly in Chrome:

| Change | DOM writes | Elements created |
|---|---|---|
| Select a row | **1** class | 0 |
| Select a different row | **2** classes | 0 |
| Click a row's button (callback with an argument) | 2 classes | 0 |
| Edit one row's label | 1 text node | 0 |
| Swap two rows | 2 moves | 0 |
| Append one row | 1 insertion | 3 (`li`, `span`, `button`) |

The first line is the one to remember. All 1,000 rows depend on `selected`,
yet changing it writes to the page exactly once. §5.3 explains how, and §10
is honest about the work that still happens off the page.

## 3. Run it yourself

```sh
cargo test                                         # 79 compiler tests
./tests/run-browser.sh                             # 101 checks in headless Chrome
cargo run --bin spidderc -- examples/tasks.py      # compile the composition example
```

`examples/tasks.py` uses every feature in this document. `examples/todos.py`
is left as it was, because the Phase 1 document quotes its compiled output.

## 4. The rule, again

Phase 1's rule was *use the Python construct that already means this*. For
components the construct is the function itself:

| To express | You write |
|---|---|
| a component | `def Badge(label: str, tone: str = "slate"):` |
| a prop with a default | a parameter with a default |
| a typed prop | a type hint: `items: list` |
| a callback prop | `on_delete: Callable[[int], None]` |
| passing props | calling it: `Badge("New", tone="green")` |
| nesting elements | a parameter named `children` |

There is no `props` object to declare, no prop-types schema and no slot syntax.
Python's own argument binding decides which argument goes to which parameter,
and the compiler applies exactly Python's rules — positional, keyword,
keyword-only after `*`, defaults — so a call means what it looks like it means.

## 5. Dynamic attributes

### 5.1 What you write

```python
span(t["text"], className="line-through" if t["done"] else "")
span("x", className=f"text-{tone}-600")
button("Save", disabled=busy, aria_label=None if busy else "Save now")
```

A constant attribute is written once when the element is built, exactly as
before. An attribute that reads state gets **one effect**, just like dynamic
text. `None` and `False` leave the attribute off, and `True` sets it empty,
which is what HTML boolean attributes such as `disabled` expect.

### 5.2 A silent bug, fixed on the way

Phase 1's compiler accepted `disabled=True` and then **dropped it without a
word**: it only kept attributes whose value was a string. The project's
promise is "rejected with a line number, never silently miscompiled", and
this broke it. Now every attribute is either compiled or rejected.

### 5.3 Writing only what changed

The runtime writes an attribute through one small function:

<!-- snippet file=crates/spidder-compiler/src/runtime.js start="export function attr(" end="^}$" -->
```javascript
export function attr(el, name, value) {
  // A form control's live state is a property. Once the user has typed or
  // clicked, the browser ignores later changes to these attributes.
  if (name === "checked") {
    const next = truthy(value);
    if (el.checked !== next) el.checked = next;
    return;
  }
  if (name === "value") {
    const next = value === null || value === undefined ? "" : str(value);
    if (el.value !== next) el.value = next;
    return;
  }
  if (value === null || value === undefined || value === false) {
    if (el.hasAttribute(name)) el.removeAttribute(name);
    return;
  }
  const next = value === true ? "" : str(value);
  if (el.getAttribute(name) !== next) el.setAttribute(name, next);
}
```
<!-- /snippet -->

The "only if different" checks were added after a measurement. The first
version wrote unconditionally, and selecting one row out of 1,000 caused
**1,000 attribute writes**. Every row's class depends on `selected`, so every
row's effect re-runs. That re-run is correct, but 998 of them compute the
same class they already have. Comparing before writing brings the page
writes down to the one or two rows whose class actually changed. A browser
test now asserts these counts exactly, so the regression cannot return
unnoticed.

## 6. Components and props

### 6.1 What you write

From `examples/tasks.py`:

```python
@component
def Badge(label: str, tone: str = "slate"):
    # `tone` reads like any value, so the classes follow it.
    return span(label, className=f"rounded-full px-2 py-0.5 text-xs bg-{tone}-100 text-{tone}-700")


@component
def TaskRow(task: dict, on_toggle: Callable[[int], None], on_delete: Callable[[int], None]):
    return li(
        className="flex items-center justify-between gap-2 rounded border px-3 py-2",
        children=[
            # Finished tasks are struck through: one effect, one attribute.
            span(task["text"], className="text-slate-400 line-through" if task["done"] else ""),
            Badge("done" if task["done"] else "open", tone="green" if task["done"] else "amber"),
            button("Toggle", className="text-sm underline", on_click=lambda: on_toggle(task["id"])),
            button("Delete", className="text-sm text-red-600", on_click=lambda: on_delete(task["id"])),
        ],
    )
```

A file can hold any number of components, in any order: a component can use
one defined further down, as Python allows.

### 6.2 What it compiles to

The real compiler output for `Badge`, unedited:

<!-- snippet file=dist/tasks.js start="export function Badge(" end="^}$" -->
```javascript
export function Badge(__props = {}) {
  const label = __props.label;
  const tone = __props.tone ?? (() => "slate");

  const __el1 = document.createElement("span");
  __rt.effect(() => __rt.attr(__el1, "class", ("rounded-full px-2 py-0.5 text-xs bg-" + __rt.str(tone()) + "-100 text-" + __rt.str(tone()) + "-700")));
  const __txt2 = document.createTextNode("");
  __rt.effect(() => { __txt2.data = __rt.str(label()); });
  __el1.appendChild(__txt2);
  return __el1;
}
```
<!-- /snippet -->

Three things to notice:

- Each component is **one function that builds its element and returns it**.
  It does not put itself on the page; `mount` does that (§6.9).
- `label` and `tone` are **called**: `label()`, not `label`. Props are getters.
- The default for `tone` is applied **inside** the component, only when the
  caller passed nothing.

### 6.3 Why props are getters — the key decision

When `TaskRow` writes `Badge("done" if task["done"] else "open")`, the label
depends on the parent's state. When the task is ticked, the badge must change.
There are three ways to arrange that:

1. **Pass the value, and re-run the child when it changes.** This is React's
   model. It is ruled out here, because our components' bodies run *once*:
   re-running them is the work this whole design exists to avoid.
2. **Pass the value once, and never update it.** Simple, and wrong: the badge
   would say "open" forever.
3. **Pass a function that computes the value: a getter.** The parent passes
   `() => (task.get()["done"] ? "done" : "open")`. The badge's text effect
   calls `label()`, which reads the parent's signal *while the badge's effect
   is running*, so the effect subscribes to it directly.

We use (3), the same choice Solid.js made. The consequence is that **the
component boundary disappears at run time**. When a task is ticked, the
signal notifies the badge's text effect directly. Neither `TaskRow` nor
`Badge` runs again, and the only write is to the one text node. The call
site, from the compiled `TaskRow`:

```javascript
const __c4 = Badge({ label: () => (__rt.truthy(task()["done"]) ? "done" : "open"), tone: () => (__rt.truthy(task()["done"]) ? "green" : "amber") });
```

**The cost:** a child cannot know whether a caller will pass a constant or
something that changes, so every prop read becomes an effect, even for
`Badge("static")`. An effect that reads nothing is run once and never again,
so this costs memory rather than time, but it is waste. Specialising
components per call site would remove it; it is not worth doing until a
profile says so.

### 6.4 `children`

A parameter named `children` holds elements instead of a value:

```python
@component
def Card(title: str, children=None):
    return div(h2(title), children)

Card("Actions", children=[Button("Add", ...), Button("Clear", ...)])
```

The caller's elements are compiled into a **builder function** that the card
calls wherever it places `children`. Being a function, it obeys the same
rules as a conditional branch (Phase 1 §5.4):

- If the card shows `children` only under a condition, a hidden slot is
  **never built**.
- When it is hidden again, its effects are **disposed**: they stop updating,
  because they were built inside the card's branch and belong to it.
- The builder still reads the **caller's** state, so `p(f"{count}")` passed
  in by a parent updates in place when the parent's `count` changes.

Only `children` can hold elements. Passing an element to any other parameter
is a compile error that says so, rather than something that half works.

### 6.5 Callbacks

A parameter named `on_*`, or annotated `Callable`, is a callback. It takes a
lambda, which may have parameters, or another component's callback passed on
unchanged:

```python
TaskRow(task, on_delete=lambda id: set_tasks([t for t in tasks if t["id"] != id]))

@component
def Toolbar(on_pick: Callable[[str], None]):
    return Picker(on_pick=on_pick)        # passed on unchanged
```

This is how a child tells its parent something: the row knows its id, and the
parent owns the list. The compiled callback is a plain function, not a getter,
because a lambda never changes; reading state inside it happens when it is
called, so it always sees the current value.

An element's handler, such as `button(on_click=on_click)`, deliberately does
**not** pass the browser's event object on. Event objects are not supported
yet, and leaking one into a callback that expects an id would be a silent bug.

### 6.6 Components as list rows

A component can be a row, keyed like an element:

```python
ul([TaskRow(task, key=task["id"], on_toggle=..., on_delete=...) for task in tasks])
```

Everything from Phase 1's lists carries over. Reordering moves the existing
rows, and replacing an item updates only the nodes that read the changed field.

<!-- snippet file=dist/tasks.js start="const __list13 = __rt.each(" end="^    \}\);$" -->
```javascript
const __list13 = __rt.each(() => tasks.get(), (task) => task["id"], (task) => {
  const __c14 = TaskRow({ task: () => task.get(), on_toggle: (id) => set_tasks(tasks.get().map((t) => (__rt.eq(t["id"], id) ? ({...t, "done": (!__rt.truthy(t["done"]))}) : t))), on_delete: (id) => set_tasks(tasks.get().filter((t) => (!__rt.eq(t["id"], id)))) });
  return __c14;
});
```
<!-- /snippet -->

`task: () => task.get()` is the row's own reactive item from Phase 1 §6.5,
passed down as a prop. The chain from list to row to badge stays surgical.

One restriction: a list moves each row as **one DOM node**, so a component
used as a row must render exactly one element. The compiler checks this by
following what the component returns, and reports it at the call if not.

### 6.7 Type hints are read

Phase 1 added *kind inference*: knowing when a value is a list, because Python
and JavaScript disagree about lists (an empty list is falsy in Python and
truthy in JavaScript). A prop's kind comes from its type hint:

| Hint | The compiler knows |
|---|---|
| `str`, `int`, `float`, `bool`, `Optional[str]` | JavaScript already agrees; no help needed |
| `list`, `list[dict]` | `not items` must use Python's truthiness |
| `dict` | likewise, and `==` compares by value |
| `Callable[[int], None]` | it is a callback taking exactly one argument |
| none, or anything else | nothing; the runtime applies Python's rules to be safe |

The union spelling `str | None` means the same as `Optional[str]`. Without a
hint, a default value tells the compiler the same thing: `names=[]` is a list.

Hints are also **checked at the call**, where both sides are known. That turns
a class of run-time surprises into compile errors (§6.8).

### 6.8 Calls are checked

Because every component in the file is known before any body is compiled,
each call is checked against the signature it calls. These are the real
compiler messages:

<!-- snippet compile=tests/fixtures/errors/unknown_prop.py -->
```text
error: `Badge()` has no parameter `color` (it takes: label, tone)
  --> unknown_prop.py:11:25
   |
11 |     return Badge("New", color="green")
   |                         ^
```
<!-- /snippet -->

<!-- snippet compile=tests/fixtures/errors/prop_type.py -->
```text
error: `Badge()` expects `label: str`, found a list
  --> prop_type.py:12:18
   |
12 |     return Badge(tags)
   |                  ^
```
<!-- /snippet -->

<!-- snippet compile=tests/fixtures/errors/callback_arity.py -->
```text
error: callback `on_delete` takes 1 argument(s), found 0
  --> callback_arity.py:8:46
  |
8 |     return button("Delete", on_click=lambda: on_delete())
  |                                              ^
```
<!-- /snippet -->

Also reported, each with a line number: a missing argument, too many
positional arguments, the same prop given twice, elements passed to a value
prop, a lambda passed to a value prop, a state value with the same name as a
prop, a component used inside a value, and parameters we do not support yet
(`*args`, `**kwargs`, positional-only).

### 6.9 Putting a component on the page

Components used to append themselves to a target element. Now that they nest,
building and placing are separate, and the runtime does the placing:

```javascript
import { mount } from "./runtime.js";
import { Tasks } from "./tasks.js";

const unmount = mount(Tasks, document.getElementById("app"));
```

`mount` builds the component inside its own scope, so `unmount()` stops every
effect in the app and removes its nodes. Before this, a top-level component
could not be torn down at all. It also lets JavaScript pass props, as getters,
which is how the 1,000-row test in §2 drives its component.

## 7. Problems found along the way

- **Attributes silently dropped** (§5.2): a Phase 0 shortcut that broke the
  "never silently miscompiled" promise. Found while reading the code.
- **1,000 writes for one selection** (§5.3): found by measuring, not by a
  failing test. Every existing test passed while the page did 500 times the
  necessary work. Hence a new exact-count test.
- **A component with only optional props crashed when called with none**
  (`Counter()` passed no props object). Caught by the first run of the browser
  tests; fixed by giving the generated function a default.
- **The less useful error won.** A lambda with the wrong number of parameters
  was first reported as "must be a lambda calling a setter", because the body
  was checked before the count. Now the parameter count and a callback's
  default are checked first, as written, before anything inside them.

### 7.1 Found by an independent review

After Phase 2 was committed, a separate review of the commit, which compiled
each suspicion and ran it in Chrome, found six more bugs that every test had
passed. All six are fixed, each with a test that fails without the fix:

- **Code after `return`.** With two returns, the compiler rendered the last
  while the list-row check inspected the first, so a non-element row slipped
  through. Python never runs code after `return`, so it is now an error.
- **JavaScript reserved words.** A prop named `extends`, `eval` or
  `interface` produced a module that would not load. The full strict-mode list
  is now renamed, with a `$` suffix: Python names cannot contain `$`, so a
  renamed name can never collide with another one (`new` and `new_` used to).
- **`children=None` rendered the text "None".** An explicit `None` now means
  the same as leaving the argument out, for `children` and for callbacks.
- **An optional callback crashed on click.** `on_click=on_close`, where
  `on_close` defaults to `None`, now means "no handler", as it would for an
  element.
- **`checked` and `value` stopped following state** once the user clicked
  or typed: the browser ignores those attributes after user input. They are
  now written as properties.
- **`Optional[Callable[...]]` was not a callback.** Type hints are now read
  through `Optional` and `| None`.

## 8. How we know it works

The method is Phase 1's: the real compiled output runs in headless Chrome, and
published counts are asserted exactly.

- `tests/browser/components.html` (34 checks) mounts
  `tests/fixtures/components.py` and checks props, defaults, per-instance
  state, `children` (including disposal when hidden), callbacks through two
  components, component rows, dynamic attributes and unmounting. It counts
  elements created during each update, so "updates create nothing" is
  measured, not assumed.
- `tests/browser/selection.html` (11 checks) is the 1,000-row table in §2,
  asserted exactly.
- The Phase 1 suites (56 checks) run unchanged apart from calling `mount`.

As before, we removed the code behind each guarantee and confirmed that a test
turned red:

| Bug introduced on purpose | Caught by |
|---|---|
| Props passed as values, computed once | compiler + browser tests |
| Prop reads not tracked | compiler + browser tests |
| `children` built eagerly by the caller | compiler + browser tests |
| Defaults ignored | compiler + browser tests |
| Dynamic attributes written once, never updated | compiler + browser tests |
| Attribute rewritten even when unchanged | 1,000-row and class-effect tests |
| `False` still sets an attribute | browser attribute tests |
| `mount` without a scope (unmount leaks) | unmount test |
| Type hints ignored | type-hint compiler test |
| Prop types not checked at the call | type-check compiler test |
| Keyword-only parameters bound by position | binding compiler test |
| Non-element component accepted as a list row | row-check compiler test |
| Browser event passed into callbacks | callback compiler test |

All thirteen are caught.

## 9. What it cost

### 9.1 Bundle size

| | Runtime, gzipped | Counter app total, gzipped |
|---|---|---|
| Phase 1 | 4,790 B | 5,167 B |
| Phase 2 | **5,345 B** | **5,711 B** |

Phase 2 added about 550 bytes, for `mount` and `attr` and their comments.
Components themselves add nothing to the runtime: they compile to plain
function calls. The trend Phase 1 warned about continues, and the fix is
unchanged: import only the runtime an app uses, and minify. That is next.

### 9.2 Code

| File | Phase 1 | Now |
|---|---|---|
| `analyse.rs` (the moat) | 943 | 1,548 |
| `codegen.rs` | 360 | 497 |
| `ir.rs` | 312 | 392 |
| `runtime.js` | 434 | 473 |
| compiler tests | 640 | 1,031 |

Most of the analyser's growth is call checking and its error messages. The
code generator grew little, which is the IR doing its job: a component call
turned out to be just another kind of node.

## 10. What this does not prove

**Components cannot be imported from another file yet.** Everything must live
in one `.py` file. A component library needs `from ui import Button`, which
means the compiler must read the other file to check calls against it. The
design allows this (signatures are already collected before bodies), but it is
not built.

**Every row still re-runs when a shared prop changes.** §5.3 keeps the *page*
writes at one or two, but all 1,000 row effects still recompute their class.
That is cheap, but it grows with the list. Solid.js solves this with a
"selector" that wakes only the rows whose answer changes; we may need the
same for very large lists.

**No speed comparison against React has been run** — still. We count DOM
operations, which shows minimal work; it is not a benchmark.

**Constant props cost an effect each** (§6.3).

**Forms are not possible yet.** Handlers cannot read the browser event, so an
`input` cannot report what was typed.

**Bundles keep growing** (§9.1).

The Phase 1 semantic gaps are unchanged: `+` on two values of unknown kind,
floats displayed as JavaScript prints them, and missing dict keys.

## 11. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Import only used runtime functions; minify | Reverses the bundle trend before the component library adds to it. |
| 2 | Components across files | A component library is a separate module by definition. |
| 3 | Event values and form input | The first real app anyone builds has a text box. |
| 4 | Component library | Per our own market analysis, "beautiful by default" is the empty column. |

## 12. Quick reference

```sh
cargo test                                          # 79 compiler tests
./tests/run-browser.sh                              # 101 browser checks
cargo clippy --all-targets                          # lints (clean)
python3 tools/sync-doc-snippets.py docs/PHASE-2.md --check   # doc matches code
./tools/build-pdf.sh                                # rebuild the PDFs
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **Prop** | A value passed into a component: one of its parameters. |
| **Getter** | A function that returns the current value. Props are passed as getters so the child always reads the latest one. |
| **Callback** | A function a parent hands to a child, so the child can report back. |
| **Slot / `children`** | The place in a component where the caller's elements go. |
| **Signature** | A component's name and parameters: what a call is checked against. |
| **Mount** | Putting a component on the page; unmounting takes it off and stops its effects. |
