# Phase 6 — Lifetime and Data

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-6`

This document continues [PHASE-5.md](PHASE-5.md), for the same reader: a
co-founder who knows Python well and has not written Rust. It uses the
vocabulary in [CONCEPTS.md](CONCEPTS.md) (build, live value, wire, no
reruns).

If you read only three sections, read **§2 (the result)**, **§5 (fetch)** and
**§9 (what this does not prove)**.

## 1. What Phase 6 set out to do

After Phase 5, anyone could `pip install spidder`, but an app could only show
what it held in its own state. Nearly every real app needs one of two things
spidder could not do:

1. **Do something over time:** start a timer, run setup when something
   appears, tidy up when it goes.
2. **Load data from a server:** the most common thing apps do.

Both are done, and both keep the project's main promise: **no dependency
lists**. The compiler already knows what every value depends on, so nothing
here asks you to list it.

## 2. The result

```python
@component
def Member(member_id: int):
    member, loading, error = fetch(f"/team/{member_id}.json")
    ...

@component
def Clock():
    seconds, set_seconds = state(0)
    every(1, lambda: set_seconds(seconds + 1))
    ...
```

`Member` refetches by itself whenever `member_id` changes; `Clock`'s timer
stops by itself when the clock leaves the page. Neither needs a dependency
list, and neither can leak.

| | Before | Now |
|---|---|---|
| Rust tests | 147 | **153** |
| Browser checks (both builds) | 307 | **395** |
| Deliberately injected bugs the tests catch | 7 of 7 | **10 of 10** new ones, after fixing four test gaps (§8) |

## 3. Run it yourself

```sh
spidder dev examples/team.py          # a list from a server, a clock, details on click
cargo test                            # Rust tests
./tests/run-browser.sh                # browser checks, both builds
```

## 4. Lifetime functions

### 4.1 What you write

Four functions, used as statements in a component's body:

| Function | Runs |
|---|---|
| `on_mount(lambda: ...)` | once, after the component is on the page |
| `on_cleanup(lambda: ...)` | when it leaves the page |
| `every(seconds, lambda: ...)` | repeatedly, while it is on the page |
| `after(seconds, lambda: ...)` | once, `seconds` after it appears, unless it leaves first |

A component "leaves the page" when a conditional hides it, a list removes its
row, or the app is unmounted. That is the ownership model from Phase 1: each
of these registers with the part of the page that built it, and is stopped
with it.

### 4.2 Why timers are tied to their component

In most frameworks, a timer is something you start and must remember to stop.
Forgetting is a classic bug: a component that left long ago keeps ticking,
writing to state nobody shows. Here, `every` and `after` *belong* to their
component. They start when it appears and stop when it leaves, with no code
of yours involved. There is nothing to forget.

### 4.3 When `on_mount` runs

`on_mount` runs after the component has been built **and inserted**, so the
page already contains it; the tests check that. If the component is removed
before that moment, `on_mount` does not run, and neither do its timers.

`on_cleanup` runs for anything that was built, mounted or not, as in
Solid.js: whatever a component set up is always torn down.

## 5. `fetch`

### 5.1 What you write

```python
users, loading, error = fetch("/api/users")
user, loading, error, reload = fetch(f"/api/users/{user_id}")
```

| Name | Is |
|---|---|
| `data` | the parsed JSON (or the text, for a text response); `None` until it arrives |
| `loading` | `True` while a request is out |
| `error` | a message when it fails, e.g. `"404 Not Found"`; otherwise `None` |
| `reload` (optional) | a function that fetches again, for a "Reload" button |

`reload` can be called in a handler, `lambda: reload()`, or passed on as a
callback, `Button("Reload", on_click=reload)`.

### 5.2 Fetching again, with no dependency list

The URL is a live value. When it reads state, as `f"/api/users/{user_id}"`
reads `user_id`, the compiler wires it like any other live value: changing
`user_id` fetches again. React needs `useEffect(() => ..., [userId])` for
this, and a forgotten entry in that list is a bug that only shows at run
time. Here the dependency comes from the code itself, so it cannot be wrong.
`spidder explain` shows it as a wire:

```text
  user_id  state, line 5
    → the URL `user` fetches                   line 11
```

### 5.3 The three things that go wrong with fetching, handled

| Problem | What spidder does |
|---|---|
| **Out-of-order answers.** You pick user 1, then user 2; user 1's slow answer arrives last and shows the wrong person. | The superseded request is cancelled, and any answer to it is ignored. Only the newest request can write. |
| **Leaving mid-request.** The component is closed while its data is still loading. | The request is cancelled when the component leaves, and nothing is written afterwards. |
| **Not ready to fetch yet.** The URL depends on something not chosen yet. | A URL of `None` fetches nothing: `fetch(f"/u/{id}" if id else None)`. |

Two changes in one click make one request, for the final URL: state changes
are applied together, so the URL is read once.

## 6. `spidder explain` knows about both

Values filled in by `fetch` are labelled **fetched**, a fetch's URL shows as a
wire (so you can see what triggers a refetch), and values read only by
lifetime functions are reported like values only handlers read.

## 7. Problems found along the way

- **The browser tests had to move to a real server.** Browsers refuse `fetch`
  from `file://` pages, and testing slow and failing responses needs a server
  that can be slow and fail on purpose. `tests/serve.py` serves the
  repository plus a few test endpoints, and every page now loads over
  `http://`, as a real app would. All existing checks passed unchanged.
