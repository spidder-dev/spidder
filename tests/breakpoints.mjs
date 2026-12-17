// Breakpoints on Python lines, as a debugger sets them: `spidder dev` serves
// tests/fixtures/debugging, Chrome runs it, and each check sets a breakpoint
// on a line of the Python, does what should reach it, and looks at where
// the app stopped and what its values show.
//
// A breakpoint goes where VS Code's JavaScript debugger puts it: at the
// first place in the JavaScript that the source map gives for the line's
// first mapped column (see `placeOf`).
//
//     node tests/breakpoints.mjs     (after `cargo build`)

import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createServer } from "node:net";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("..", import.meta.url));
const app = `${root}tests/fixtures/debugging`;
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

// --- Source maps, read as a debugger reads them. -----------------------------

const DIGITS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
function decode(segment) {
  const values = [];
  let value = 0;
  let shift = 0;
  for (const char of segment) {
    const digit = DIGITS.indexOf(char);
    value += (digit & 31) << shift;
    if (digit & 32) {
      shift += 5;
    } else {
      values.push(value & 1 ? -(value >> 1) : value >> 1);
      value = 0;
      shift = 0;
    }
  }
  return values;
}

/** Every mapping in `map`: generated line and column, source, original line, all 0-based. */
function mappings(map) {
  const found = [];
  let source = 0;
  let line = 0;
  let column = 0;
  map.mappings.split(";").forEach((segments, generatedLine) => {
    let generatedColumn = 0;
    for (const segment of segments.split(",").filter(Boolean)) {
      const fields = decode(segment);
      generatedColumn += fields[0];
      if (fields.length >= 4) {
        source += fields[1];
        line += fields[2];
        column += fields[3];
        found.push({ generatedLine, generatedColumn, source: map.sources[source], line, column });
      }
    }
  });
  return found;
}

/** The Python line (1-based) of the first line in `file` that starts with `text`, after its indentation. */
function lineOf(file, text) {
  const lines = readFileSync(`${app}/${file}`, "utf8").split("\n");
  const index = lines.findIndex((line) => line.trimStart().startsWith(text));
  if (index < 0) throw new Error(`${text} is not in ${file}`);
  return index + 1;
}

// --- The app, served by spidder dev. -------------------------------------------

const port = await new Promise((resolve) => {
  const probe = createServer().listen(0, () => {
    const { port } = probe.address();
    probe.close(() => resolve(port));
  });
});
const server = spawn(spidder, ["dev", "app.py", "--port", String(port)], { cwd: app, stdio: ["ignore", "pipe", "pipe"] });
let log = "";
server.stdout.on("data", (chunk) => (log += chunk));
server.stderr.on("data", (chunk) => (log += chunk));
const base = `http://127.0.0.1:${port}`;
for (let waited = 0; !log.includes("serving"); waited += 50) {
  if (waited > 20_000) throw new Error(`spidder dev did not start:\n${log}`);
  await new Promise((resolve) => setTimeout(resolve, 50));
}

const browser = await chromium.launch({
  channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.BREAKPOINTS_CHROME_PATH,
});

