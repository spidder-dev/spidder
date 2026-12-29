// Run every tests/browser page in Firefox or WebKit (Safari's engine), or in
// an older browser, through Playwright. These are the same pages, read the same way, as Chrome runs in
// tests/run-browser.sh: each page writes its checks into <pre id="results">
// and ends with "RESULT: ALL PASSED" or "RESULT: N FAILED".
//
// Called by tests/run-browser.sh, which compiles the pages' apps and starts
// the server first:
//   node tests/run-pages.mjs <server-url> chrome|firefox|webkit
//
// run-browser.sh fast-forwards Chrome's timers (--virtual-time-budget); here
// they can't be, so a page here takes as long as its timers and slow responses really do.

import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { names, open } from "./browsers.mjs";

const [base, name] = process.argv.slice(2);
if (!base || !names.includes(name)) {
  console.error(`usage: node tests/run-pages.mjs <server-url> ${names.join("|")}`);
  process.exit(2);
}

const here = dirname(fileURLToPath(import.meta.url));
const pages = readdirSync(join(here, "browser"))
  .filter((file) => file.endsWith(".html"))
  .sort();

const browser = await open(name);
let failed = false;

// Every page runs twice: against the development build, then against the
// release bundles, which must behave identically.
for (const mode of ["", "?release"]) {
  for (const file of pages) {
    const path = `tests/browser/${file}${mode}`;
    // A fresh context per page, as Chrome gets a fresh profile per page in
    // run-browser.sh: no storage or cache carries over from the page before.
    const context = await browser.newContext();
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));

    let results = "";
    try {
      await page.goto(`${base}/${path}`);
      // A locator survives the page reloading itself (router-reload does).
      // A wall-clock limit, so a page that never finishes fails instead of
      // hanging the run.
      const done = page.locator("#results").filter({ hasText: /RESULT: / });
      await done.waitFor({ timeout: 180_000 });
      results = await done.textContent();
    } catch {
      results = "";
    }
    await context.close();

    console.log(`== ${path}`);
    if (results) console.log(results.trimEnd());
    if (!results.includes("RESULT: ALL PASSED")) {
      failed = true;
      if (!results) console.log("FAIL  the page did not finish (timed out or reloaded itself)");
      for (const message of errors) console.log(`      uncaught: ${message}`);
      for (const line of results.split("\n").filter((line) => line.startsWith("FAIL"))) console.log(`::error::${path}: ${line}`);
    }
  }
}

await browser.close();
process.exit(failed ? 1 : 0);
