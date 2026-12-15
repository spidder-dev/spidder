// Source maps: errors in the compiled app point at the Python lines.
//
// Run with `node --enable-source-maps`, so Node maps stack traces the way a
// browser's developer tools do. tests/run-browser.sh builds what it reads:
// the development modules in dist/, and a release bundle with a map in
// dist/mapped/ (`spidder build --source-map`).
//
//     node --enable-source-maps tests/source-maps.mjs
import { readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");
const python = read("tests/fixtures/parts/logic.py").split("\n");
// The 1-based line of the first Python line that starts `text`, after its
// indentation, below `def <inside>(` when given.
const lineOf = (text, inside) => {
  const from = inside ? python.findIndex((line) => line.startsWith(`def ${inside}(`)) : 0;
  return python.findIndex((line, i) => i >= from && line.trimStart().startsWith(text)) + 1;
};

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

// --- Development build: Node maps the stack, as DevTools would. -------------
const logic = await import(new URL("dist/parts/logic.js", root));
const stackOf = (call) => {
  try {
    call();
  } catch (error) {
    return error.stack;
  }
  return "";
};
let stack = stackOf(() => logic.raise_number());
let want = `logic.py:${lineOf("raise ValueError(42)", "raise_number")}`;
check(stack.includes(want), `a raise in a helper points at its line (${want})`);

stack = stackOf(() => logic.uncaught("x"));
want = `logic.py:${lineOf("return int(x)", "uncaught")}`;
check(stack.includes(want), `an error the runtime raises points at the helper line that called it (${want})`);

stack = stackOf(() => logic.maybe(false));
want = `logic.py:${lineOf("return x", "maybe")}`;
check(stack.includes(want), `UnboundLocalError points at the read (${want})`);

// --- Release build: decode the map for a line of the minified bundle. -------
const bundle = read("dist/mapped/logic.js").split("\n");
const map = JSON.parse(read("dist/mapped/logic.js.map"));
check(bundle.at(-2) === "//# sourceMappingURL=logic.js.map", "the bundle names its map");
check(map.sources.includes("parts/logic.py") && map.sourcesContent.every((text) => typeof text === "string"),
  "the map names each Python file and holds its text");

// Base64 VLQ, as the source map specification defines it.
const DIGITS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const decode = (segment) => {
  const values = [];
  let value = 0;
  let shift = 0;
  for (const char of segment) {
    const digit = DIGITS.indexOf(char);
    value += (digit & 31) << shift;
    if (digit & 32) {
      shift += 5;
      continue;
    }
    values.push(value & 1 ? -(value >> 1) : value >> 1);
    value = 0;
    shift = 0;
  }
  return values;
};
// Where each generated line's first segment points: [source, line] from zero.
const places = [];
let state = [0, 0, 0];
for (const line of map.mappings.split(";")) {
  let first = null;
  for (const segment of line.split(",").filter(Boolean)) {
    const [, source, sourceLine, column] = decode(segment);
    state = [state[0] + source, state[1] + sourceLine, state[2] + column];
    first ??= [state[0], state[1]];
  }
  places.push(first);
}
const at = bundle.findIndex((line) => line.includes('pyRaise("RuntimeError"'));
const place = places[at];
want = lineOf('raise RuntimeError("boom")', "finally_runs");
check(at >= 0 && place && map.sources[place[0]] === "parts/logic.py" && place[1] + 1 === want,
  `in the minified bundle, the raise maps to parts/logic.py:${want} (got ${place && `${map.sources[place[0]]}:${place[1] + 1}`})`);

console.log(failed ? `${failed} FAILED` : "source maps: all passed");
process.exit(failed ? 1 : 0);
