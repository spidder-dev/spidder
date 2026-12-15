# The other frameworks' apps

These are the js-framework-benchmark's own implementations, copied unchanged
from [krausest/js-framework-benchmark](https://github.com/krausest/js-framework-benchmark)
at commit `b1b9f732a174c03f5bc9ecc8b1aeec89ff04b144`:

| Folder | From | Framework |
|---|---|---|
| `vanillajs/` | `frameworks/keyed/vanillajs` (`index.html`, `src/`) | none: plain JavaScript |
| `react-hooks/` | `frameworks/keyed/react-hooks/src` | React |
| `solid/` | `frameworks/keyed/solid/src` | Solid |
| `svelte/` | `frameworks/keyed/svelte/src` | Svelte |

They are under the Apache License 2.0, in `LICENSE` here. The only change is
how they are built: `bench/build.mjs` bundles each with esbuild (Solid's JSX
through its Babel preset, Svelte's components through its compiler) instead
of the benchmark's webpack and rollup setups, and gives the plain JavaScript
page its bundle's path. The framework versions are pinned in
`bench/package.json`.

The stylesheet in `bench/css` is the benchmark's `currentStyle.css`:
Bootstrap 3.3.6 (MIT, `css/LICENSE-bootstrap`) and the benchmark's
`main.css`, with Bootstrap's icon font in `bench/fonts`.
