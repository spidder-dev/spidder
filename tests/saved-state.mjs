// saved_state() in a built page: a value is there after a reload and in the
// app's other tabs; two apps at one address keep their own; a value an older
// version kept, of another kind, is left alone; what is not plain data is
// refused; and a browser that keeps nothing still runs the app. `spidder
// build` builds tests/fixtures/saved, a server serves it, and the browser
// opens it.
//
//     node tests/saved-state.mjs [chrome|firefox|webkit]   (after `cargo build` and `npm ci --prefix tests`)

import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { open } from "./browsers.mjs";

const which = process.argv[2] ?? "chrome";
const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const work = mkdtempSync(path.join(tmpdir(), "spidder-saved-"));

/** Build the app in `folder` for `/<name>/`. */
const build = (folder, name) =>
  execFileSync(spidder, ["build", "app.py", "--no-prerender", "--base", `/${name}/`, "--out-dir", path.join(work, "out", name)], { cwd: folder, encoding: "utf8" });

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

const fixture = `${root}tests/fixtures/saved`;
build(fixture, "one");
// The same app under another name, at the same address.
const second = path.join(work, "second");
cpSync(fixture, second, { recursive: true });
writeFileSync(path.join(second, "pyproject.toml"), '[project]\nname = "another"\n');
build(second, "two");

const server = createServer((request, response) => {
  const { pathname } = new URL(request.url, "http://localhost");
  const file = path.join(work, "out", pathname.endsWith("/") ? `${pathname}index.html` : pathname);
  if (request.method !== "GET" || !existsSync(file)) {
    response.writeHead(409, { "content-type": "application/json" }).end('{"detail": "no"}');
    return;
  }
  const type = { ".js": "text/javascript", ".css": "text/css" }[path.extname(file)] ?? "text/html";
  response.writeHead(200, { "content-type": type }).end(readFileSync(file));
}).listen(0);
const at = (name) => `http://127.0.0.1:${server.address().port}/${name}/`;
const key = (name) => `spidder-saved:saved-fixture:${name}`;

const browser = await open(which);
const shows = (tab, id, text) =>
  tab
    .waitForFunction(([id, text]) => document.getElementById(id)?.textContent === text, [id, text], { timeout: 5000 })
    .then(() => true, () => false);

try {
  const context = await browser.newContext();
  const tab = await context.newPage();
  const errors = [];
  tab.on("pageerror", (error) => errors.push(error.message));
  await tab.goto(at("one"));
  check((await shows(tab, "cart", "empty")) && (await shows(tab, "prefs", "1 0")), "a first visit shows the starting values");
  check((await tab.evaluate(() => localStorage.length)) === 0, "and keeps nothing yet");

  await tab.fill("#name", "Ada");
  check(await shows(tab, "greeting", "Hello Ada"), "another component that asks for the name shares the value");
  for (const id of ["add", "size", "sign-in", "add-count"]) await tab.click(`#${id}`);
  check((await shows(tab, "cart", "tea")) && (await shows(tab, "count", "1")), "setting shows the value at once");
  await tab.reload();
  check((await shows(tab, "greeting", "Hello Ada")) && (await tab.inputValue("#name")) === "Ada", "text is there after a reload");
  check(await shows(tab, "cart", "tea"), "so is shared state, a list");
  check(await shows(tab, "prefs", "2 1"), "and a dict");
  check(await shows(tab, "user", "Ada"), "and one that started as None");
  check(await shows(tab, "count", "0"), "a plain state() starts again");

  const other = await context.newPage();
  await other.goto(at("one"));
  check(await shows(other, "cart", "tea"), "a new tab has them");
  await other.click("#add");
  check(await shows(tab, "cart", "tea, tea"), "a change in one tab shows in the other");
  await tab.click("#add");
  check(await shows(other, "cart", "tea, tea, tea"), "and back, from the newer value");
  await tab.click("#sign-out");
  check(await shows(other, "user", "nobody"), "None is a value too");
  await tab.reload();
  check(await shows(tab, "user", "nobody"), "and is kept");

  await tab.click("#refused");
  await tab.waitForFunction(() => document.getElementById("error").textContent !== "", null, { timeout: 5000 });
  check(await shows(tab, "cart", "tea, tea, tea"), "what a refused request showed early is put back");
  check((await tab.evaluate((key) => localStorage.getItem(key), key("cart"))) === '["tea","tea","tea"]', "in what is kept as well");

  const apart = await context.newPage();
  await apart.goto(at("two"));
  check((await shows(apart, "cart", "empty")) && (await shows(apart, "greeting", "Hello")), "another app at the address has its own values");
  await apart.click("#add");
  check((await shows(apart, "cart", "tea")) && (await shows(tab, "cart", "tea, tea, tea")), "and does not change this one's");
  check(errors.length === 0, `no errors (${errors.join("; ")})`);

  await tab.click("#set");
  await tab.waitForTimeout(100);
  check(errors.some((error) => error.includes(`saved_state('cart') can't keep a value of type set`)), `a set in the list is refused (${errors.join("; ")})`);
  check(await shows(tab, "cart", "tea, tea, tea"), "and changes nothing");

  // What another version of the app, or something else, left behind.
  await tab.evaluate(([cart, name, prefs]) => {
    localStorage.setItem(cart, '"text"');
    localStorage.setItem(name, "{broken");
    localStorage.setItem(prefs, "[]");
  }, [key("cart"), key("name"), key("prefs")]);
  await tab.reload();
  check(await shows(tab, "cart", "empty"), "a kept value of another kind is left alone");
  check(await shows(tab, "greeting", "Hello"), "so is one that can't be read");
  check(await shows(tab, "prefs", "1 0"), "and a list where a dict goes");
  await tab.click("#add");
  await tab.reload();
  check(await shows(tab, "cart", "tea"), "the next change replaces it");
  await other.evaluate(() => localStorage.clear());
  check(await shows(tab, "cart", "empty"), "clearing the storage in another tab starts afresh");
  await context.close();

  // A browser that keeps nothing, and one with no room left.
  const blocks = {
    "no storage": () =>
      Object.defineProperty(window, "localStorage", {
        get() {
          throw new DOMException("blocked", "SecurityError");
        },
      }),
    "a full storage": () => {
      Storage.prototype.setItem = () => {
        throw new DOMException("full", "QuotaExceededError");
      };
    },
  };
  for (const [name, block] of Object.entries(blocks)) {
    const bare = await browser.newContext();
    await bare.addInitScript(block);
    const page = await bare.newPage();
    const thrown = [];
    const warned = [];
    page.on("pageerror", (error) => thrown.push(error.message));
    page.on("console", (message) => message.type() === "warning" && warned.push(message.text()));
    await page.goto(at("one"));
    await page.click("#add");
    await page.click("#add");
    check(await shows(page, "cart", "tea, tea"), `with ${name}, the app works`);
    const said = warned.filter((text) => text.includes("did not keep it"));
    check(thrown.length === 0 && said.length === 1, `with ${name}, no errors and one warning (${[...thrown, ...said].join("; ")})`);
    await bare.close();
  }
} finally {
  await browser.close();
  server.close();
  rmSync(work, { recursive: true, force: true });
}

console.log(failed ? `\n${failed} failed (${which})` : `\nall passed (${which})`);
process.exit(failed ? 1 : 0);
