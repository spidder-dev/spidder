// The runtime's Python helpers against CPython's own answers.
//
// tools/python-oracle.py asks CPython for every case: a value, or the name of
// the exception raised. Each helper must give the same. The check runs on the
// runtime source, and on the minified release runtime when it has been built
// (tests/run-browser.sh builds it), so minifying cannot change an answer.
//
//     node tests/python-semantics.mjs
import { existsSync, readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const oracle = JSON.parse(readFileSync(new URL("tests/fixtures/data/python-oracle.json", root), "utf8"));

// Loaded from text, so Node needs no package.json to treat it as a module.
const load = (path) =>
  import("data:text/javascript," + encodeURIComponent(readFileSync(new URL(path, root), "utf8")));

const runtimes = [["source", "crates/spidder-compiler/src/runtime.js"]];
if (existsSync(new URL("dist/release/runtime.js", root))) {
  runtimes.push(["release", "dist/release/runtime.js"]);
}

// Python tuples arrive as lists; infinities are spelled as strings.
const normal = (value) =>
  typeof value === "number" && !Number.isFinite(value) ? String(value).replace("Infinity", "inf") : value;
const spell = (value) => (value === "-inf" || value === "inf" ? value : value);

let failed = 0;
let total = 0;
for (const [label, path] of runtimes) {
  const rt = await load(path);
  const run = (want, compute, what) => {
    total++;
    let got;
    try {
      got = { ok: normal(compute()) };
    } catch (error) {
      got = { error: error.name };
    }
    const expected = "error" in want ? { error: want.error } : { ok: spell(want.ok) };
    if (JSON.stringify(got) !== JSON.stringify(expected)) {
      failed++;
      console.log(`FAIL  [${label}] ${what}: Python gives ${JSON.stringify(expected)}, the runtime ${JSON.stringify(got)}`);
    }
  };
  // A copy each time: some helpers change their arguments, as `dict.pop()` does.
  for (const c of oracle.cases) run(c, () => rt[c.call](...structuredClone(c.args)), c.python);
  for (const f of oracle.formats) {
    run(f, () => rt.pyFormat(f.value, f.spec, f.repr), `format(${JSON.stringify(f.value)}, ${JSON.stringify(f.spec)})`);
  }
  // A whole float arrives as a JavaScript whole number, as it does in an app.
  for (const f of oracle.float_formats) {
    const shown = `${f.repr ? "repr" : "float"}(${JSON.stringify(f.value)})`;
    run(f, () => rt.pyFormat(f.value, f.spec, f.repr, true), `format(${shown}, ${JSON.stringify(f.spec)})`);
  }
}
console.log(`${total - failed}/${total} answers match CPython ${oracle.python} (${runtimes.map(([l]) => l).join(" and ")} runtime)`);
process.exit(failed ? 1 : 0);
