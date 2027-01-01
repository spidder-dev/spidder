# How the compiler is laid out

A map of `crates/spidder-compiler/src` for someone about to change it. It
assumes you know Python; the little Rust you need to find your way is
explained where it comes up.

## The pipeline

A component file goes through four stages. Each one is a folder or a file,
and each hands the next a plain data structure:

```text
app.py
  │  ruff_python_parser          Python source -> syntax tree (off the shelf)
  ▼
analyse/                         syntax tree -> IR; every decision is made here
  │
  ▼
ir/                              the IR: what each component does, as data
  │
  ▼
codegen/                         IR -> JavaScript; spells out the decisions
  │
  ▼
bundle.rs + minify.rs            release builds only: one minified file,
                                 holding only the runtime the app uses
```

Two rules keep the stages apart, and most review comments come back to them:

1. **The analyser decides; the code generator only spells it out.** Where
   Python and JavaScript disagree (truthiness, `==`, `+`, sorting), the
   analyser records which behaviour applies in the IR, for example
   `CompareOp::DeepEq` or `Expr::Truthy`. If you find yourself checking a
   Python rule in `codegen/`, it belongs in `analyse/`.
2. **The IR is the contract.** `explain`, `lint` and the code generator all
   read the same IR, so the report `spidder explain` prints cannot drift from
   the code that runs. A WASM backend would replace `codegen/` and nothing
   else.

Every error carries a byte offset into the `.py` file (`error.rs`), so it is
reported with the Python line and column. Keep it that way: an error the
user cannot find in their own code is a bug.

## The files

A folder with a `mod.rs` is one Rust module split over several files.
`mod.rs` holds the module's entry points and its main type; the other files
add to it. Items marked `pub(super)` are shared within the folder only.

### `analyse/`: Python to IR

The analyser is one struct, `Analyser` (in `mod.rs`), that walks a
component's syntax tree. Each file adds the methods for one part of Python:

| File | What it handles |
|---|---|
| `mod.rs` | Entry points (`analyse`, `analyse_module`), the `Analyser` struct, local variables in scope, and shared state (`state()` at the top of a file), which every component's analysis starts with |
| `newlines.rs` | A file saved with `\r\n` line endings: its triple-quoted strings hold `\n`, as in CPython, and every byte offset stays as it is in the file |
| `styles.rs` | `style={...}`: a dict that never changes as CSS text; any other goes to `styleText` in `runtime.js`, by the same rules |
| `names.rs` | The names spidder knows: HTML elements, events, supported builtins and methods, `state`/`fetch`/`post` |
| `imports.rs` | `from x import Y` lines, and which components a file can then call |
| `signature.rs` | What each component and helper takes, read before any body, so calls can be checked |
| `component.rs` | A component's body: state, computed values, requests, lifecycle hooks |
| `view.rs` | The view it returns: elements, text, `a if c else b`, list comprehensions |
| `component_call.rs` | Calling another component: arguments checked, `children=` passed as a slot |
| `functions.rs` | Calling a helper function the file defines |
| `statements.rs` | A helper's body: `if`, loops, `try`, `raise`, changes to its own lists and dicts, and Python's scoping (`UnboundLocalError`) |
| `testing.rs` | Test files (`test_*.py`): `def test_...()`, `spidder.testing` calls, `assert` showing both sides, and which helpers wait (async, awaited where called) |
| `router.rs` | `Router({...})`: the table of pages, each path and page checked |
| `events.rs` | `on_click=lambda: ...` and the actions a handler can take |
| `expr.rs` | Expressions: operators, f-strings, builtins, methods, comprehensions |
| `kinds.rs` | The small type inference that decides where Python and JavaScript disagree, and which values are surely floats, so a whole one shows `2.0` |
| `errors.rs` | Error messages that look at what was written to suggest a fix |

### `ir/`: the data between the stages

| File | What it defines |
|---|---|
| `mod.rs` | `ModuleIR` (one file) and `ComponentIR` (one component): state, requests, lifecycle hooks |
| `expr.rs` | `Expr`: every value a view or handler computes, with its Python meaning decided |
| `statement.rs` | `Statement`: a helper's body, one statement at a time |
| `view.rs` | `Node`, the element tree, plus props, handlers and actions |

Everything in `ir/` is re-exported from `ir/mod.rs`, so other code writes
`crate::ir::Expr` whichever file it lives in.

### `codegen/`: IR to JavaScript

| File | What it writes |
|---|---|
| `mod.rs` | One exported function per component, the imports, and the bundled form |
| `view.rs` | DOM construction for each `Node`, and one effect per value that can change |
| `expr.rs` | The JavaScript for each `Expr`, and safe names and strings |
| `statement.rs` | The JavaScript for a helper's statements |

### Projects, builds and the command

