# Versions and stability

What a spidder version number promises: which changes can come in which
release, and what stays the same so an app keeps working when you upgrade.

## Now: before 1.0

spidder is pre-alpha. Until 1.0:

- **An app that works gets a warning before anything stops it.** See
  [Warn first](#warn-first).
- **A minor release (0.15 → 0.16)** can change what an app means or
  rejects, after that warning. Each such change is listed under **Changed**
  in [CHANGELOG.md](CHANGELOG.md), with what to write instead.
- **A patch release (0.15.0 → 0.15.1)** fixes bugs and security problems,
  and can add to a feature that is still being built. It does not take
  anything away.
- Fixes, including security fixes, go into the newest release only (see
  [SECURITY.md](SECURITY.md)).

Pin a minor version in production (`spidder>=0.15,<0.16`) and read the
CHANGELOG before moving to the next.

### Warn first

Sometimes a later version has to refuse something that works today, or give
it another meaning. Then it goes in two steps:

1. **A release warns.** `spidder check`, `dev` and `build`, and your editor,
   show the line and what to write instead. The app builds and runs as
   before. The CHANGELOG lists the warning.
2. **A later minor release changes it,** at least 30 days after the release
   that warned.

For example, `Stat(label="Orders", value=count)` with a number for `count`
works, though `value` is a `str`. 0.24.1 could have refused it. It warns
instead, says to write `str(count)`, and shows the number as before.

A warning does not always mean that something will stop. If it will, the
warning or the CHANGELOG says so.

Three things can change without a warning first:

- **A security problem.** It is fixed at once.
- **A bug where spidder does something other than Python does,** or shows
  something wrong: see [Bugs that change behaviour](#bugs-that-change-behaviour).
- **Code that builds but can't do what it says.** `on_clik=` on a button
  built, and its handler never ran. An error only says so sooner.

If spidder can't see from the code that an app relies on something, it can't
warn. Such a change waits for a minor release, and the CHANGELOG says what to
look for.

## From 1.0

spidder follows [semantic versioning](https://semver.org): a change that
can break an app that works waits for the next major version (2.0). Minor
versions (1.1, 1.2) add things; patch versions (1.0.1) fix bugs.

### What stays the same within 1.x

- **The Python you write.** Everything the compiler accepts in 1.0 keeps
  compiling, and keeps doing what it did, in every 1.x release. The subset
  only grows.
- **The names you import:** everything `spidder`, `spidder.ui` and
  `spidder.testing` export, with their arguments and props. New ones may be
  added. A new optional argument may be added at the end.
- **The commands:** `spidder new`, `dev`, `build`, `check`, `test`,
  `explain` and `lsp`, with their options and exit codes, and the
  `[tool.spidder]` settings in `pyproject.toml`.
- **Output that tools read:** `spidder check --json` and
  `spidder explain --json` give `"version": 1`. Within it, fields may be
  added but none are removed or renamed. A change that tools must adapt to
  comes with `"version": 2`.
- **Problem codes**, such as `unknown-name` and `no-such-component`, which
  editors and scripts match on. The message wording may improve.
- **Embedding from JavaScript:** a release bundle's `mount`, `signal` and
  `effect`.

### What may change in any release

- **The JavaScript spidder writes:** its shape, names and size, the
  runtime's internals (`__rt.*`), how source maps are laid out, and the dev
  server's own URLs. Nothing outside spidder should depend on them. This is
  what lets the compiler get faster and smaller, and later emit
  WebAssembly, without a major version.
- **Warnings.** `spidder check` may warn about code it did not warn about
  before. A new error for code that compiled is a breaking change, unless
  the code was compiled wrong (see below).
- **Messages:** the wording of errors, warnings and the CLI's output.

### Bugs that change behaviour

When spidder does something different from what Python does with the same
code, that is a bug, and a minor or patch release may fix it, even if an app
relied on it. The CHANGELOG lists each such fix under **Fixed**, saying
what changed.

### Taking something away

Before anything in the list above is removed or changed in 2.0, a 1.x
release deprecates it. `spidder check` and `spidder build` then warn
wherever it is used, naming what to use instead. It keeps working for at
least two minor releases and three months after that warning ships.

### Platforms

- **Python:** the versions `requires-python` in `pyproject.toml` names
  (3.10 and later today). Support for a version ends no earlier than
  Python's own end of life for it, and only in a minor release that says
  so.
- **Systems:** wheels for Linux (x86-64, ARM64), macOS (Intel, Apple
  silicon) and Windows (x64).
- **Browsers:** the tests run in current Chrome, Firefox and WebKit
  (Safari's engine) on every change. The aim is the current and previous
  major version of Chrome, Edge, Firefox and Safari; older versions are not
  tested. Edge is built on Chrome, and every browser on iPhone and iPad
  runs on WebKit, so these four engines cover most visitors. Other
  browsers built on Chrome usually work, but are not promised.

### Tailwind

spidder ships a pinned Tailwind CSS. A Tailwind release that changes what
existing class names mean waits for a spidder major version.

## What 1.0 waits for

- A deprecation warning in the compiler. It does not exist yet, and the
  promise above needs it.
- One reference that lists every public name, command, setting and problem
  code covered above.
- Tests in the previous major version of each browser named above, so that
  part of the browser promise is checked rather than aimed at.
- No breaking change planned: the known gaps in the README's
  [Status](README.md#status) are all additions, not changes to what exists.
