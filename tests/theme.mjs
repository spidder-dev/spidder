// Dark mode in a built page: `theme = "auto"` shows a dark device's page
// dark before it is first drawn, so it never flashes white; it follows the
// device while open; set_theme() shows a choice at once, keeps it over a
// reload and tells the app's other tabs; theme() follows it all; and a
// browser that keeps nothing still shows the choice. `spidder build` builds
// tests/fixtures/theme (pre-rendered, as by default), a server serves it,
// and the browser opens it as a dark device.
//
//     node tests/theme.mjs [chrome|firefox|webkit]   (after `cargo build` and `npm ci --prefix tests`)

import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";

const which = process.argv[2] ?? "chrome";
const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const out = mkdtempSync(path.join(tmpdir(), "spidder-theme-"));
execFileSync(spidder, ["build", "app.py", "--out-dir", out], { cwd: `${root}tests/fixtures/theme`, encoding: "utf8" });

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

const page = readFileSync(path.join(out, "index.html"), "utf8");
check(page.indexOf("spidder-theme") < page.indexOf("<title>"), "the theme script comes before the rest of the head");

const server = createServer((request, response) => {
  const file = path.join(out, decodeURIComponent(new URL(request.url, "http://localhost").pathname));
  const served = file.startsWith(out) && existsSync(file) && path.extname(file) ? file : path.join(out, "index.html");
  response.writeHead(200, { "content-type": served.endsWith(".js") ? "text/javascript" : served.endsWith(".css") ? "text/css" : "text/html" });
  response.end(readFileSync(served));
}).listen(0);
const url = `http://127.0.0.1:${server.address().port}/`;

const browser =
  which === "firefox"
    ? await firefox.launch()
    : which === "webkit"
      ? await webkit.launch()
      : await chromium.launch({
          channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
          executablePath: process.env.BREAKPOINTS_CHROME_PATH,
        });

// What <html> says once <body> exists: before the page is first drawn.
const recordFirst = () => {
  new MutationObserver((_, observer) => {
    if (!document.body) return;
    const root = document.documentElement;
    window.__first = `${root.dataset.theme}/${root.style.colorScheme}`;
    observer.disconnect();
  }).observe(document, { childList: true, subtree: true });
};
const shown = (tab) => tab.textContent("#shown");
const showing = (tab, theme) =>
  tab
    .waitForFunction((text) => document.querySelector("#shown")?.textContent === text, `Showing ${theme}`, { timeout: 5000 })
    .then(() => true, () => false);
const choosing = (tab, choice) =>
  tab
    .waitForFunction((text) => document.querySelector("#choice")?.textContent === text, `Chose ${choice}`, { timeout: 5000 })
    .then(() => true, () => false);
const chose = (tab) => tab.textContent("#choice");
const background = (tab) => tab.evaluate(() => getComputedStyle(document.querySelector("#app > div")).backgroundColor);
const white = "rgb(255, 255, 255)";

try {
  const context = await browser.newContext({ colorScheme: "dark" });
  await context.addInitScript(recordFirst);
  const tab = await context.newPage();
  const errors = [];
  tab.on("pageerror", (error) => errors.push(error.message));
  await tab.goto(url);
  check((await tab.evaluate(() => window.__first)) === "dark/dark", `a dark device: dark before the first paint (${await tab.evaluate(() => window.__first)})`);
  check(await showing(tab, "dark"), `theme() is "dark" (${await shown(tab)})`);
  check((await background(tab)) !== white, `dark: classes apply (${await background(tab)})`);
  check(await choosing(tab, "auto"), `before a choice, theme_choice() is the setting, "auto" (${await chose(tab)})`);

  await tab.emulateMedia({ colorScheme: "light" });
  check(await showing(tab, "light"), `"auto" follows the device to light (${await shown(tab)})`);
  check((await background(tab)) === white, `and the page is light (${await background(tab)})`);
  await tab.emulateMedia({ colorScheme: "dark" });
  check(await showing(tab, "dark"), `and back to dark (${await shown(tab)})`);

  const other = await context.newPage();
  await other.goto(url);
  await showing(other, "dark");
  await tab.click("#flip");
  check(await showing(tab, "light"), `set_theme("light") shows light at once (${await shown(tab)})`);
  check((await tab.textContent("#flip")) === "Dark", "what reads theme() follows it");
  check(await showing(other, "light"), `the app's other tab follows (${await shown(other)})`);
  check(await choosing(tab, "light"), `theme_choice() is "light" (${await chose(tab)})`);
  check(await choosing(other, "light"), `and in the other tab (${await chose(other)})`);

  await tab.reload();
  check((await tab.evaluate(() => window.__first)) === "light/light", `after a reload, the choice before the first paint (${await tab.evaluate(() => window.__first)})`);
  check(await showing(tab, "light"), `and theme() is "light" (${await shown(tab)})`);

  await tab.click("#device");
  check(await showing(tab, "dark"), `set_theme("auto") in a def follows the device again (${await shown(tab)})`);
  check(await choosing(tab, "auto"), `theme_choice() is "auto", while theme() is "dark" (${await chose(tab)})`);
  await tab.reload();
  check(await choosing(tab, "auto"), `after a reload, theme_choice() is still "auto" (${await chose(tab)})`);
  check(await showing(tab, "dark"), `and the page shows the device's (${await shown(tab)})`);
  check(errors.length === 0, `no errors (${errors.join("; ")})`);
  await context.close();

  // A browser that keeps nothing: the choice is shown, not kept.
  const bare = await browser.newContext({ colorScheme: "dark" });
  await bare.addInitScript(() => {
    Object.defineProperty(window, "localStorage", {
      get() {
        throw new DOMException("blocked", "SecurityError");
      },
    });
  });
  const blocked = await bare.newPage();
  const blockedErrors = [];
  blocked.on("pageerror", (error) => blockedErrors.push(error.message));
  await blocked.goto(url);
  await showing(blocked, "dark");
  await blocked.click("#flip");
  check(await showing(blocked, "light"), `with no storage, set_theme() still shows the choice (${await shown(blocked)})`);
  check(blockedErrors.length === 0, `with no storage, no errors (${blockedErrors.join("; ")})`);
  await bare.close();
} finally {
  await browser.close();
  server.close();
  rmSync(out, { recursive: true, force: true });
}

console.log(failed ? `\n${failed} failed (${which})` : `\nall passed (${which})`);
process.exit(failed ? 1 : 0);
