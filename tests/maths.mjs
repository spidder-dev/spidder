// Python's math module, compiled by spidder, against CPython's answers.
//
// tools/maths-oracle.py ran each case on tests/fixtures/parts/maths.py in
// CPython: a value, or the exception raised and its message. The compiled
// helpers (dist/parts/maths.js, which tests/run-browser.sh builds) must give
// the same, message and all, on the runtime source and on the minified
// release runtime. JSON has no inf or nan: they are {"float": "inf"}.
//
// One allowance: a transcendental function (a logarithm, a root, a sine...)
// may differ from CPython in the last binary digit. CPython calls the C
// library's, and the browser has its own, and they round differently:
// `Math.log(3)` is one unit in the last place from glibc's `log(3)`. Every
// other answer, and every error and its message, must match exactly.
//
//     node tests/maths.mjs
import { existsSync, readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");
const oracle = JSON.parse(read("tests/fixtures/data/maths-oracle.json"));

const dataUrl = (text) => "data:text/javascript," + encodeURIComponent(text);
const helpers = read("dist/parts/maths.js");

const decode = (value) =>
  Array.isArray(value)
    ? value.map(decode)
    : value && typeof value === "object" && Object.keys(value).join() === "float"
      ? Number(value.float.replace("inf", "Infinity").replace("nan", "NaN"))
      : value;
const encode = (value) =>
  Array.isArray(value)
    ? value.map(encode)
    : typeof value === "number" && !Number.isFinite(value)
      ? { float: Number.isNaN(value) ? "nan" : value > 0 ? "inf" : "-inf" }
      : value;

const runtimes = [["source", "crates/spidder-compiler/src/runtime.js"]];
if (existsSync(new URL("dist/release/runtime.js", root))) {
  runtimes.push(["release", "dist/release/runtime.js"]);
}

const TRANSCENDENTAL = new Set([
  "cbrt", "exp", "exp2", "expm1", "log", "log_base", "log2", "log10", "log1p", "power", "sin", "cos", "tan",
  "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "hypot", "dist", "root",
]);
/** Two numbers within the last binary digit of each other. */
const lastDigit = (a, b) =>
  typeof a === "number" && typeof b === "number" && Math.abs(a - b) <= Number.EPSILON * Math.max(Math.abs(a), Math.abs(b));

let failed = 0;
let total = 0;
const close = [];
for (const [label, path] of runtimes) {
  const runtime = dataUrl(read(path));
  const module = await import(dataUrl(helpers.replace('"../runtime.js"', JSON.stringify(runtime))));
  for (const c of oracle.cases) {
    total++;
    let got;
    try {
      got = { ok: encode(module[c.call](...decode(structuredClone(c.args)))) };
    } catch (error) {
      got = { error: error.name, message: error.message };
    }
    const want = "error" in c ? { error: c.error, message: c.message } : { ok: c.ok };
    if (JSON.stringify(got) !== JSON.stringify(want) && TRANSCENDENTAL.has(c.call) && lastDigit(got.ok, want.ok)) {
      close.push(`[${label}] ${c.call}(${JSON.stringify(c.args).slice(1, -1)}): ${got.ok}, CPython ${want.ok}`);
    } else if (JSON.stringify(got) !== JSON.stringify(want)) {
      failed++;
      const args = JSON.stringify(c.args).slice(1, -1);
      console.log(`FAIL  [${label}] ${c.call}(${args}): Python gives ${JSON.stringify(want)}, spidder ${JSON.stringify(got)}`);
    }
  }
}
console.log(
  `${total - failed}/${total} math calls match CPython ${oracle.python} (${runtimes.map(([l]) => l).join(" and ")} runtime)` +
    (close.length ? `, ${close.length} of them in all but the last binary digit:\n  ${close.join("\n  ")}` : ""),
);
process.exit(failed ? 1 : 0);
