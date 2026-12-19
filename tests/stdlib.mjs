// Python's standard library, compiled by spidder, against CPython's answers.
//
// tools/stdlib-oracle.py ran each case on the helpers of each module in
// tests/fixtures/parts/ (maths.py for math, randoms.py for random) in
// CPython: a value, or the exception raised and its message. The compiled
// helpers (dist/parts/*.js, which tests/run-browser.sh builds) must give the
// same, message and all, on the runtime source and on the minified release
// runtime. JSON has no inf or nan: they are {"float": "inf"}.
//
// Two allowances, each listed when it applies:
// - A transcendental function (a logarithm, a root, a sine...) may differ
//   from CPython in the last binary digit. CPython calls the C library's,
//   and the browser has its own, and they round differently: `Math.log(3)`
//   is one unit in the last place from glibc's `log(3)`.
// - DIFFERENT lists what spidder does differently on purpose, as the README
//   says; spidder must then give the error listed there.
//
//     node tests/stdlib.mjs
import { existsSync, readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");
const oracle = JSON.parse(read("tests/fixtures/data/stdlib-oracle.json"));

const dataUrl = (text) => "data:text/javascript," + encodeURIComponent(text);

const decode = (value) =>
  Array.isArray(value)
    ? value.map(decode)
    : value && typeof value === "object" && Object.keys(value).join() === "float"
      ? Number(value.float.replace("inf", "Infinity").replace("nan", "NaN"))
      : value && typeof value === "object"
        ? Object.fromEntries(Object.entries(value).map(([key, item]) => [key, decode(item)]))
        : value;
const encode = (value) =>
  Array.isArray(value)
    ? value.map(encode)
    : typeof value === "number" && !Number.isFinite(value)
      ? { float: Number.isNaN(value) ? "nan" : value > 0 ? "inf" : "-inf" }
      : value;

const TRANSCENDENTAL = new Set([
  "cbrt", "exp", "exp2", "expm1", "log", "log_base", "log2", "log10", "log1p", "power", "sin", "cos", "tan",
  "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "hypot", "dist", "root",
  // statistics.geometric_mean is exp(fsum(log(x)) / n).
  "other_means", "geometric",
]);
/** Two numbers within the last binary digit of each other, or two lists of such numbers, item by item. */
const lastDigit = (a, b) =>
  Array.isArray(a) && Array.isArray(b)
    ? a.length === b.length && a.every((x, i) => JSON.stringify(x) === JSON.stringify(b[i]) || lastDigit(x, b[i]))
    : typeof a === "number" && typeof b === "number" && Math.abs(a - b) <= Number.EPSILON * Math.max(Math.abs(a), Math.abs(b));

/** Where spidder differs from CPython on purpose: the case, and the error spidder gives instead. */
const DIFFERENT = {
  // CPython seeds from a str's SHA-512 or a float's hash; spidder takes ints.
  'randoms floats(2.5,1)': { error: "TypeError", message: "spidder's random.seed() takes an int or None, not float" },
  'randoms floats("a",1)': { error: "TypeError", message: "spidder's random.seed() takes an int or None, not str" },
  // A whole float is an int here, and ints past 2**53 are floats, as everywhere in spidder.
  "jsons dumped(1)": { ok: "1" },
  "jsons dumped(12345678901234567000)": { ok: "1.2345678901234567e+19" },
  "dates make_date(2024,1,1)": { ok: "datetime.date(2024, 1, 1)" },
  // A dict's keys are strs in spidder, so a Counter of ints counts strs.
  "counters counted([3,1,3])": { ok: "Counter({'3': 2, '1': 1})" },
  "counters factories()": { ok: ["0", "0", "", "False", "[]", "{}", "set()", "()", "defaultdict(<class 'int'>, {'a': 1})", "defaultdict(<class 'list'>, {'x': [1]})"] },
};

const runtimes = [["source", "crates/spidder-compiler/src/runtime.js"]];
if (existsSync(new URL("dist/release/runtime.js", root))) {
  runtimes.push(["release", "dist/release/runtime.js"]);
}

let failed = 0;
let total = 0;
const close = [];
const differ = [];
for (const [label, path] of runtimes) {
  const runtime = dataUrl(read(path));
  for (const [file, cases] of Object.entries(oracle.modules)) {
    const helpers = read(`dist/parts/${file}.js`);
    const module = await import(dataUrl(helpers.replace('"../runtime.js"', JSON.stringify(runtime))));
    for (const c of cases) {
      total++;
      const name = `${file} ${c.call}(${JSON.stringify(c.args).slice(1, -1)})`;
      let got;
      try {
        got = { ok: encode(module[c.call](...decode(structuredClone(c.args)))) };
      } catch (error) {
        got = { error: error.name, message: error.message };
      }
      let want = "error" in c ? { error: c.error, message: c.message } : { ok: c.ok };
      if (name in DIFFERENT) {
        differ.push(`[${label}] ${name}: CPython ${JSON.stringify(want)}, spidder ${JSON.stringify(DIFFERENT[name])}`);
        want = DIFFERENT[name];
      }
      if (JSON.stringify(got) !== JSON.stringify(want) && TRANSCENDENTAL.has(c.call) && lastDigit(got.ok, want.ok)) {
        close.push(`[${label}] ${name}: ${got.ok}, CPython ${want.ok}`);
      } else if (JSON.stringify(got) !== JSON.stringify(want)) {
        failed++;
        console.log(`FAIL  [${label}] ${name}: want ${JSON.stringify(want)}, spidder ${JSON.stringify(got)}`);
      }
    }
  }
}
const compared = total;
// Local time is the browser's, which differs from machine to machine, so it
// is checked against the browser's own clock rather than CPython's answers.
for (const [label, path] of runtimes) {
  const rt = await import(dataUrl(read(path) + "\n// local time"));
  const now = new Date();
  const today = rt.pyDtToday();
  const local = rt.pyDtDatetimeToday();
  const stamp = 1706697000.25;
  const back = rt.pyDtFromtimestamp(stamp);
  const there = new Date(stamp * 1000);
  const zone = rt.pyMethod(rt.pyDtDatetime(2024, 1, 31, 10, 30), "astimezone", [], {});
  const checks = [
    ["date.today() is the browser's date", today.year === now.getFullYear() && today.month === now.getMonth() + 1 && today.day === now.getDate()],
    ["datetime.today() is naive, and the browser's hour", local.tzinfo === null && local.hour === new Date().getHours()],
    ["datetime.now(timezone.utc) is aware, and UTC's hour", rt.pyDtNow(rt.pyDtUtc()).hour === new Date().getUTCHours()],
    ["fromtimestamp() is the browser's local time", back.hour === there.getHours() && back.minute === there.getMinutes() && back.microsecond === 250000],
    ["timestamp() of a naive datetime takes it as local time", rt.pyMethod(back, "timestamp", [], {}) === stamp],
    ["astimezone() with no zone gives the browser's offset", zone.tzinfo.offset === -new Date(2024, 0, 31, 10, 30).getTimezoneOffset() * 60e6],
  ];
  for (const [what, ok] of checks) {
    total++;
    if (!ok) {
      failed++;
      console.log(`FAIL  [${label}] local time: ${what}`);
    }
  }
}
// Unseeded, as an app usually is, the numbers come from the browser's crypto
// randomness: no two runs, or two pages, start the same.
for (const [label, path] of runtimes) {
  const fresh = (n) => import(dataUrl(read(path) + `\n// page ${n}`));
  const [one, two] = [await fresh(1), await fresh(2)];
  const draws = Array.from({ length: 1000 }, () => one.pyRandomRandom());
  const checks = [
    ["each random() is from 0 up to 1", draws.every((x) => x >= 0 && x < 1)],
    ["1,000 draws are not all the same", new Set(draws).size > 990],
    ["two pages start differently", one.pyRandomRandom() !== two.pyRandomRandom()],
    ["randint(1, 6) gives every face, and nothing else", new Set(Array.from({ length: 600 }, () => one.pyRandomRandint(1, 6))).size === 6],
    ["seed(None) starts afresh", (one.pyRandomSeed(null), one.pyRandomRandom() !== two.pyRandomRandom())],
  ];
  for (const [what, ok] of checks) {
    total++;
    if (!ok) {
      failed++;
      console.log(`FAIL  [${label}] unseeded: ${what}`);
    }
  }
}

console.log(
  `${total - failed}/${total} pass: ${compared} standard-library calls against CPython ${oracle.python} ` +
    `(${Object.keys(oracle.modules).join(", ")}; ${runtimes.map(([l]) => l).join(" and ")} runtime), ` +
    `and ${total - compared} checks of local time and unseeded random numbers` +
    (close.length ? `\n${close.length} in all but the last binary digit:\n  ${close.join("\n  ")}` : "") +
    (differ.length ? `\n${differ.length} different on purpose, as the README says:\n  ${differ.join("\n  ")}` : ""),
);
process.exit(failed ? 1 : 0);
