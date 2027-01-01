// clipboard() in a built page: the text is on the browser's clipboard, and
// `copied` is True for two seconds, counted from the last copy; each
// clipboard() has its own; a browser that refuses, or has no clipboard to
// give, says so in `error`. `spidder build` builds tests/fixtures/clipboard,
// a server serves it, and the browser opens it.
//
//     node tests/clipboard.mjs [chrome|firefox|webkit]   (after `cargo build` and `npm ci --prefix tests`)

import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { open } from "./browsers.mjs";

const which = process.argv[2] ?? "chrome";
const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const work = mkdtempSync(path.join(tmpdir(), "spidder-clipboard-"));

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

execFileSync(spidder, ["build", "app.py", "--no-prerender", "--out-dir", work], { cwd: `${root}tests/fixtures/clipboard`, encoding: "utf8" });
const server = createServer((request, response) => {
  const { pathname } = new URL(request.url, "http://localhost");
  const file = path.join(work, pathname.endsWith("/") ? `${pathname}index.html` : pathname);
  if (!existsSync(file)) return void response.writeHead(404).end();
  const type = { ".js": "text/javascript", ".css": "text/css" }[path.extname(file)] ?? "text/html";
  response.writeHead(200, { "content-type": type }).end(readFileSync(file));
}).listen(0);

const browser = await open(which);

/** A page of its own, where `setUp` ran before the app. */
async function visit(setUp) {
  const context = await browser.newContext();
  // The older Chrome is Playwright's headless shell, with no one to ask: it
  // refuses the clipboard unless told. Today's needs only the click.
  if (which === "chrome" && process.env.OLDER) await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  if (setUp) await context.addInitScript(setUp);
  const tab = await context.newPage();
  const errors = [];
  tab.on("pageerror", (error) => errors.push(error.message));
  await tab.goto(`http://127.0.0.1:${server.address().port}/`);
  const shows = (id, text, timeout = 1500) =>
    tab
      .waitForFunction(([id, text]) => document.getElementById(id)?.textContent === text, [id, text], { timeout })
      .then(() => true, () => false);
  return { tab, errors, shows, close: () => context.close() };
}

// A clipboard the test answers for: `said` has the texts, and each copy waits
// for `settle[i](ok)`.
const standIn = () => {
  window.said = [];
  window.settle = [];
  const writeText = (text) => {
    window.said.push(text);
    return new Promise((done, refuse) => window.settle.push((ok) => (ok ? done() : refuse(new DOMException("no", "NotAllowedError")))));
  };
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
};

try {
  // The browser's own clipboard.
  const real = await visit();
  await real.tab.click("#copy");
  const copied = await real.shows("copy", "Copied!");
  check(copied, `a click copies, and \`copied\` says so (${await real.tab.textContent("#error")})`);
  await real.tab.click("#paste");
  await real.tab.keyboard.press("ControlOrMeta+V");
  const pasted = await real.tab
    .waitForFunction(() => document.getElementById("paste").value, null, { timeout: 1500 })
    .then((value) => value.jsonValue(), () => "");
  check(pasted === "pip install spidder", `the text can be pasted (${JSON.stringify(pasted)})`);
  check(await real.shows("copy", "Copy", 4000), "`copied` is False again after a while");
  check(real.errors.length === 0, `no errors (${real.errors.join("; ")})`);
  await real.close();

  const { tab, errors, shows, close } = await visit(standIn);
  const settle = (i, ok) => tab.evaluate(([i, ok]) => window.settle[i](ok), [i, ok]);
  await tab.fill("#command", "pip install spidder-ui");
  await tab.click("#copy");
  check(!(await shows("copy", "Copied!", 200)), "`copied` waits for the browser");
  await settle(0, true);
  check(await shows("copy", "Copied!"), "and is True once it has copied");
  check((await tab.evaluate(() => window.said[0])) === "pip install spidder-ui", "it copies the value there is at the click");

  // Again, 1.2 seconds later: the two seconds start over.
  await tab.waitForTimeout(1200);
  await tab.click("#copy");
  await settle(1, true);
  await tab.waitForTimeout(1300);
  check(await shows("copy", "Copied!", 50), "a second copy starts the two seconds over");
  check(await shows("copy", "Copy", 2000), "after which it ends");

  await tab.click("#tea");
  await settle(2, true);
  check((await shows("tea", "Copied!")) && (await shows("milk", "milk", 50)), "each row has its own");
  await tab.click("#number");
  check((await tab.evaluate(() => window.said[3])) === "1234.5", "a child can be given the function, and a number is its text");
  await settle(3, false);
  check(await shows("error", "The browser didn't allow copying"), "a refusal is in `error`");
  check(await shows("copy", "Copy", 50), "and is not `copied`");

  // Two at once: the last one says how it went.
  await tab.click("#copy");
  await tab.click("#copy");
  await settle(5, true);
  check((await shows("copy", "Copied!")) && (await shows("error", "fine", 50)), "a copy that works clears `error`");
  await settle(4, false);
  check(!(await shows("error", "The browser didn't allow copying", 200)), "an earlier one that ends later changes nothing");

  await tab.click("#milk");
  await tab.click("#hide");
  await settle(6, true);
  await settle(7, true);
  check((await shows("copy", "Copied!")) && errors.length === 0, `a row that is gone is left alone (${errors.join("; ")})`);
  await close();

  const bare = await visit(() => Object.defineProperty(navigator, "clipboard", { value: undefined, configurable: true }));
  await bare.tab.click("#copy");
  check(await bare.shows("error", "Copying needs an https:// page"), "a page without a clipboard says what it needs");
  check(bare.errors.length === 0, `with no errors (${bare.errors.join("; ")})`);
  await bare.close();
} finally {
  await browser.close();
  server.close();
  rmSync(work, { recursive: true, force: true });
}

console.log(failed ? `\n${failed} failed (${which})` : `\nall passed (${which})`);
process.exit(failed ? 1 : 0);
