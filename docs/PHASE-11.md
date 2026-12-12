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

A first version left four gaps, and this phase closes them too:
- an app served from a sub-folder;
- reading the query string and the current path;
- returning to the scroll position on back;
- hosts other than GitHub Pages.

## 2. The result

```python
from spidder import component, Router, navigate, location, div, nav, a, h1, button


@component
def App():
    return div(
        nav(NavLink("Home", "/"), NavLink("People", "/people")),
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
def NavLink(label: str, to: str):
    path, _ = location()
    return a(label, href=to, className="font-semibold" if path == to else "")


@component
def Person(id: str):
    return div(
        h1(f"Person {id}"),
        button("Back to everyone", on_click=lambda: navigate("/people")),
    )
```

`/people/42` shows `Person(id="42")`, and the "People" link is marked.
Clicking it changes the page without reloading. The back button returns to
the person, scrolled where they were.

```sh
spidder build --base /myapp/ --host netlify
```

builds the same app for `example.com/myapp/` on Netlify.

## 3. What you write

| You write | What happens |
|---|---|
| `Router({"/": Home, ...})` | The page whose path matches the URL shows |
| `"/people/<id>": Person` | `<id>` matches one part of the path; `Person` gets it as `id`, a string |
| `not_found=NotFound` | Shown when no path matches; leave it out to show nothing |
| `a("People", href="/people")` | An ordinary link. In an app with a `Router` it changes the page without reloading |
| `navigate("/people/" + id)` | The same, from an event handler |
| `navigate("?q=" + text, replace=True)` | Changes the URL without adding a visit to the history |
| `path, query = location()` | The path within the app, and the query string as a dict, both live |
| `spidder build --base /myapp/` | An app served from `example.com/myapp/` |
| `spidder build --host netlify` | Writes what the host needs to show the app at every path |

There is nothing to import for links: they are plain `a` elements. Links
to other sites, links with `target="_blank"`, downloads, and Ctrl-, Cmd-,
Shift- or middle-clicks are left to the browser, as people expect.
`rel="external"` leaves any link alone.

`base` and `host` can also go under `[tool.spidder]` in `pyproject.toml`.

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
it: **one DOM write**. A new query string works the same way: the page
stays, and only what reads `query` is written. This is the same surgical
update as everywhere else in spidder, and `spidder explain` prints the
wires:

```
App (line 5)
  the URL's path  changes on navigation, line 8
    → which page the Router shows              line 8
    → prop `id` of Person                      line 8  (while `/people/<id>` shows)

NavLink (line 20)
  path  from the URL, line 21
    → class of <a>                             line 22
```

**Back and forward return to where the page was.** The position of each
visit is kept and restored once its page is rebuilt. A new page starts at
the top, or at its `#section`.

**Paths are written the same wherever the app is served.** With
`--base /myapp/`, `"/people"` in the table, `a(href="/people")` and
`navigate("/people")` all mean `/myapp/people`, and `location()` gives
`/people`. A link or image written `/...` gets the folder in front; other
addresses are left alone.

**Leaving a page disposes of it.** Its effects stop and its timers end, as
when a conditional hides a component. Coming back builds it afresh.

**Apps without a `Router` are unchanged.** Every example and test fixture
without one compiles to the same bytes as before, in both builds. The
router's code is left out of their release bundles.

## 5. Problems found along the way

**An app with pages must load its files from its folder.**
`spidder build` wrote `<script src="./app.js">`. Opened at `/people/42`,
the browser looks for `/people/app.js`. An app with a `Router` now loads
`/app.js`, or `/myapp/app.js` with a base. An app without one keeps
`./app.js`, so it still works from any folder.

**No one file suits every host.** A static host has no file at
`/people/42`. GitHub Pages shows `404.html` for a missing path; Netlify
reads a rule from `_redirects`; Surge shows `200.html`. Cloudflare Pages
is the awkward one. It shows `index.html` by itself, but only if there is
**no** `404.html`. And its deploy tool reports the usual `_redirects` rule,
`/* /index.html 200`, as an infinite loop. So `spidder build --host`
writes exactly one host's file, and nothing for Cloudflare. GitHub Pages
stays the default, as before.

**The release bundle shipped the router to apps that don't use it.** The
first version of the scroll code kept a counter named `entries`. The
release bundle keeps a runtime declaration whenever its name appears in
code the app ships, and `Object.entries` is in the dict helpers. So every
app shipped the counter, and every app that fetches data shipped `url` and
`base`. The golden-output check caught it: all 22 release bundles had
changed. The router's names are now ones no other code contains
(`appUrl`, `urlSignals`, `ENTRIES_MADE`), and all 22 are byte-identical
to main again.

**The browser restores scroll before the page exists.** On back, the
browser puts the scroll position back, then the app rebuilds the page.
The new page may not yet be tall enough, so the position is lost. The app
now turns the browser's restoration off and restores the position itself,
after the rebuild.

