# Phase 3 — Release Builds and Components Across Files

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-3`

This document continues [PHASE-2.md](PHASE-2.md), for the same reader: a
co-founder who knows Python well and has not written Rust. It uses the
vocabulary in [CONCEPTS.md](CONCEPTS.md) (build, live value, wire).

If you read only three sections, read **§2 (the result)**, **§5.3 (why the
minifier cannot break code)** and **§9 (what this does not prove)**.

## 1. What Phase 3 set out to do

Phase 2 ended with two items at the top of its roadmap:

1. **Smaller bundles.** Every app shipped the whole runtime, comments and
   all: about 5.5 KB gzipped, growing with each feature, even for an app
   that uses none of them.
2. **Components across files.** A component library is a separate file by
   definition, and everything still had to live in one `.py` file.

Both are done. The component library itself, the actual product, is now
unblocked.

## 2. The result

| | Before | Now |
|---|---|---|
| Rust tests | 93 | **117** |
| Browser checks | 106 | **233** (every page runs twice: development build and release bundle) |
| Deliberately injected bugs the tests catch | 13 of 13 | **10 of 10** new ones (§8) |

Release bundles against the development build, gzipped. The development build
is the generated modules plus the full runtime, as before:

| App | Development | **Release** | Smaller by |
|---|---|---|---|
| `counter.py` | 5,867 B | **1,420 B** | 76% |
| `toggle.py` | 6,181 B | **1,932 B** | 69% |
| `dashboard.py` (3 files) | 6,502 B | **2,224 B** | 66% |
| `todos.py` | 6,547 B | **3,386 B** | 48% |
| `tasks.py` | 6,768 B | **3,766 B** | 44% |

Apps that use fewer features gain the most, which is the point: an app pays
for what it uses. The counter, which has no conditionals, lists or
attributes, keeps 16 of the runtime's 31 declarations.

## 3. Run it yourself

```sh
cargo test                                             # 117 Rust tests
./tests/run-browser.sh                                 # 233 checks in headless Chrome
cargo run --bin spidderc -- examples/dashboard.py --release   # one bundle
cargo run --bin spidderc -- dev examples/dashboard.py         # three files, live reload
```

## 4. Two kinds of build

| | `spidderc app.py` | `spidderc app.py --release` |
|---|---|---|
| For | working on it | shipping it |
| Output | one `.js` per `.py`, plus the full `runtime.js` | **one file** |
| Runtime | all of it, with comments | only what the app uses |
| Readable in DevTools | yes | not really |
| Imports | real `import` lines between files | none |

The development build is unchanged from Phase 2 for a single file, so
anything built on it, including the website's live demos, keeps working.

## 5. Release bundles

### 5.1 What is in one

The bundle for `counter.py` starts like this; it is the real output, unedited:

<!-- snippet file=dist/release/counter.js start="const __rt=(()=>{" end="^let flushing" -->
```javascript
const __rt=(()=>{
let CURRENT=null;
let OWNER=null;
let CATCHER=null;
const REPORTED=new WeakSet();
const PENDING=new Set();
const PENDING_COMPUTED=new Set();
let flushing=false;
```
<!-- /snippet -->

Three steps produce it:

1. **Tree-shaking.** The runtime is split into its 31 top-level
   declarations. The bundler starts from what the generated code calls
   (`__rt.signal`, `__rt.effect`, `__rt.str`, ...) plus the public API
   (`mount`, `signal`, `effect`), and keeps a declaration only if something
   kept refers to it. The counter keeps `signal` and `effect` but not `each`,
   `when`, `attr`, `eq` or the list-update algorithm.
2. **Scoping.** The runtime, and each file of the app, becomes a function
   that runs once and returns its exports. Names can then never collide: a
   component called `run` cannot clash with the runtime's `run`, and two
   files can both define `Icon`.
3. **Minifying** (§5.3).

### 5.2 One file, still a module

A bundle imports nothing and exports the entry file's components plus
`mount`, `signal` and `effect`. Putting it on a page is the same as before:

```js
import { mount, Counter } from "./counter.js";
mount(Counter, document.getElementById("app"));
```

### 5.3 Why the minifier cannot break code

Minifiers usually rename variables and rewrite expressions, and a minifier
bug becomes a bug in the shipped app that nobody can reproduce from the
source. Ours does much less, on purpose:

- It **removes comments and indentation**, and nothing else. No renaming, no
  rewriting.
- **Wherever the source had a line break, the output keeps one.**
  JavaScript inserts semicolons at some line breaks (`return` followed by a
  new line returns nothing), so keeping every break means the minified code
  is split into statements exactly as the original was.
- Strings, template literals (including the code inside `${...}`) and
  regular expressions are copied byte for byte. Telling a regex `/x/` from a
  division `a / b` is the only subtle part, and is decided by what came
  before it.

What this gives up is size: renaming would save more. But after gzip,
comments and indentation are most of what renaming saves, and the full
runtime shrinks from 5,500 B to 2,608 B gzipped this way alone.

### 5.4 Proving bundles behave the same

Every browser test page now runs **twice**: against the development build,
then against the release bundles. Every check passes in both, including the
exact DOM-operation counts from Phase 2 (one class write when one of 1,000
rows is selected). The stress test of 5,200 random list operations runs
against the minified runtime.

## 6. Components across files

### 6.1 What you write

```python
# ui.py
@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"bg-{tone}-100")
```

```python
# dashboard.py
from ui import Button, Card
from widgets.stat import Stat
```

It is ordinary Python: the same lines run under `python`, type-check in an
editor, and autocomplete. Files are found the way Python finds modules,
from the entry file's folder:

| Import line | File |
|---|---|
| `from ui import Badge` | `ui.py` beside the entry file |
| `from widgets.stat import Stat` | `widgets/stat.py` |
| `from .ui import Badge` | `ui.py` beside the importing file |
| `from ..ui import Badge` | `ui.py` one folder up |
| `from ui import Badge as Label` | the same, called `Label` here |

A module that is not a file there, such as `typing` or `spidder`, is not
ours and is left alone.

### 6.2 What it compiles to

A development build writes one module per file, with real imports, so the
browser's DevTools show each file separately. The real output for
`examples/dashboard.py`:

<!-- snippet file=dist/dashboard.js start="// Generated by spidder" end="widgets/stat.js" -->
```javascript
// Generated by spidder. Do not edit.
import * as __rt from "./runtime.js";
import { Button, Card } from "./parts.js";
import { Stat } from "./widgets/stat.js";
```
<!-- /snippet -->

A release build puts all three files in the one bundle.

### 6.3 Every call is still checked

Phase 2 checked each component call against its signature: unknown or
missing props, wrong types, callback arity, components used as list rows.
That only works if the compiler knows the signature, so **files are compiled
dependencies first**, and each file is checked against the real signatures
of what it imports. Nothing is weaker for being in another file:

<!-- snippet compile=tests/fixtures/errors/imports/app.py -->
```text
error: `ui` defines no `Badg` (it defines: Badge)
  --> app.py:3:16
  |
3 | from ui import Badg
  |                ^
```
<!-- /snippet -->

Also reported, each in the file and at the line responsible:

- a mistake inside an imported file, reported against that file
- a call with a wrong prop, reported at the call
- **circular imports**, with the chain: `a.py → b.py → a.py`
- calling a name imported from a module that could not be found
- an imported name that clashes with a component defined locally

One detail needed care. Whether a component can be a list row depends on
what it returns, and an imported component's `return` refers to names in
*its own* file. So that question is answered once, in the component's own
file, and only the answer travels with the signature.

### 6.4 The tools follow imports

- `spidderc dev` serves every file of the project and reloads when **any**
  of them is saved, not only the entry.
- `spidderc explain` follows a value into components from other files.

## 7. Problems found along the way

- **A browser-test loop that tested nothing new.** The first version of the
  two-pass test script looped over `*.html?release`, but `?` is a wildcard
  in the shell, so that pattern could never match a file. Caught on reading
  it back, before it ran.
- **A test that passed while measuring nothing.** A dev-server test wrote a
  deliberately broken file and then a fixed one, and passed either way. It
  was removed; the test now saves only the change it checks.

## 8. How we know it works

The method is the same as in earlier phases: the real compiled output runs
in headless Chrome, and published numbers are asserted, not described.

- **Release equivalence:** all five browser pages run against both builds
  (§5.4).
- `tests/browser/imports.html` (10 checks, 11 in release mode) mounts a
  three-file fixture with absolute, relative and aliased imports. Rows built
  from a component two files away update in place, and callbacks travel
  back across both files.
- `tests/project.rs` (11 tests) covers resolution rules, aliases, the shared
  file loaded once, and every error above.
- The dev server's tests now include saving an imported file.

Bugs introduced on purpose, each caught:

| Bug introduced on purpose | Caught by |
|---|---|
| Tree-shaker ignores references between declarations | unit tests + every release page |
| Minifier never recognises a regex | minifier unit tests |
| Minifier drops line breaks | minifier unit tests |
| A shared file loaded once per importer | project tests + release page |
| `as` aliases ignored | project tests + imports page |
| Bundle binds imports under their original names | imports page (release) |
| Relative import paths off by one folder | project tests + imports page |
| Imported components lose the "one element" answer | project tests |
| Dev server watches only the entry file | dev-server test |
| Calls not checked against imported signatures | project tests |

Two of the minifier bugs are caught only by its unit tests. The runtime
happens to end every statement with a semicolon and contains no regex with
a space, so neither bug changes its behaviour. The unit tests cover both
cases directly, because the next runtime change may not be so lucky.

## 9. What this does not prove

**Minification is light.** Renaming would make bundles smaller still; we
chose a minifier that cannot change meaning (§5.3). A real minifier could be
added behind a flag later, with the two-build test pages to check it.

**Only components cross files.** A constant, a helper function or a list of
options cannot be imported yet: inside a component, a name must be state, a
prop or a loop variable.

**Imports stay inside the entry file's folder.** `from ..ui import X` that
reaches above it is rejected with a clear error, not followed.

**No packages.** `widgets/__init__.py` and `import widgets` are not
understood; `from widgets.stat import Stat` is.

**Each bundle carries its own runtime.** Two separate bundles on one page
each include one, which is fine for one app per page and wasteful for many.

The earlier gaps still stand: no event values or form input yet, and no
speed comparison against React has been run.

## 10. What it cost

| File | Phase 2 | Now |
|---|---|---|
| `analyse.rs` | 1,548 | 1,770 |
| `codegen.rs` | 497 | 552 |
| `bundle.rs` (new) | — | 259 |
| `minify.rs` (new) | — | 274 |
| `project.rs` (new) | — | 276 |

The runtime did not change at all in this phase. Its size only shrinks now,
per app.

## 11. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Event values and form input | The first real app anyone builds has a text box. |
| 2 | Component library | Now possible: a library is files of components, shipped in the same bundle. |
| 3 | Lifecycle (`on_mount`, `on_cleanup`) without dependency lists | Timers, fetching and subscriptions need a start and an end. |
| 4 | Importing constants and helpers | Real libraries share more than components. |

## 12. Quick reference

```sh
cargo test                                          # 117 Rust tests
./tests/run-browser.sh                              # 233 browser checks (both builds)
spidderc app.py                                     # development build
spidderc app.py --release                           # one minified bundle
spidderc runtime --release                          # the whole runtime, minified
python3 tools/sync-doc-snippets.py docs/PHASE-3.md --check   # doc matches code
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **Release build** | The version you ship: one small file. |
| **Bundle** | Several files of code combined into one. |
| **Tree-shaking** | Leaving out code nothing uses. |
| **Minifying** | Removing what only people need (comments, indentation) to make code smaller. |
| **Entry file** | The file you compile; the files it imports come with it. |
