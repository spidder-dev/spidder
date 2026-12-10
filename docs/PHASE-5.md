# Phase 5 — Installing spidder, and Tailwind with Nothing to Set Up

**Status:** complete · **Repo:** `TheCodeHeist-Coder/spidder` (private) · **Branch:** `phase-5`

This document continues [PHASE-4.md](PHASE-4.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§5 (Tailwind)**
and **§9 (what this does not prove)**.

## 1. What Phase 5 set out to do

Until now spidder was a repository: to use it, you cloned it and built the
compiler with Rust. Phase 4's library also left a gap. Its components are
styled with Tailwind, which the dev server loads from a CDN, but a
production build had no CSS at all.

This phase makes spidder something a Python developer installs and uses
without reading its source:

1. **Packaging:** `pip install spidder` gives the compiler and the Python
   package, with no Rust needed.
2. **Commands:** `spidder new`, `spidder dev`, `spidder build`.
3. **Tailwind, automatically:** a production build includes the CSS, and
   the developer installs nothing for it.

## 2. The result

The whole experience, verified in a clean virtualenv that had only the built
wheel installed:

```sh
pip install spidder          # once it is on PyPI; see §7
spidder new shop
cd shop
spidder dev                  # http://127.0.0.1:8000, live reload
spidder build                # dist/, ready to upload anywhere
```

```text
Built dist/ from app.py:
  app.js (10.7 KB, 3.1 KB gzipped)
  styles.css (11.0 KB)
  index.html
```

That `dist/` folder opened in a browser, with **no CDN**: every style comes
from the 11 KB `styles.css` the build made:

![The starter app, built for production: a card with a text field and a button, fully styled](images/phase-5-built.png)

| | Before | Now |
|---|---|---|
| Rust tests | 131 | **147** |
| Browser checks (both builds) | 307 | 307 |
| Deliberately injected bugs the tests catch | 8 of 8 | **7 of 7** new ones (§8) |
| Installs with `pip` | no | **yes** (wheel and source package build and install) |

## 3. The project `spidder new` makes

```text
shop/
├── app.py              the app: uses spidder.ui and a component of its own
├── components/
│   └── greeting.py     imported by app.py
├── public/             images and other files, copied into the build as they are
├── pyproject.toml      the project's name, and which file is the app
└── .gitignore
```

It is deliberately small. There is no `node_modules`, no `package.json` and
no bundler configuration, only the files a Python developer already
recognises. A single `app.py` with no project around it still works too:
`spidder dev app.py`.

`pyproject.toml` holds the one setting spidder needs:

```toml
[tool.spidder]
entry = "app.py"
```

`spidder dev` and `spidder build` use it when no file is named.

## 4. The commands

| Command | Does |
|---|---|
| `spidder new <folder>` | creates the project above |
| `spidder dev` | serves the app with live reload; serves `public/` too |
| `spidder build` | writes `dist/`: `index.html`, one minified bundle, Tailwind's CSS, and `public/` |
| `spidder explain` | prints each value's wires (Phase 3's tool) |
| `spidder app.py` | the original one-file form, unchanged |

The compiler is installed as both `spidder` and `spidderc`, its original
name, so nothing written for earlier phases breaks.

## 5. Tailwind with nothing to set up

### 5.1 The problem

Tailwind's class names do nothing on their own: a page needs Tailwind's CSS.
In development, spidder loads Tailwind from a CDN into the browser, which
generates CSS on the fly. That is fine while working and wrong for
production: it makes every visitor download Tailwind's engine, the page
flashes unstyled, and the site depends on a third party's CDN. Production
needs a CSS file made ahead of time, holding only the classes the app uses.

### 5.2 What `spidder build` does

Tailwind publishes a **standalone program** per platform, with no Node
needed. The first time `spidder build` needs it:

1. it downloads Tailwind **4.3.5** for this platform, about 100 MB, once;
2. it checks the file's **SHA-256** against the checksum Tailwind
   publishes, which is built into spidder, so a corrupted or tampered
   download is **deleted, never run**;
3. it keeps it in the user's cache folder (`~/.cache/spidder` on Linux).

Every later build reuses it, offline: a cached build took 0.18 seconds.

It then runs Tailwind on the **release bundle**. The bundle already holds
every class name the app can use, the component library's included, and
nothing else, so the CSS covers exactly what the app needs.

### 5.3 Why pin a version