**A test that couldn't see its own writes.** The first version of the
one-write check found none. Its `MutationObserver` callback had already
taken the records before the test asked for them. The test now collects
them in the callback.

## 6. How we know it works

- `tests/browser/router.html`: 35 checks per build, in dev and release. A
  real app (`tests/fixtures/router.py`) is driven by clicks on links,
  `navigate()` in a handler, `popstate`, and the real back and forward
  buttons. It checks:
    - which page shows, the path, and the history length;
    - that the page node and its state survive a change of `id`, with one
    DOM write;
    - specificity, decoding (`hello%20world`), a broken `%` escape, and
    not-found;
    - `location()`: the query, a repeated key, the active link, and
    `replace=True` leaving the history length alone;
    - the scroll position: top on a new page, restored on back and forward;
    - every kind of link the router must leave alone;
    - that nothing is written after unmounting.
- `tests/browser/router-base.html`: 12 checks per build. The same app
  served from `/app/`:
    - written links, and `navigate()`, stay inside the folder;
    - `location()` leaves the folder off;
    - `/app` without its slash is the app's `/`;
    - a path, and a link, outside the folder are left alone.
- `crates/spidder-compiler/tests/router.rs`: 18 tests for the compiler's
  side: the generated code, `navigate` and `replace=`, `location()` and its
  errors, links and images, every table error above, and that errors point
  at the right line and column.
- `tests/cli.rs`:
    - each `--host` writes its own file and no other;
    - `--base` goes into the page, and a bad one is refused;
    - both settings are read from `pyproject.toml`;
    - an app without pages is built as before.
- `tests/dev_server.rs`: the dev server serves page paths only for an app
  with a `Router`.
- Every earlier test still passes:
    - 224 Rust tests;
    - 963 browser checks, 0 failing;
    - 374/374 CPython answers;
    - 52/52 class merges.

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
| The scroll position is not restored on back | router page (2) |
| Links ignore the app's folder | sub-folder page (10) |
| `replace=True` adds a visit | router page (2) |
| `/app` without its slash is not the app's `/` | sub-folder page (2) |
| A repeated query key gives its last value | router page (2) |
| Links outside the folder are taken by the router | sub-folder page (2) |

## 7. Size

| Release bundle (gzipped) | Bytes |
|---|---|
| `examples/counter.py` (no pages) | 1,571 B, unchanged |
| `examples/tasks.py` (no pages) | 4,014 B, unchanged |
| `tests/fixtures/router.py` (seven pages, `location()`) | 5,031 B |

The routing code measured on its own is **1.9 KB gzipped**. That covers
matching, links, `navigate`, `location()`, the folder and the scroll
positions. Only apps that use pages ship it, and inside a bundle it
compresses a little smaller.

## 8. What this does not prove

**Query values are text you encode yourself.** `navigate("?q=" + text)`
works for plain words, but a value holding `&`, `#` or `+` changes the
meaning of the URL. spidder has no `quote()` yet, and `location()` gives
only the first value of a repeated key.

**Hosts were not deployed to.** Each host's file follows that host's
documentation, and the tests check what is written. No app was put on
GitHub Pages, Netlify, Vercel, Cloudflare or Surge for this phase. Two
caveats from the documentation:
- GitHub Pages serves `404.html` with the status 404, so people see the
  right page but a search engine sees a missing one.
- Vercel reads `vercel.json` only when the built folder itself is deployed
  (`vercel deploy dist`).

**`spidder dev` serves from the root.** `--base` applies to builds; the dev
server always serves the app at `/`.

**Scroll positions survive a reload only through `pagehide`.** They are
kept in `sessionStorage` when the page is left. A browser that ends the
page without `pagehide` loses them, and the page then starts at the top.

**The back button was pressed by `history.back()`, not by a person.** The
test uses the real history and the real `popstate` event, but not the
browser's button.

**One older test fails now and then.** `fetching.html` (in the release
build) sometimes reports an error after unmounting during a full run. It
passed 12 times out of 12 alone. Its bundle is byte-identical to main's,
so this phase didn't cause it. It needs its own look.

The earlier gaps still stand (see [PHASE-10.md](PHASE-10.md) §8).

## 9. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Release 0.6.0 | Pages reach users. |
| 2 | A `quote()` for URLs | Query values with any text in them. |
| 3 | Custom table cells | A badge or a button in a row, not only text. |

## 10. Quick reference

```python
Router({"/": Home, "/people/<id>": Person}, not_found=NotFound)
a("People", href="/people")                     # no reload, back button works
button("Open", on_click=lambda: navigate(f"/people/{id}"))
path, query = location()                        # live: "/people/42", {"q": "ada"}
navigate("?q=" + text, replace=True)            # no new history entry
a("Docs", href="/docs/", rel="external")        # leave this link to the browser
```

```sh
spidder build --base /myapp/ --host netlify     # or in [tool.spidder]
```

New terms: **page** (a component in a `Router`'s table), **param** (a
`<name>` in a path, given to the page as a prop), **base** (the folder an
app is served from).