- **The library's `Button` stretched across a column.** Seen in the
  `team.py` screenshot, not by a test: a column stretches its children. It
  now takes the width of its label.
- **Four gaps in the new tests**, found by injecting bugs; see §8. Two came
  from how headless Chrome keeps time.
- **The README taught the mistake Phase 5 warns about.** Its dynamic-class
  example built a class name from pieces, `f"text-{tone}-600"`, which gets no
  CSS in production. It now uses whole class names.

## 8. How we know it works

- `tests/browser/lifecycle.html` (19 checks) mounts components whose
  lifetime functions call back into the test page, recording exactly when
  each runs: `on_mount` after the component is on the page; a timer running,
  then stopped when its component is hidden (live intervals are counted);
  `after` firing once, and never for a component that left first;
  `on_cleanup` for hidden components and removed rows; everything cleaned up
  on unmount.
- `tests/browser/fetching.html` (27 checks) runs against `tests/serve.py`:
  JSON, lists, text, a 404, refetching when state changes, one request for
  two changes in one click, a slow answer that must not overwrite a newer
  one, `reload`, a `None` URL, and cancelling on unmount.
- Both run against the development build and the release bundle.
- Compiler tests cover the generated code and every new error message.

Bugs introduced on purpose:

| Bug introduced on purpose | Caught by |
|---|---|
| `on_mount` runs while the component is still being built | lifecycle page |
| `on_cleanup` never registered | lifecycle page |
| `every()` keeps running after its component left | lifecycle page |
| `after()` fires for a component that already left | lifecycle page, **after a fix to the tests** |
| A stale answer overwrites a newer one | fetching page, **after two fixes to the tests** |
| Superseded requests are not cancelled | fetching page, **after a fix to the tests** |
| The URL is read once, so changes do not refetch | fetching page |
| A `None` URL is fetched anyway | fetching page, **after a fix to the tests** |
| HTTP errors are treated as data | fetching page |
| Lifetime statements are not emitted | compiler tests |

Four bugs **first went undetected**, each because of a gap in the tests:

- **`after()` for a component that already left.** The test removed the
  component only after its timer had started, which checks that the timer
  is cleared, not the check that it never starts. A new test unmounts a
  component before it finishes mounting; neither `on_mount` nor its timers
  may run.
- **A `None` URL fetched anyway.** The bug made the browser request a URL
  literally called `null`, which failed with a 404 and left the screen
  looking the same. The test now asserts exactly which requests are made.
- **Stale answers, and cancelling, had never been tested at all.** This is
  the instructive one. Headless Chrome runs the tests on *virtual time*, and
  holds timers while a request is in flight. A test that clicked "slow",
  waited 30 ms and clicked "fast" therefore did not click "fast" until the
  slow request had *finished*: the two requests never overlapped, and the
  race the tests were named after never happened. Cancelling an
  already-finished request still reports "aborted", so the check passed. The
  tests now wait only for spidder's own update (a microtask, which does not
  move virtual time), assert that the slow request is still out when the
  fast one starts, and wait for the slow request itself to finish before
  checking the screen. One more test makes cancelling ineffective on
  purpose, so the second safeguard, ignoring old answers, is tested on its
  own.

## 9. What this does not prove

**Only reading.** `fetch` makes GET requests. Sending data (a form posting to
a server: POST, PUT, DELETE) is not supported yet.

**No retries, caching or sharing.** Two components fetching the same URL make
two requests, and a failed request is not retried. `reload` is the manual
way to try again.

**Requests are plain.** There is no way yet to add headers (for example an
authorisation token) or credentials options.

**Timers use the browser's.** `every(1, ...)` asks for once a second; a
background tab may run it less often, as browsers do.

The earlier gaps still stand: only components cross files, the dev server
needs a connection for Tailwind, and no speed comparison against React has
been run.

## 10. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Sending data: `post`, `put`, `delete` | Forms that save, not just show. |
| 2 | Headers and credentials for requests | Talking to APIs that need sign-in. |
| 3 | More of the library: dialog, menu, table | The components people look for next. |
| 4 | Importing constants and helpers | Real apps share more than components. |

## 11. Quick reference

```python
on_mount(lambda: ...)                 # once, on the page
on_cleanup(lambda: ...)               # when it leaves
every(1, lambda: ...)                 # every second, while on the page
after(3, lambda: ...)                 # once, after 3 seconds
data, loading, error = fetch(url)     # url may read state: it refetches
data, loading, error, reload = fetch(url)
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **Lifetime** | From when a component appears on the page to when it leaves. |
| **Mount / cleanup** | Appearing on the page / leaving it. |
| **Fetch** | Asking a server for data over HTTP. |
| **Stale response** | An answer to a request that has since been replaced by a newer one. |
| **Abort** | Cancelling a request that is still out. |
