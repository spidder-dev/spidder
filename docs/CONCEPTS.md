# Concepts — the words spidder uses

spidder borrows React's words where the idea is the same, and uses its own
where React's words would mislead. This page is the whole vocabulary.

## Words we kept

These mean exactly what they mean in React, so we did not rename them:

| Word | Meaning |
|---|---|
| **component** | A function decorated with `@component` that returns a view. |
| **props** | A component's parameters. |
| **children** | The parameter that holds elements a caller passes in. |
| **key** | A list row's identity, so a moved row is kept, not rebuilt. |

## Words that are ours

These name things React does not have, or does differently. Each one
describes something you can see with `spidder explain`.

### Build, not render

A component is **built once**. Its body runs one time to create real page
elements, and never runs again. There is no re-render: when something
changes, no function re-runs and nothing is compared.

This is the difference that the other words follow from. In React, a
component's function runs again on every change and its output is diffed. In
Streamlit, the whole script runs again on every click.

### Live value

A **live value** is anything that can change:

- a component's **state**: `count, set_count = state(0)`
- a **prop**, when the caller passes something that changes
- the **item of a list row**: `t` in `[li(t["text"]) for t in todos]`
- a **computed value**: `total = sum([i["price"] for i in items])` in a
  component body

Anything computed from a live value is live too: `f"Clicks: {count}"`,
`"done" if t["done"] else "open"`, `len(todos)`. You never mark it, wrap it or
list its dependencies; the compiler sees what each expression reads.

### Computed value

A plain assignment in a component body names a value worked out from others:

```python
total = sum([i["price"] * i["qty"] for i in items])
tax = total * 0.2
```

It is recalculated **once** when something it reads changes, before anything
that shows it, and the places that show it are written only if the result is
different. A change to something it does not read costs nothing. It is what
React's `useMemo` is for, without the dependency list.

The body may also work a value out with `+=`, `if`, loops, `try` or
`match`: each such block is one computed value for the names it sets, and
the body still runs once.

### Wire

A **wire** is the compiled link from a live value to the **one thing on the
page it writes**:

- a text node
- a class or other attribute
- which branch of a conditional shows
- which rows a list has
- a child component's prop, which continues as that component's wires

The compiler builds every wire ahead of time. When a live value changes,
its wires are written, and nothing else on the page is touched.

### No reruns

Put together: **a change writes along its wires and nothing re-runs.** That is
the whole update model, and the one-line answer to "how is this different
from Streamlit or React":

| When you click a button | |
|---|---|
| Streamlit | re-runs your whole script |
| React | re-runs the component, and diffs its output |
| **spidder** | writes the wires of the value that changed |

## See your wires

`spidder explain` prints every live value and its wires, with line numbers.
For `examples/toggle.py`:

<!-- snippet explain=examples/toggle.py -->
```text
toggle.py

Toggle (line 5)
  is_open  state, line 6
    → text in <button>                         line 15
    → whether <div> or <p> shows               line 29
    → text in <p>                              line 31  (while <div> shows)
  count  state, line 7
    → text in <p>                              line 31  (while <div> shows)
    → whether <span> or nothing shows          line 37

1 component · 2 live values · 5 wires
9 elements and 4 text nodes are built once and never written again.
When a value changes, only its wires are written. No component re-runs.
```
<!-- /snippet -->

Reading it: clicking "Add one" changes `count`, which writes one text node
(only while the details are open) and may show or hide one `<span>`. Nine
elements have no wires at all: after they are built, nothing writes to them.

It also finds mistakes. A value no wire reads is reported:

```text
  next_id  state, line 50
    · not on the page: only event handlers read it
```

That is fine for a counter you only use to make ids. If you expected to see
it on the page, you know where to look.

The report is read off the same compiled form the JavaScript is generated
from, so it shows what will actually run.

## What we leave out, on purpose

Several React APIs exist only to limit re-running. With nothing to re-run,
spidder does not need them:

| React | Why spidder has no equivalent |
|---|---|
| `useEffect(fn, [deps])` dependency arrays | The compiler finds dependencies itself. A missing or extra entry cannot happen. |
| `useMemo`'s dependency list | A computed value (`total = sum(...)`) knows what it reads. |
| `useCallback`, `React.memo` | They avoid repeating work on re-render. There is no re-render. |
| "rules of hooks" (no hooks in conditions) | They exist because hooks are matched by call order on every re-render. Our body runs once. |

The lifetime functions follow the same rule. `on_mount` and `on_cleanup` run
when a component arrives on the page and when it leaves. `every` and `after`
are timers that stop by themselves when their component leaves. `fetch(url)`
fetches again when what its URL reads changes. None of them takes a
dependency list:

```python
user, loading, error = fetch(f"/api/users/{user_id}")   # refetches when user_id changes
```
