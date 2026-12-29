# Vendored files

Files from other projects that spidder ships as they are. Each is checked
against its project's published checksum before it is added, and updated
together with the version spidder pins.

| File | What | From | Checksum |
|---|---|---|---|
| `tailwindcss-browser.js` | Tailwind's in-browser compiler, which `spidder dev` serves so the dev page needs no network, and which `spidder build` runs to make the CSS (`src/cli/tailwind/inside.rs`) | `@tailwindcss/browser@4.3.5` on npm, `dist/index.global.js` | the npm tarball matches the registry's `dist.integrity`; this file's SHA-256 is `2d0753619d37bb4452761b874ffc6ae6429e9e051eb26f44c5ac83c7362fc7b1` |
| `tailwindcss-browser-LICENSE` | its licence (MIT) | the same package | |
| `tailwind-classes.txt` | The names of Tailwind's classes, so that `spidder check` can tell a misspelled one (`src/class_names.rs`) | written by `tools/tailwind-classes.mjs`, from `tailwindcss@4.3.5` on npm and spidder's own theme | `node tools/tailwind-classes.mjs --check` |
| `css-properties.txt` | The names of CSS's properties, so that `spidder check` can tell a misspelled one in `style={...}` (`src/style_names.rs`) | written by `tools/css-properties.py`, from `@mdn/browser-compat-data@8.1.14` on npm (CC0) | `tests/browser/styles.html` compares it with Chrome's and Firefox's own |

To update, with `VERSION` in `src/cli/tailwind.rs` changed to match:

```sh
curl -sO https://registry.npmjs.org/@tailwindcss/browser/-/browser-<version>.tgz
# check its sha512 against `dist.integrity` at https://registry.npmjs.org/@tailwindcss/browser/<version>
tar -xzf browser-<version>.tgz
cp package/dist/index.global.js vendor/tailwindcss-browser.js
cp package/LICENSE vendor/tailwindcss-browser-LICENSE
```

A test fails if the file is for a different version than `VERSION`.

A build's CSS is made by three parts of one Tailwind release, so update the
other two with it:

- **The class finder:** set the version in `crates/tailwind-finder/Cargo.toml`
  and `crates/classification-macros/Cargo.toml`, then run
  `python3 tools/tailwind-finder.py`, which copies it.
- **Lightning CSS:** the version in `crates/spidder-compiler/Cargo.toml` must be
  the one Tailwind has: `lightningcss` in the `pnpm-workspace.yaml` of its
  release. npm and crates.io number it differently: the crate's version is in
  `Cargo.toml` at the tag of npm's version in Lightning CSS's repository. The
  steps in `inside.rs` follow Tailwind's `optimize.ts`: see if it changed.

Then set `tailwindcss` in `tests/package.json`, put the checksums of the
release's `sha256sums.txt` in `tests/tailwindcss.sha256`, run
`python3 tools/third-party-licences.py`, write the list of class names again
with `npm ci --prefix tests && node tools/tailwind-classes.mjs`, and compare the
CSS with Tailwind's own program's: `node tests/tailwind.mjs`.
