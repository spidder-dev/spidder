# Phase 11 — Pages

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `router`

This document continues [PHASE-10.md](PHASE-10.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§4 (what it
promises)** and **§8 (what this does not prove)**.

## 1. What Phase 11 set out to do

Until now a spidder app was one page. Any real app has several: a list and
the page for one item, a settings page, a page for a link someone shared.
Phase 11 adds **pages**: the URL's path decides what shows, links between
pages don't reload, and the back button works.

There were two ways to write it. One gives the app the current path as a
live value and lets it pick a page with the `a if c else b` it already
writes. The other is a **table**: a dict from paths to pages. We chose the
table. It reads as a map of the app, and the compiler can check it.

## 2. The result

```python
from spidder import component, Router, navigate, div, nav, a, h1, button


@component
def App():
    return div(
        nav(a("Home", href="/"), a("People", href="/people")),
        Router(
            {
                "/": Home,
                "/people": People,
                "/people/<id>": Person,
            },
            not_found=NotFound,
        ),
    )


@component
def Person(id: str):
    return div(
        h1(f"Person {id}"),
        button("Back to everyone", on_click=lambda: navigate("/people")),
    )
```

`/people/42` shows `Person(id="42")`. Clicking "People" changes the page
without reloading it. The back button returns to the person.

## 3. What you write

| You write | What happens |
|---|---|
| `Router({"/": Home, ...})` | The page whose path matches the URL shows |
| `"/people/<id>": Person` | `<id>` matches one part of the path; `Person` gets it as `id`, a string |
| `not_found=NotFound` | Shown when no path matches; leave it out to show nothing |
| `a("People", href="/people")` | An ordinary link. In an app with a `Router` it changes the page without reloading |
| `navigate("/people/" + id)` | The same, from an event handler |

There is nothing to import for links: they are plain `a` elements. Links
to other sites, links with `target="_blank"`, downloads, and Ctrl-, Cmd-,
Shift- or middle-clicks are left to the browser, as people expect.
`rel="external"` leaves any link alone.

## 4. What it promises

**The table is checked when the app compiles.** Each mistake is an error on
its line, in Python terms:

```
error: `Person()` has no prop `name` for the path's `<name>` (its props: id)
error: `Person()` needs `id`, but the path `/people` does not give it.
       Add `<id>` to the path, or give `id` a default
error: `<n>` is part of the URL, so it is a string, but `Count()` declares
       `n: int`. Declare it `n: str` and convert it inside, e.g. `int(n)`
error: `/people/<name>` and `/people/<id>` match the same paths, so one of
       them could never show
error: write `Person`, not `Person(...)`: `Router()` builds the page when
       its path is visited, and gives it the path's params as props
```

**The most specific path wins, whatever the order.** Fixed text beats a
param, so `/people/new` can have its own page next to `/people/<id>`. Two
paths that match exactly the same URLs are an error, so the order of the
table never decides anything.

**Moving within one page writes only what changed.** Going from
`/people/1` to `/people/2` does not rebuild `Person`: its state survives,
and the one text node that shows `id` is rewritten. The browser test counts
it: **one DOM write**. This is the same surgical update as everywhere else
in spidder, and `spidder explain` prints the wires:

```
App (line 5)
  the URL's path  changes on navigation, line 8
    → which page the Router shows              line 8
    → prop `id` of Person                      line 8  (while `/people/<id>` shows)
```

**Leaving a page disposes of it.** Its effects stop and its timers end, as
when a conditional hides a component. Coming back builds it afresh.

**Apps without a `Router` are unchanged.** Every example and test fixture
without one compiles to the same bytes as before, in both builds. The
router's code is left out of their release bundles.

## 5. Problems found along the way

**An app with pages must load its files from the site's root.**
`spidder build` wrote `<script src="./app.js">`. Opened at `/people/42`,
the browser looks for `/people/app.js`. An app with a `Router` now loads
`/app.js`. An app without one keeps `./app.js`, so it still works from any
folder.

**Hosts don't know about the app's paths.** A static host has no file at
`/people/42`. `spidder build` now also writes the page as `404.html`, which
GitHub Pages serves for a missing path, and the app then shows the right
page. Other hosts need one rewrite rule (§8). `spidder dev` serves the app
at every path that isn't a file, but only for an app with a `Router`:
elsewhere a mistyped path is still a 404.

**Patterns go into the JavaScript escaped.** `"/people/<id>"` is written
as `"/people/<id>"`, because the compiler escapes `<` in every string so
that a string can never close a `<script>` tag. The runtime reads the same
string, so nothing changes, but it looks odd in the generated code.

**A test that couldn't see its own writes.** The first version of the
one-write check found none. Its `MutationObserver` callback had already
taken the records before the test asked for them. The test now collects
them in the callback.

## 6. How we know it works

- `tests/browser/router.html`: 25 checks per build, in dev and release. A
  real app (`tests/fixtures/router.py`) is driven by clicks on links,
  `navigate()` in a handler, `popstate` and the real back button. It
  checks:
  - which page shows, the path, and the history length;
  - that the page node and its state survive a change of `id`, with one
    DOM write;
  - specificity, decoding (`hello%20world`), a broken `%` escape, and
    not-found;
  - every kind of link the router must leave alone;
  - that nothing is written after unmounting.
- `crates/spidder-compiler/tests/router.rs`: 14 tests for the compiler's
  side: the generated call, `navigate`, every error above, and that errors
  point at the right line and column.
- The build writes `404.html` and root paths for an app with pages, and
  neither for an app without (`tests/cli.rs`). The dev server serves page
  paths only for an app with a `Router` (`tests/dev_server.rs`).
- Every earlier test still passes: 217 Rust tests; 919 browser checks, 0
  failing; 374/374 CPython answers; 52/52 class merges.

Bugs introduced on purpose, one at a time, each of which a test had to
catch:

| Bug introduced on purpose | Caught by (checks failing, both builds) |
|---|---|
| Rebuild the page when only a param changes | router page (8) |
| The first matching path wins, not the most specific | router page (2) |
| `target="_blank"` links are taken by the router | router page (4) |
| The back button is ignored | router page (8) |
| Params are not decoded | router page (4) |
| Ctrl-clicks are taken by the router | router page (4) |

## 7. Size

| Release bundle (gzipped) | Bytes |
|---|---|
| `examples/counter.py` (no pages) | 1,571 B, unchanged |
| `examples/tasks.py` (no pages) | 4,014 B, unchanged |
| `tests/fixtures/router.py` (six pages) | 3,565 B |
| The same app with its pages picked by conditionals instead | 2,335 B |

So pages cost about **1.2 KB gzipped**, once, for the matching, the link
handling and `navigate`.

## 8. What this does not prove

**The app must be at the site's root.** An app with a `Router` served from
a sub-folder (`example.com/app/`, or a GitHub Pages project site at
`user.github.io/repo/`) does not work yet: its paths and files would need
the folder's name in front.

**Hosts other than GitHub Pages need a rewrite rule** sending every path to
`index.html`, as any single-page app does (Netlify: `/* /index.html 200`
in `_redirects`). GitHub Pages serves `404.html` with the status 404, so
the page shows, but a search engine sees a 404.

**No query string, and no current path.** A page cannot read `?q=` yet. It
also cannot read the current path, which a nav bar needs to mark the
active link. Both are small additions to the same signal.

**Scrolling back is the browser's.** Going to a page scrolls to the top,
or to its `#section`. Going back relies on the browser's own scroll
restoration, which is not tested. The page is rebuilt when `popstate`
fires, and whether the browser has already tried to restore the position
by then is not something we have checked, so a long page may not land
where it was.

**The back button was pressed by `history.back()`, not by a person.** The
test uses the real history and the real `popstate` event, but not the
browser's button.

The earlier gaps still stand (see [PHASE-10.md](PHASE-10.md) §8).

## 9. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Release 0.6.0 | Pages reach users. |
| 2 | The current path and the query string | Active links, search pages. |
| 3 | Custom table cells | A badge or a button in a row, not only text. |

## 10. Quick reference

```python
Router({"/": Home, "/people/<id>": Person}, not_found=NotFound)
a("People", href="/people")                     # no reload, back button works
button("Open", on_click=lambda: navigate(f"/people/{id}"))
a("Docs", href="/docs/", rel="external")        # leave this link to the browser
```

New terms: **page** (a component in a `Router`'s table), **param** (a
`<name>` in a path, given to the page as a prop).
