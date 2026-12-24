// When the last page_title() leaves, the project's title comes back, also on
// a pre-rendered page, whose HTML names it with its own page_title(): the
// tab must not keep the first page's title, nor a path with no HTML of its
// own, which is shown the home page's. `spidder build` pre-renders
// tests/fixtures/prerender-titles (it does by default, with a browser on the
// machine), a server serves it as a host would, and Chrome opens each page
// and moves to the others.
//
//     node tests/prerender-titles.mjs     (after `cargo build` and `npm ci --prefix tests`)

import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const out = mkdtempSync(path.join(tmpdir(), "spidder-titles-"));
const built = execFileSync(spidder, ["build", "app.py", "--no-css", "--out-dir", out], {
  cwd: `${root}tests/fixtures/prerender-titles`,
  encoding: "utf8",
});

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

check(built.includes("(the HTML of /about, made in "), "built with each page's HTML (pre-rendered by default)");
const about = readFileSync(path.join(out, "about", "index.html"), "utf8");
check(about.includes("<title>About</title>"), "the HTML of /about is named by its page_title()");

// A page's own file, else the app's page, as a host serves them.
const server = createServer((request, response) => {
  const url = new URL(request.url, "http://localhost");
  const file = path.join(out, decodeURIComponent(url.pathname));
  const found = file.startsWith(out) && existsSync(file) && path.extname(file);
  const page = path.join(out, url.pathname.replace(/\/?$/, "/"), "index.html");
  const served = found ? file : existsSync(page) ? page : path.join(out, "index.html");
  response.writeHead(200, { "content-type": served.endsWith(".js") ? "text/javascript" : "text/html" });
  response.end(readFileSync(served));
}).listen(0);
const base = `http://127.0.0.1:${server.address().port}`;

const browser = await chromium.launch({
  channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.BREAKPOINTS_CHROME_PATH,
});

const headings = { "/": "Team", "/about": "About", "/plain": "Plain", "/people/ada": "Person ada" };
const titles = { "/": "Team directory", "/about": "About", "/plain": "Fallback title", "/people/ada": "Fallback title" };

try {
  // Opened at each page, then through the app's links to the others: the
  // tab says what that page names itself, or the project's title.
  // /people/ada has no HTML of its own: the server shows it the home page's,
  // named "Team directory", as Netlify, Vercel and `spidder preview` do.
  const routes = [["/about", "/plain"], ["/", "/about", "/plain"], ["/plain", "/about", "/plain"], ["/people/ada", "/", "/people/ada"]];
  for (const [start, ...steps] of routes) {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    // The app is built once the page has loaded: module scripts run first.
    await page.goto(base + start);
    const seen = [];
    for (const [index, to] of [start, ...steps].entries()) {
      if (index > 0) await page.click(`nav a[href="${to}"]`);
      await page.waitForFunction(
        ([path, heading]) => location.pathname === path && document.querySelector("#app h1")?.textContent === heading,
        [to, headings[to]],
      );
      seen.push(await page.title());
    }
    const expected = [start, ...steps].map((to) => titles[to]);
    const route = [start, ...steps].join(" -> ");
    check(seen.join(" | ") === expected.join(" | "), `opened at ${route}: the tab says ${expected.join(", ")} (${seen.join(", ")})`);
    check(errors.length === 0, `opened at ${route}: no errors (${errors.join("; ")})`);
    await page.close();
  }
} finally {
  await browser.close();
  server.close();
  rmSync(out, { recursive: true, force: true });
}

console.log(failed === 0 ? "\nall title checks passed" : `\n${failed} title check(s) failed`);
process.exit(failed === 0 ? 0 : 1);
