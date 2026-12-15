// Leak checks: mount and remove spidder's components hundreds of times in
// Chrome, and check that nothing stays behind. Run after compiling the
// fixtures (./tests/run-browser.sh does it):
//   node tests/leaks.mjs [--plant]
//
// Each scenario in tests/leaks.html runs a warm-up, then CYCLES cycles.
// Before and after the cycles, after a forced garbage collection, it counts
// what is still in memory: every HTML element and text node (attached or
// not), the Sets that link effects to signals, closures, plain objects and
// arrays, all counted exactly with Chrome's queryObjects; and the page's
// live timers, window and document listeners, and elements handed to
// JavaScript with use=. None may grow by more than SLACK: with no leak they
// come back to the same numbers, and a leak of one small thing a cycle
// would add CYCLES of it.
//
// Counts, not heap bytes: the heap's size moves by hundreds of kilobytes as
// the engine compiles and optimizes code, which would hide a small leak and
// fail a clean run. Both the development build and the release bundle are
// checked.
//
// --plant runs the same scenarios with a deliberate leak (each removed
// panel, or a row, is kept), and expects every one of them to be caught:
// the proof that these checks find a leak.

import { createServer } from "node:http";
import { existsSync, readFileSync } from "node:fs";
import { dirname, extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const plant = process.argv.includes("--plant");
const WARMUP = 100;
const CYCLES = Number(process.env.LEAKS_CYCLES ?? 600);
// How much any count may grow. The browser keeps the last few elements it
// handled for a while, so a clean run can end a few up.
const SLACK = 25;

const types = { ".html": "text/html", ".js": "text/javascript", ".map": "application/json" };
const server = createServer((req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^\/+/, "");
  const file = join(root, path);
  if (!file.startsWith(root) || !existsSync(file) || !extname(file)) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, { "Content-Type": types[extname(file)] ?? "application/octet-stream" }).end(readFileSync(file));
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const base = `http://127.0.0.1:${server.address().port}`;

const browser = await chromium.launch({
  channel: process.env.LEAKS_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.LEAKS_CHROME_PATH,
});

const KINDS = ["HTMLElement", "Text", "Set", "Map", "Function", "Object", "Array"];

/** How many objects with `kind`'s prototype are in memory. */
async function count(cdp, kind) {
  const { result: proto } = await cdp.send("Runtime.evaluate", { expression: `${kind}.prototype` });
  const { objects } = await cdp.send("Runtime.queryObjects", { prototypeObjectId: proto.objectId });
  const { result } = await cdp.send("Runtime.callFunctionOn", {
    objectId: objects.objectId,
    functionDeclaration: "function () { return this.length; }",
    returnByValue: true,
  });
  await cdp.send("Runtime.releaseObject", { objectId: objects.objectId });
  await cdp.send("Runtime.releaseObject", { objectId: proto.objectId });
  return result.value;
}

async function measure(page, cdp) {
  for (let i = 0; i < 3; i++) await cdp.send("HeapProfiler.collectGarbage");
  const counts = {};
  for (const kind of KINDS) counts[kind] = await count(cdp, kind);
  return { ...counts, ...(await page.evaluate(() => window.__live())) };
}

const scenarios = ["mountApp", "togglePanel", "sharedState", "fillAndClear", "pages"];
let failures = 0;
let caught = 0;

for (const mode of ["", "release"]) {
  for (const scenario of scenarios) {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    const cdp = await page.context().newCDPSession(page);
    const query = [mode, plant && "plant"].filter(Boolean).join("&");
    await page.goto(`${base}/tests/leaks.html${query ? `?${query}` : ""}`);
    await page.waitForFunction(() => window.leaksReady, null, { timeout: 30_000 });

    await page.evaluate(([name, n]) => window.leaks[name](n), [scenario, WARMUP]);
    const before = await measure(page, cdp);
    await page.evaluate(([name, n]) => window.leaks[name](n), [scenario, CYCLES]);
    const after = await measure(page, cdp);
    await page.close();

    const grew = Object.keys(after).filter((key) => after[key] - before[key] > SLACK);
    const problems = grew.map((key) => `${key} ${before[key]} -> ${after[key]}`);
    if (errors.length) problems.push(`errors: ${errors.join("; ")}`);

    const name = `${scenario}${mode ? " (release)" : ""}`;
    const change = Object.keys(after).map((key) => `${key} ${after[key] - before[key] >= 0 ? "+" : ""}${after[key] - before[key]}`);
    if (plant) {
      if (problems.length) {
        caught++;
        console.log(`CAUGHT ${name}: ${problems.join(", ")}`);
      } else {
        failures++;
        console.log(`MISSED ${name}: the planted leak went unnoticed (${change.join(", ")})`);
      }
    } else if (problems.length) {
      failures++;
      console.log(`FAIL  ${name}, after ${CYCLES} cycles: ${problems.join(", ")}`);
    } else {
      console.log(`PASS  ${name}: ${CYCLES} cycles, nothing left behind (${change.join(", ")})`);
    }
  }
}

await browser.close();
server.close();
if (plant) console.log(`${caught} of ${caught + failures} planted leaks caught`);
else console.log(failures ? `RESULT: ${failures} FAILED` : "RESULT: ALL PASSED");
process.exit(failures ? 1 : 0);
