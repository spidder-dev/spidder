// Build every benchmark app into bench/dist/<name>/: an index.html and its
// production bundle. Run from the repository: node bench/build.mjs
//
// The other frameworks' apps are the js-framework-benchmark's own (see
// frameworks/README.md); each is built here with esbuild, minified, in
// production mode, rather than with the benchmark's webpack and rollup
// setups. spidder's is compiled by this checkout's compiler, as a release
// bundle, exactly as `spidder build` makes one.

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { transformAsync } from "@babel/core";
import { compile } from "svelte/compiler";
import solidPreset from "babel-preset-solid";

const bench = dirname(fileURLToPath(import.meta.url));
const root = dirname(bench);
const dist = join(bench, "dist");
rmSync(dist, { recursive: true, force: true });

// The page every framework renders into, as the benchmark's index.html files have it.
const page = (title, script) => `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>${title}</title>
  <link href="/css/currentStyle.css" rel="stylesheet" />
</head>
<body>
  <div id="main"></div>
  ${script}
</body>
</html>
`;

const production = {
  bundle: true,
  minify: true,
  format: "iife",
  target: "es2022",
  define: { "process.env.NODE_ENV": '"production"' },
  logLevel: "error",
};

async function bundle(name, entry, extra = {}) {
  const out = join(dist, name);
  mkdirSync(out, { recursive: true });
  await build({ ...production, entryPoints: [entry], outfile: join(out, "main.js"), ...extra });
  return out;
}

// Solid's JSX is compiled by its Babel preset into DOM code.
const solidJsx = {
  name: "solid-jsx",
  setup(b) {
    b.onLoad({ filter: /\.jsx$/ }, async ({ path }) => {
      const result = await transformAsync(readFileSync(path, "utf8"), {
        filename: path,
        presets: [[solidPreset, { generate: "dom" }]],
        babelrc: false,
        configFile: false,
      });
      return { contents: result.code, loader: "js" };
    });
  },
};

// Svelte components are compiled by Svelte's compiler.
const svelteFiles = {
  name: "svelte",
  setup(b) {
    b.onLoad({ filter: /\.svelte$/ }, ({ path }) => {
      const result = compile(readFileSync(path, "utf8"), { filename: path, generate: "client" });
      return { contents: result.js.code, loader: "js" };
    });
  },
};

const fw = (name) => join(bench, "frameworks", name, "src");

// Plain JavaScript: its own page, which holds the buttons and the table.
{
  const out = await bundle("vanillajs", join(fw("vanillajs"), "Main.js"));
  const html = readFileSync(join(bench, "frameworks", "vanillajs", "index.html"), "utf8");
  writeFileSync(join(out, "index.html"), html.replace(/src=['"][^'"]*\.js['"]/, "src='main.js'"));
}
writeFileSync(join(await bundle("react-hooks", join(fw("react-hooks"), "main.jsx"), { jsx: "automatic" }), "index.html"),
  page("React Hooks keyed", "<script src='main.js'></script>"));
writeFileSync(join(await bundle("solid", join(fw("solid"), "main.jsx"), { plugins: [solidJsx] }), "index.html"),
  page("Solid keyed", "<script src='main.js'></script>"));
writeFileSync(join(await bundle("svelte", join(fw("svelte"), "main.js"), {
  plugins: [svelteFiles],
  conditions: ["svelte", "browser", "production"],
  mainFields: ["svelte", "browser", "module", "main"],
}), "index.html"), page("Svelte keyed", "<script src='main.js'></script>"));

// spidder: this checkout's compiler, a release bundle. It is an ES module
// that also exports the runtime's `mount`.
{
  execFileSync("cargo", ["build", "-q", "--bin", "spidderc"], { cwd: root, stdio: "inherit" });
  const out = join(dist, "spidder");
  execFileSync(join(root, "target", "debug", "spidderc"), [join(bench, "spidder", "app.py"), "--out-dir", out, "--release"], {
    stdio: ["ignore", "ignore", "inherit"],
  });
  execFileSync("mv", [join(out, "app.js"), join(out, "main.js")]);
  writeFileSync(join(out, "index.html"), page("spidder keyed", `<script type="module">
    import { mount, Bench } from "./main.js";
    mount(Bench, document.getElementById("main"));
  </script>`));
}

// Sizes, for the README: each app's JavaScript, minified and gzipped.
const sizes = {};
for (const name of ["vanillajs", "spidder", "solid", "svelte", "react-hooks"]) {
  const file = join(dist, name, "main.js");
  sizes[name] = { bytes: statSync(file).size, gzipped: gzipSync(readFileSync(file), { level: 9 }).length };
}
writeFileSync(join(dist, "sizes.json"), JSON.stringify(sizes, null, 2) + "\n");
console.log(sizes);
