// What a visitor types into a pre-rendered page before its code has loaded
// is kept when the app takes over. `spidder build` pre-renders
// tests/fixtures/prerender (it does by default, with a browser on the
// machine), a server serves it holding back the app's JavaScript until the
// test lets it go, and Chrome types, picks and ticks in the page's HTML
// first. Once the app is built, it has what was typed: its state too, so its
// search ran.
//
//     node tests/prerender-typing.mjs     (after `cargo build` and `npm ci --prefix tests`)

import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const fixtures = `${root}tests/fixtures/prerender`;

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

// Each build in a folder of its own, served as a host would serve it. Requests
// for JavaScript wait until `release()`.
function serve(entry) {
  const out = mkdtempSync(path.join(tmpdir(), "spidder-typing-"));
  const built = execFileSync(spidder, ["build", entry, "--no-css", "--out-dir", out], { cwd: fixtures, encoding: "utf8" });
  check(built.includes("(the HTML of /, made in "), `${entry}: built with the HTML of / (pre-rendered by default)`);
  let waiting = [];
  let held = true;
  const server = createServer((request, response) => {
    const url = new URL(request.url, "http://localhost");
    const file = path.join(out, decodeURIComponent(url.pathname));
    const found = file.startsWith(out) && existsSync(file) && path.extname(file);
    const served = found ? file : path.join(out, url.pathname.replace(/\/?$/, "/"), "index.html");
    const send = () => {
      const body = existsSync(served) ? readFileSync(served) : readFileSync(path.join(out, "index.html"));
      response.writeHead(200, { "content-type": served.endsWith(".js") ? "text/javascript" : "text/html" });
      response.end(body);
    };
    if (served.endsWith(".js") && held) waiting.push(send);
    else send();
  }).listen(0);
  return {
    url: `http://127.0.0.1:${server.address().port}/`,
    hold: () => (held = true),
    release: () => {
      held = false;
      for (const send of waiting) send();
      waiting = [];
    },
    close: () => {
      server.close();
      rmSync(out, { recursive: true, force: true });
    },
  };
}

const browser = await chromium.launch({
  channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.BREAKPOINTS_CHROME_PATH,
});
const text = (page, selector) => page.locator(selector).textContent();

for (const entry of ["search.py", "pages.py"]) {
  const site = serve(entry);
  try {
    // Typed, picked and ticked before the code arrives.
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    site.hold();
    await page.goto(site.url, { waitUntil: "commit" });
    await page.waitForSelector("input.query");
    check((await text(page, ".team-out")) === "team eng", `${entry}: the HTML shows the app's choice before the code loads`);
    await page.click("input.query");
    await page.keyboard.type("eng");
    await page.selectOption("select.team", "design");
    await page.check("input.remote");
    await page.click("input.query");
    await page.keyboard.press("End");
    await page.keyboard.press("ArrowLeft");
    check((await text(page, ".count")) === "8 people", `${entry}: nothing runs before the code loads`);

    site.release();
    await page.waitForFunction(() => document.querySelector(".count")?.textContent === "4 people", null, { timeout: 10_000 });
    check(true, `${entry}: the search typed before the code loaded ran ("eng": 4 people)`);
    check((await page.inputValue("input.query")) === "eng", `${entry}: the app's input holds what was typed`);
    check((await text(page, ".team-out")) === "team design", `${entry}: the choice made before the code loaded is the app's`);
    check((await text(page, ".remote-out")) === "remote only", `${entry}: the tick made before the code loaded is the app's`);
    const focus = await page.evaluate(() => [document.activeElement?.className, document.activeElement?.selectionStart]);
    check(focus[0] === "query" && focus[1] === 2, `${entry}: the focus and the cursor stay where they were (${focus})`);
    // Typing goes on in the app's input, from where the cursor was.
    await page.keyboard.type("x");
    await page.waitForFunction(() => document.querySelector("input.query").value === "enxg");
    await page.waitForFunction(() => document.querySelector(".count")?.textContent === "0 people");
    check(true, `${entry}: typing goes on in the app, at the cursor`);
    check(errors.length === 0, `${entry}: no errors (${errors.join("; ")})`);
    await page.close();

    // Not touched: the app keeps its own values, and nothing is sent.
    const quiet = await browser.newPage();
    site.hold();
    await quiet.goto(site.url, { waitUntil: "commit" });
    await quiet.waitForSelector("input.query");
    site.release();
    await quiet.waitForLoadState("load");
    await quiet.click("input.query");
    await quiet.keyboard.type("de");
    await quiet.waitForFunction(() => document.querySelector(".count")?.textContent === "2 people");
    check((await text(quiet, ".team-out")) === "team eng" && (await text(quiet, ".remote-out")) === "anywhere",
      `${entry}: inputs not touched keep the app's values`);
    await quiet.close();
  } finally {
    site.close();
  }
}

await browser.close();
console.log(failed === 0 ? "\nall typing checks passed" : `\n${failed} typing check(s) failed`);
process.exit(failed === 0 ? 0 : 1);