| File | What it does |
|---|---|
| `project/mod.rs` | `Project`: an entry file and every file it imports, compiled together |
| `project/loader.rs` | Finds imported files the way Python does, analyses each once, dependencies first |
| `project/class_merging.rs` | Leaves out the runtime's class merging when no caller restyles a component |
| `project/start.rs` | The warning for a page that starts with a component which was probably not meant |
| `project/scripts.rs` | The JavaScript files `@js` functions name: found beside the Python file, with the app's files they import, and copied into the output |
| `library.rs` | Where `spidder.ui` comes from: the installed `spidder-ui` package, else the built-in copy in `library/` |
| `bundle.rs` | Release builds: keeps only the runtime the app calls, wraps each module in its own scope |
| `minify.rs` | Removes comments and indentation, nothing else, so it cannot change behaviour; it keeps source map markers |
| `sourcemap.rs` | Source maps: the code generator marks lines with `/*@offset*/`, and this takes the markers out and builds the map |
| `explain.rs` | `spidder explain`: prints which page writes each value causes, read off the IR |
| `lint.rs` | Warnings for code that runs but probably not as meant (class names Tailwind cannot see) |
| `fields.rs` | The warning for a field a `TypedDict` doesn't have. It reads the Python again, not the IR, across the project's files, and says nothing where it isn't certain |
| `deprecated.rs` | What a later version will take away, one row each, and the warning at every use: names and arguments in the Python, settings, commands, options and environment variables |
| `check.rs` | `Problem`: an error or warning with its file, span and code, as text or JSON, for `spidder check` and editors |
| `error.rs` | Every compile error, its message and its hint |
| `cli/` | The `spidder` command: `new`, `dev` (live-reload server), `build`, `deploy`, `explain`, `check`, `test`, `api`, `docs`, `agents`, and Tailwind |
| `cli/test.rs`, `cli/test.html`, `cli/test-frame.html`, `cli/browser.rs` | `spidder test`: finding test files, compiling them in memory, serving them on 127.0.0.1 to a page that runs each test in a fresh iframe (`test-frame.html`, at a real address so the router works) and posts its result back, and the installed browser it runs in, headless |
| `cli/docs.rs` | `spidder docs`: the README, built into the program, a heading at a time, and each component's signature and docstring from the installed library |
| `cli/agents.rs`, `cli/agents.md` | `spidder agents`, and `spidder new`: the guide for AI tools in a project's `AGENTS.md`, between two comments so that the rest of the file stays |
| `openapi/` | `spidder api`: a FastAPI backend's description, turned into a Python file of types and addresses. The description is not trusted: `mod.rs` says how each part keeps its text out of the code, and `verify.rs` reads the finished file back |
| `../vendor/` | Files from other projects shipped as they are: Tailwind's in-browser compiler, which `spidder dev` serves (see its README for where each comes from) |
| `bin/` | The programs: `spidder`, one line into `cli/`, and `spidderc`, its original name, which only starts the `spidder` beside it, so the package holds the compiler once |
| `runtime.js` | The JavaScript the compiled code calls: signals, effects, lists, Python's rules |
| `testing.js` | The test runtime a compiled test file imports: `render` (at a `url=`), finding elements as a person sees them, actions that wait for the page, `mock_fetch`, which stands in for `fetch` and `XMLHttpRequest` while a test runs, and `run`, which runs one test and reports where it failed. Written beside `runtime.js` only when a build has tests |

`runtime.js` is deliberately one file. Release builds split it into its
top-level declarations and keep only those the app uses (`bundle.rs`), so
its size costs an app nothing. Development builds serve it whole and
commented, which is easiest to read in DevTools.

## Following one feature through

`count + 1` in a click handler:

1. `analyse/events.rs` reads `on_click=lambda: set_count(count + 1)` and
   records `Action::Set`, which sets the `count` signal.
2. `analyse/expr.rs` turns `count + 1` into an `Expr`. `analyse/kinds.rs`
   knows `count` holds an `int` (from `state(0)`), so plain JavaScript `+`
   gives Python's answer and no runtime helper is needed.
3. `codegen/view.rs` writes the listener, and `codegen/expr.rs` writes the
   addition:
   `addEventListener("click", () => set_count((count.get() + 1)))`.
   The text showing `count` gets its own effect, the only code that runs
   when `count` changes.
4. In a release build, `bundle.rs` keeps the runtime functions the app
   calls (`signal`, `effect`, `str`) and drops the rest.

## Where to make a change