try {
  const page = await browser.newPage();
  const cdp = await page.context().newCDPSession(page);
  const scripts = new Map();
  cdp.on("Debugger.scriptParsed", (script) => {
    if (script.sourceMapURL) scripts.set(script.scriptId, script);
  });
  let paused = [];
  cdp.on("Debugger.paused", (event) => paused.push(event));
  await cdp.send("Debugger.enable");
  await page.goto(base);
  await page.waitForSelector("#add");

  const maps = new Map();
  async function mapOf(script) {
    if (!maps.has(script.url)) {
      const map = await (await fetch(new URL(script.sourceMapURL, script.url))).json();
      maps.set(script.url, mappings(map));
    }
    return maps.get(script.url);
  }

  /**
   * Where a debugger puts a breakpoint on `line` of `file`. VS Code's asks the
   * map for the places at the line's first column that has any (a breakpoint
   * on a line is one at its column 1), and takes the earliest of those.
   */
  async function placeOf(file, line) {
    for (const script of scripts.values()) {
      const onLine = (await mapOf(script)).filter((m) => m.source === file && m.line === line - 1);
      if (onLine.length === 0) continue;
      const first = Math.min(...onLine.map((m) => m.column));
      const [place] = onLine
        .filter((m) => m.column === first)
        .sort((a, b) => a.generatedLine - b.generatedLine || a.generatedColumn - b.generatedColumn);
      return { url: script.url, lineNumber: place.generatedLine, columnNumber: place.generatedColumn };
    }
    return undefined;
  }

  /** The Python file and line (1-based) a paused location maps back to. */
  async function pythonAt(location) {
    const script = scripts.get(location.scriptId);
    if (!script) return undefined;
    const onLine = (await mapOf(script)).filter(
      (m) => m.generatedLine === location.lineNumber && m.generatedColumn <= location.columnNumber,
    );
    const last = onLine.at(-1);
    return last && `${last.source}:${last.line + 1}`;
  }

  /** A variable in the paused frame's scopes, as a debugger shows it. */
  async function shown(frame, name) {
    for (const scope of frame.scopeChain) {
      if (!["local", "closure", "block"].includes(scope.type)) continue;
      const { result } = await cdp.send("Runtime.getProperties", { objectId: scope.object.objectId, ownProperties: true, generatePreview: true });
      const variable = result.find((property) => property.name === name);
      if (!variable) continue;
      const value = variable.value;
      if (value.preview) {
        const fields = value.preview.properties.map((p) => `${p.name}: ${p.value}`).join(", ");
        return `${value.description} {${fields}}`;
      }
      return value.description ?? String(value.value);
    }
    return undefined;
  }

  /** Pause at a breakpoint on `line` of `file`, after `act`; undefined if it never stopped. */
  async function stopAt(file, line, act, { quietFirst } = {}) {
    const place = await placeOf(file, line);
    if (!place) return { where: "no place in the JavaScript" };
    const { breakpointId } = await cdp.send("Debugger.setBreakpointByUrl", place);
    paused = [];
    try {
      if (quietFirst) {
        // A stop here pauses the page, so the reload itself would never end.
        let ended = false;
        const quiet = quietFirst().then(() => (ended = true));
        while (!ended && paused.length === 0) await new Promise((resolve) => setTimeout(resolve, 20));
        if (ended) await new Promise((resolve) => setTimeout(resolve, 300));
        if (paused.length > 0) {
          const early = await pythonAt(paused[0].callFrames[0].location);
          await cdp.send("Debugger.removeBreakpoint", { breakpointId });
          while (paused.length > 0) {
            paused = [];
            await cdp.send("Debugger.resume");
            await new Promise((resolve) => setTimeout(resolve, 100));
          }
          await quiet;
          return { where: `stopped too early, at ${early}` };
        }
      }
      const acting = act();
      for (let waited = 0; paused.length === 0; waited += 20) {
        if (waited > 3000) {
          await acting;
          return { where: "never stopped" };
        }
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
      const frame = paused[0].callFrames[0];
      const result = { where: await pythonAt(frame.location), frame };
      result.shown = async (name) => shown(frame, name);
      return {
        ...result,
        done: async () => {
          await cdp.send("Debugger.removeBreakpoint", { breakpointId });
          await cdp.send("Debugger.resume");
          // Any other place it reaches before the action ends.
          while (true) {
            const before = paused.length;
            await new Promise((resolve) => setTimeout(resolve, 100));
            if (paused.length === before) break;
            await cdp.send("Debugger.resume");
          }
          await acting;
        },
      };
    } finally {
      if (!paused.length) await cdp.send("Debugger.removeBreakpoint", { breakpointId }).catch(() => {});
    }
  }

  const click = (selector) => () => page.click(selector);
  const reload = () => page.reload();

  // A helper function's line, reached when the page builds.
  let line = lineOf("app.py", "result = n * 2");
  let stop = await stopAt("app.py", line, reload);
  check(stop.where === `app.py:${line}`, `a line in a helper function stops there when the page builds (app.py:${line}; ${stop.where})`);
  if (stop.done) {
    const n = await stop.shown("n");
    check(n === "0", `the helper's argument shows its value (n = ${n})`);
    await stop.done();
  }
  await page.waitForSelector("#add");

  // A lifetime function: when it runs, once the page is built, not when it is set up.
  line = lineOf("app.py", "on_mount(");
  stop = await stopAt("app.py", line, reload);
  let built;
  if (stop.done) {
    const { result } = await cdp.send("Debugger.evaluateOnCallFrame", {
      callFrameId: stop.frame.callFrameId,
      expression: 'document.getElementById("add") !== null',
    });
    built = result.value;
    await stop.done();
  }
  check(stop.where === `app.py:${line}` && built === true, `on_mount stops when it runs, on the built page (app.py:${line}; ${stop.where}; built: ${built})`);
  await page.waitForSelector("#add");

  // An on_click lambda: not when the page builds, only on the click.
  line = lineOf("app.py", 'button("Add one"');
  stop = await stopAt("app.py", line, click("#add"), { quietFirst: reload });
  check(stop.where === `app.py:${line}`, `an on_click lambda stops on the click, not before (app.py:${line}; ${stop.where})`);
  if (stop.done) {
    const count = await stop.shown("count");
    check(/value: 0/.test(count ?? ""), `state shows its value (count = ${count})`);
    await stop.done();
  }

  // A lambda handed to a component as a callback, called by its button.
  line = lineOf("app.py", "Stepper(on_step=");
  stop = await stopAt("app.py", line, click("#step"));
  check(stop.where === `app.py:${line}`, `a lambda given to a component stops when it calls it (app.py:${line}; ${stop.where})`);
  if (stop.done) await stop.done();

  // A computed value: each time it is worked out again.
  line = lineOf("app.py", "twice = doubled(count)");
  stop = await stopAt("app.py", line, click("#add"));
  check(stop.where === `app.py:${line}`, `a computed value stops each time it changes (app.py:${line}; ${stop.where})`);
  if (stop.done) await stop.done();

  // The app still works after all that.
  await page.waitForFunction(() => document.querySelector("#count")?.textContent?.startsWith("Count: "));
} finally {
  await browser.close();
  server.kill();
}

console.log(failed === 0 ? "\nall breakpoint checks passed" : `\n${failed} breakpoint check(s) failed`);
process.exit(failed === 0 ? 0 : 1);
