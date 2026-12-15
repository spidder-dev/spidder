# Vendored files

Files from other projects that spidder ships as they are. Each is checked
against its project's published checksum before it is added, and updated
together with the version spidder pins.

| File | What | From | Checksum |
|---|---|---|---|
| `tailwindcss-browser.js` | Tailwind's in-browser compiler, which `spidder dev` serves so the dev page needs no network | `@tailwindcss/browser@4.3.5` on npm, `dist/index.global.js` | the npm tarball matches the registry's `dist.integrity`; this file's SHA-256 is `2d0753619d37bb4452761b874ffc6ae6429e9e051eb26f44c5ac83c7362fc7b1` |
| `tailwindcss-browser-LICENSE` | its licence (MIT) | the same package | |

To update, with `VERSION` in `src/cli/tailwind.rs` changed to match:

```sh
curl -sO https://registry.npmjs.org/@tailwindcss/browser/-/browser-<version>.tgz
# check its sha512 against `dist.integrity` at https://registry.npmjs.org/@tailwindcss/browser/<version>
tar -xzf browser-<version>.tgz
cp package/dist/index.global.js vendor/tailwindcss-browser.js
cp package/LICENSE vendor/tailwindcss-browser-LICENSE
```

A test fails if the file is for a different version than `VERSION`.