A build made today and one made next year, from the same code, produce the
same CSS. Updating Tailwind is a deliberate change to spidder: a new version
number and new checksums, checked against two sources (the release's
`sha256sums.txt` and GitHub's own record of each file).

### 5.4 Escape hatches

| Want | Do |
|---|---|
| Use a Tailwind you already have | `SPIDDER_TAILWIND=/path/to/tailwindcss spidder build` |
| No Tailwind at all (your own CSS) | `spidder build --no-css` |
| Keep the download somewhere else | `SPIDDER_CACHE_DIR=/some/folder` |

### 5.5 A warning for the one mistake that bites

Tailwind finds class names by reading text. A class assembled while the app
runs, `f"bg-{tone}-100"`, never appears whole, so it gets no CSS: it works in
`spidder dev` and looks wrong in production, the worst place to find out.
The compiler can see this, so `spidder build` and `spidder dev` now warn:

```text
warning: app.py:4: a class name in `App` is put together from pieces (`bg-`...),
so Tailwind cannot find it and a production build will have no CSS for it.
Write each class whole, e.g. `"bg-green-100" if ok else "bg-red-100"`
```

Joining whole words, `"rounded " + ("bg-green-100" if ok else "bg-red-100")`,
is fine and not warned about.

## 6. The package

`pip install spidder` installs one wheel holding:

| Part | What it is |
|---|---|
| `spidder/` (Python) | `component`, `state`, the elements, and `spidder.ui`: for editors and autocomplete |
| `spidder`, `spidderc` | the compiler, a native program: no Rust needed |

The wheel is 2.7 MB. Tailwind is **not** in it: it is fetched on first build
(§5), so people who never run a production build never download it.

Two things were verified by building, not assumed:

- **The wheel installs and works** in a clean virtualenv: `spidder new`,
  `build`, `explain`, and `import spidder.ui`.
- **The source package builds.** On platforms without a ready-made wheel,
  pip compiles the source package itself. The compiler embeds the library
  file from outside its own folder, which can break a source package; it was
  built from the source package to check.

## 7. Publishing: what is ready, and what only you can do

`.github/workflows/release.yml` builds wheels for Linux (x86-64 and ARM),
macOS (Intel and Apple Silicon) and Windows, plus the source package. Each
wheel is installed and smoke-tested on its own platform where the runner
can. When a version tag is pushed, it publishes to PyPI.

It publishes with **trusted publishing**: PyPI checks that the upload comes
from this repository's workflow, so no password or token is stored anywhere.

What only the account owner can do:

1. **Claim the name** by uploading the first release (`0.1.0a1`, an alpha).
   PyPI has no reservations; the first upload owns the name.
2. Add the repository as a **trusted publisher** in the project's PyPI
   settings (owner, repository, `release.yml`, environment `pypi`).
3. Push a tag: `git tag v0.1.0a1 && git push origin v0.1.0a1`.

**The workflow has not run yet.** It was written for this phase and checked
for valid syntax, but GitHub Actions has not executed it. Its first run
should be by hand (Actions → release → Run workflow), which builds and tests
everything without publishing.

## 8. How we know it works

- `tests/cli.rs` (8 tests) drives the real `spidder` command: `new`, a
  build from inside the new project with no arguments, `--no-css`, the
  entry read from `pyproject.toml`, the class-name warning, and the
  original one-file form. Tailwind is a stand-in script there, so these run
  offline in milliseconds and check what spidder asks Tailwind for.
- The real download, checksum and CSS were checked by hand, and the result
  screenshotted (§2).
- The checksum logic has its own tests, including that a mismatched download
  is deleted, and the SHA-256 code is checked against the standard's test
  vector.
- The dev server's tests now include `public/`, with paths that try to
  escape it.

Bugs introduced on purpose:

| Bug introduced on purpose | Caught by |
|---|---|
| A download with the wrong checksum is kept | checksum test |
| Tailwind scans the whole folder, not just the bundle | CLI build test |
| Hidden files (`.gitkeep`) copied into the build | CLI build test |
| `entry` in `pyproject.toml` ignored | CLI entry test |
| The page does not link the CSS | CLI build test |
| Class pieces after a value are not warned about | lint test |
| The dev server serves files outside `public/` | dev-server test, **after a fix to the tests** |

The last one **first went undetected**. The dev server rejects `..` in a
path before it ever checks which folder a file is in, so every escape
attempt in the tests was stopped by the first check, and removing the second
changed nothing visible. The second check matters for **symbolic links**: a
link inside `public/` pointing at the app's source passes the first check.
The tests now include exactly that.

## 9. What this does not prove

**spidder is not on PyPI yet.** Everything is ready except the upload, which
needs the account owner (§7).

**The release workflow has never run.** It is written and its syntax is
checked; its first real run will be the test.

**The wheel built here installs only on recent Linux** (its tag says glibc
2.39). That is expected for a local build. The workflow builds on an old base
(`manylinux`), so release wheels install widely.

**The first production build downloads about 100 MB**, and needs `curl` and
a connection. After that it is offline. `SPIDDER_TAILWIND` covers machines
that cannot download.

**The dev server still uses Tailwind's CDN**, so development needs a
connection, and a class that only works through the CDN (one assembled from
pieces) works in development and not in production. The new warning (§5.5)
is the guard for that.

**No `spidder deploy`.** `dist/` is ready for any static host, but uploading
it is up to you.

## 10. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Publish `0.1.0a1` | Claims the name; lets anyone try it with one command. |
| 2 | Lifecycle (`on_mount`, `on_cleanup`) without dependency lists | Timers, fetching and subscriptions need a start and an end. |
| 3 | Fetching data | Most real apps show data from a server. |
| 4 | Dev server with real Tailwind, offline | Development and production then style identically. |

## 11. Quick reference

```sh
spidder new myapp && cd myapp
spidder dev                         # live reload
spidder build                       # dist/ for production
spidder build --no-css              # without Tailwind
SPIDDER_TAILWIND=/path spidder build  # your own Tailwind

cargo test                          # 147 Rust tests
./tests/run-browser.sh              # 307 browser checks
maturin build --release             # the wheel, into target/wheels/
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **Wheel** | The file `pip` installs: here, the Python package plus the compiler. |
| **Source package (sdist)** | The source code, which `pip` compiles where no wheel fits. |
| **PyPI** | The Python Package Index, where `pip install` downloads from. |
| **Checksum (SHA-256)** | A fingerprint of a file; a changed file has a different one. |
| **Trusted publishing** | PyPI accepting uploads from a named GitHub workflow, without a stored password. |
| **Static host** | Any service that serves files as they are: the only kind a spidder app needs. |
