// A release split by page: `spidder build --split` builds
// tests/fixtures/split, a static server serves it as a host would (the
// app's page for any path with no file), and Chrome moves between its
// pages, each loaded from a file of its own the first time it shows.
//
//     node tests/split-pages.mjs     (after `cargo build`)

import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, existsSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const out = mkdtempSync(path.join(tmpdir(), "spidder-split-"));
execFileSync(spidder, ["build", "app.py", "--split", "--no-css", "--no-prerender", "--out-dir", out], { cwd: `${root}tests/fixtures/split` });

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

const main = readFileSync(path.join(out, "app.js"), "utf8");
check(["Home", "About", "Person"].every((page) => existsSync(path.join(out, "_pages", `${page}.js`))), "each page has a file of its own");
check(!main.includes("function Team(") && !main.includes("function About("), "a page's components are not in the main bundle");
check(main.includes("function Card("), "a component two pages use is in the main bundle");

const server = createServer((request, response) => {
  const url = new URL(request.url, "http://localhost");
  const file = path.join(out, decodeURIComponent(url.pathname));
  const found = file.startsWith(out) && existsSync(file) && !file.endsWith(path.sep) && path.extname(file);
  const served = found ? file : path.join(out, "index.html");
  const kind = served.endsWith(".js") ? "text/javascript" : "text/html";
  response.writeHead(200, { "content-type": kind });
  response.end(readFileSync(served));
}).listen(0);
const base = `http://127.0.0.1:${server.address().port}`;

const browser = await chromium.launch({
  channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.BREAKPOINTS_CHROME_PATH,
});

try {
  const page = await browser.newPage();
  const loads = [];
  page.on("request", (request) => {
    if (request.url().includes("/_pages/")) loads.push(new URL(request.url()).pathname);
  });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));

  await page.goto(`${base}/`);
  await page.waitForSelector("h1.text-3xl");
  check(loads.join() === "/_pages/Home.js", `only the page shown is loaded (${loads.join(", ")})`);

  await page.click(".to-about");
  await page.waitForSelector("#more");
  await page.click("#more");
  await page.waitForFunction(() => document.querySelector(".text-amber-700")?.textContent === "4 people");
  check(true, "a page loaded later works: its state updates");

  await page.click(".to-ada");
  await page.waitForFunction(() => document.querySelector(".person")?.textContent === "Person ada");
  await page.click(".to-bob");
  await page.waitForFunction(() => document.querySelector(".person")?.textContent === "Person bob");
  check(true, "a param changes in a page from its own file");

  await page.click(".to-about");
  await page.waitForSelector("#more");
  await page.click(".to-home");
  await page.waitForSelector("h1.text-3xl");
  const counted = loads.filter((url) => url === "/_pages/About.js").length;
  check(counted === 1, `a page's file loads once, however often it shows (${counted})`);
  check((await page.locator("nav").count()) === 1, "the rest of the app stays as it was");
  check(errors.length === 0, `no errors (${errors.join("; ")})`);

  // A file that cannot load: the error page, then a retry that works.
  const fresh = await browser.newPage();
  let refuse = true;
  await fresh.route("**/_pages/Person.js", (route) => (refuse ? route.fulfill({ status: 500, body: "" }) : route.continue()));
  await fresh.goto(`${base}/`);
  await fresh.waitForSelector("h1.text-3xl");
  await fresh.click(".to-ada");
  await fresh.waitForSelector(".oops", { timeout: 10_000 });
  check((await fresh.locator(".oops").textContent()).startsWith("Failed: "), "a page whose file cannot load shows the error page");
  refuse = false;
  await fresh.click(".to-home");
  await fresh.waitForSelector("h1.text-3xl");
  await fresh.click(".to-ada");
  await fresh.waitForFunction(() => document.querySelector(".person")?.textContent === "Person ada", null, { timeout: 10_000 });
  check(true, "going to it again loads it");
} finally {
  await browser.close();
  server.close();
  rmSync(out, { recursive: true, force: true });
}

console.log(failed === 0 ? "\nall split-page checks passed" : `\n${failed} split-page check(s) failed`);
process.exit(failed === 0 ? 0 : 1);