| You want to | Change |
|---|---|
| Support another Python builtin or `str` method | A row in `FUNCTIONS` or `METHODS` in `analyse/names.rs`, its function in `runtime.js`, the list in its error in `error.rs`, and cases in `tests/python-semantics.mjs` |
| Support a function or value of Python's standard library (`math.sqrt`, `math.pi`) | A row in `LIBRARY` or `LIBRARY_CONSTANTS` in `analyse/names.rs` and its function in `runtime.js` (a name no other runtime code uses as a word, or the release build keeps it everywhere); a helper in the module's file in `tests/fixtures/parts/` (`maths.py`, `randoms.py`, `jsons.py`, `dates.py`, `counters.py`, `iters.py`, `stats.py`, `patterns.py`) and its cases in `tools/stdlib-oracle.py` |
| Support another HTML element | `ELEMENTS` in `analyse/names.rs` |
| Pass a value to handlers of another event (`on_x=lambda v: ...`) | `VALUE_EVENTS` in `analyse/names.rs`, and `value` in `runtime.js`; any `on_<event>` without one already works |
| Support a new kind of expression | A variant in `ir/expr.rs`, reading it in `analyse/expr.rs`, writing it in `codegen/expr.rs` |
| Support another statement in helpers | A variant in `ir/statement.rs`, reading it in `analyse/statements.rs`, writing it in `codegen/statement.rs`, and cases in `tests/fixtures/parts/logic.py` (then `python3 tools/helpers-oracle.py`) |
| Improve an error message | `error.rs`, and `analyse/errors.rs` if it should quote the code |
| Change how imports are found | `project/loader.rs`: `resolve` (packages' `__init__.py` first), and names a file imports that others import from it |
| Change how requests are made: `fetch`, `post`, `read_text` | `analyse/component.rs` (`fetch`, `send`, `read_text`, `request_keywords`), `fetchJson`, `send`, `retrying`, `streamText`, `streamJsonl`, `recordSets` and `readText` in `runtime.js`, and `tests/browser/fetching.html`, `sending.html`, `resilient.html`, `streaming.html` |
| Change what a release build keeps or how it is minified | `bundle.rs`, `minify.rs` |
| Change `spidder dev`, `build` or `new` | `cli/dev.rs`, `cli/build.rs` (which also removes the last build's files, listed in `.spidder-files`), `cli/new.rs` |
| Change how `spidder deploy` puts a build online | `cli/deploy.rs`: the `gh-pages` commit made with git, and each other host's own tool |
| Change what `spidder check` reports, or its JSON | `cli/check.rs`; a problem's span and JSON in `check.rs`; which errors stop a file in `analyse_module_partly` (`analyse/mod.rs`) |
| Take something away: a name, an argument, a setting, a command or an option | First a row in `DEPRECATED` in `deprecated.rs`, and the CHANGELOG. The row, and the thing itself, go in a later minor version: STABILITY.md says how much later |
| Change how pages are matched, links followed or scroll kept | `router`, `matchRoute`, `followLink`, `goTo`, `showTop` and, for a page loaded anew, `startHistory` in `runtime.js` (back and forward are the browser's), and `tests/browser/embedded.html`; the checks on the table are in `analyse/router.rs`; `--base` and `--host` in `cli/build.rs` |
| Change how `spidder test` finds tests, reports or picks a browser | `cli/test.rs` (`discover`, `Report`, `Keyword` for `-k`); the page that runs the tests is `cli/test.html`, and each test's frame `cli/test-frame.html`; browsers and their flags in `cli/browser.rs` |
| Change the docs `spidder docs` prints | `README.md`; `tests/docs.rs` compiles its examples, and `cli/docs.rs` names the sections left out (`LEFT_OUT`) |
| Change what AI tools are told about spidder | `cli/agents.md`, kept short: details belong in the README, which it points to |
| Change what `spidder api` reads or writes | `openapi/`: `read.rs` (routes), `types.rs` (schemas), `names.rs`, `write.rs` (the file's text) and `verify.rs`, which must allow any new shape; the command is `cli/api.rs`. Then `python3 tools/backend-description.py` writes the test backend's files again (`tests/fixtures/backend/main.py`), which `tests/api.rs`, `tests/python/test_api_file.py` and `tests/browser/backend.html` use |
| Change what a test can do (`spidder.testing`) | `TESTING`, `TEST_METHODS` and `FIND_OPTIONS` in `analyse/testing.rs`, the function in `testing.js`, its declaration in `python/spidder/testing.py`, and cases in `tests/fixtures/testing/` (checked by `tests/browser/testing.html`) |
| Change a component in `spidder.ui` | Not here: [spidder-dev/components](https://github.com/spidder-dev/components), then `tools/sync-components.sh` |

## Checking a change

From the repository root:

```sh
cargo test                  # the Rust tests, in crates/spidder-compiler/tests
./tests/run-browser.sh      # the compiled output in real Chrome, dev and release builds
```

`cargo test` covers the analyser, errors and CLI. The browser suite is what
proves the generated code does the right thing: it runs every fixture in
`tests/fixtures/` against Chrome's DOM, checks Python's answers against
CPython, and counts DOM writes to show that only what changed is written.
Any change to `analyse/`, `codegen/` or `runtime.js` should pass both.
