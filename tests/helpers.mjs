// Helpers with statements, compiled by spidder, against CPython's answers.
//
// tools/helpers-oracle.py ran each case on tests/fixtures/parts/logic.py in
// CPython: a value, or the name of the exception raised. The compiled
// helpers (dist/parts/logic.js, which tests/run-browser.sh builds) must give
// the same, on the runtime source and on the minified release runtime.
//
//     node tests/helpers.mjs
import { existsSync, readFileSync } from "node:fs";

// Browsers from before 2025 lack iterator helpers (`.map` on a generator);
// without them here, a runtime that leans on them fails.
const iterators = Object.getPrototypeOf(Object.getPrototypeOf([][Symbol.iterator]()));
for (const name of ["map", "filter", "take", "drop", "flatMap", "reduce", "toArray", "forEach", "some", "every", "find"]) {
  delete iterators[name];
}

const root = new URL("..", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");
const oracle = JSON.parse(read("tests/fixtures/data/helpers-oracle.json"));

// Loaded from text, so Node needs no package.json to treat them as modules;
// the helpers' import of the runtime points at the runtime's text.
const dataUrl = (text) => "data:text/javascript," + encodeURIComponent(text);
const helpers = read("dist/parts/logic.js");

const runtimes = [["source", "crates/spidder-compiler/src/runtime.js"]];
if (existsSync(new URL("dist/release/runtime.js", root))) {
  runtimes.push(["release", "dist/release/runtime.js"]);
}

let failed = 0;
let total = 0;
for (const [label, path] of runtimes) {
  const runtime = dataUrl(read(path));
  const module = await import(dataUrl(helpers.replace('"../runtime.js"', JSON.stringify(runtime))));
  for (const c of oracle.cases) {
    total++;
    let got;
    try {
      got = { ok: module[c.call](...structuredClone(c.args)) };
    } catch (error) {
      got = { error: error.name };
    }
    const want = "error" in c ? { error: c.error } : { ok: c.ok };
    if (JSON.stringify(got) !== JSON.stringify(want)) {
      failed++;
      const args = JSON.stringify(c.args).slice(1, -1);
      console.log(`FAIL  [${label}] ${c.call}(${args}): Python gives ${JSON.stringify(want)}, spidder ${JSON.stringify(got)}`);
    }
  }
}
console.log(`${total - failed}/${total} helper calls match CPython ${oracle.python} (${runtimes.map(([l]) => l).join(" and ")} runtime)`);
process.exit(failed ? 1 : 0);
