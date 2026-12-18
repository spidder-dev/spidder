// State kept over a save: `spidder dev` serves a copy of
// tests/fixtures/keeping, Chrome runs it, each check changes the app's
// values and then its Python, as a person saving the file would, and looks
// at what the reloaded page shows.
//
//     node tests/keep-state.mjs     (after `cargo build`)

import { spawn } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const app = mkdtempSync(path.join(tmpdir(), "spidder-keeping-"));
cpSync(`${root}tests/fixtures/keeping`, app, { recursive: true });
const file = path.join(app, "app.py");

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

/** Save app.py with `from` replaced by `to`, as an editor would. */
function save(from, to) {
  const text = readFileSync(file, "utf8");
  if (!text.includes(from)) throw new Error(`${from} is not in app.py`);
  writeFileSync(file, text.replace(from, to));
}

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
  const text = (selector) => page.locator(selector).textContent();
  /** Wait for the page to show `version`, after the reload a save causes. */
  const shows = (version) => page.waitForFunction((v) => document.querySelector("#version")?.textContent === v, version, { timeout: 20_000 });
  await page.goto(`http://127.0.0.1:${port}/`);
  await page.waitForSelector("#add");

  for (let i = 0; i < 3; i++) await page.click("#add");
  await page.fill("#name", "hi");
  await page.click("#start");
  await page.click("#cart");
  await page.click("#cart");
  await page.click(".row >> nth=1");

  // A save that changes what the page shows: each value is as it was.
  save('p("v1"', 'p("v2"');
  await shows("v2");
  check((await text("#add")) === "Count: 3", `a component's state is kept (${await text("#add")})`);
  check((await page.inputValue("#name")) === "hi", `text typed into an input is kept (${await page.inputValue("#name")})`);
  check((await text("#cart")) === "Cart: 2", `shared state is kept (${await text("#cart")})`);
  const rows = await page.locator(".row").allTextContents();
  check(rows.join(",") === "a: off,b: on", `each instance keeps its own (${rows.join(", ")})`);

  // A new starting value in the code wins over the kept one.
  save("state(5)", "state(10)");
  save('p("v2"', 'p("v3"');
  await shows("v3");
  check((await text("#start")) === "Start: 10", `a changed starting value is used (${await text("#start")})`);
  check((await text("#add")) === "Count: 3", `the others are still kept (${await text("#add")})`);

  // A save that does not compile, then the fix: kept over both.
  save("Count: {count}", "Count: {coutn}");
  await page.waitForSelector("#spidder-error", { timeout: 20_000 });
  save("Count: {coutn}", "Count: {count}");
  save('p("v3"', 'p("v4"');
  await shows("v4");
  check((await text("#add")) === "Count: 3", `kept over a save that did not compile (${await text("#add")})`);

  // Reloading by hand starts afresh.
  await page.reload();
  await page.waitForSelector("#add");
  check((await text("#add")) === "Count: 0", `a reload by hand starts afresh (${await text("#add")})`);
} finally {
  await browser.close();
  server.kill();
  rmSync(app, { recursive: true, force: true });
}

console.log(failed === 0 ? "\nall keep-state checks passed" : `\n${failed} keep-state check(s) failed`);
process.exit(failed === 0 ? 0 : 1);
