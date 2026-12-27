// Click to code: Alt+X on the page `spidder dev` serves, a click on a part
// of it, and a box says which line of Python makes it, what changes it and
// what it changes. Until then nothing of it is on the page, the app never
// feels the click that chooses, and what the app shows is only ever text in
// the box. tests/fixtures/places is asked, whose `# @name` comments mark the
// line of the element with that id.
//
//     node tests/inspect.mjs [chrome|firefox|webkit]   (after `cargo build` and `npm ci --prefix tests`)

import { execFileSync, spawn } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { chromium, firefox, webkit } from "playwright";

const which = process.argv[2] ?? "chrome";
const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const folder = path.join(root, "tests", "fixtures", "places");

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

/** The line a comment `# @name` is on. */
const marks = new Map();
for (const file of ["app.py", "parts/row.py"]) {
  readFileSync(path.join(folder, file), "utf8").split(/\r?\n/).forEach((line, index) => {
    const mark = /# @([\w-]+)$/.exec(line);
    if (mark) marks.set(mark[1], index + 1);
  });
}

/** `spidder dev` in `cwd`, its address, and what it printed as it began. */
const servers = [];
async function serve(cwd) {
  const env = { ...process.env };
  delete env.WSL_DISTRO_NAME;
  delete env.SPIDDER_EDITOR;
  const server = spawn(spidder, ["dev", "app.py", "--port", "0"], { cwd, env, stdio: ["ignore", "pipe", "inherit"] });
  servers.push(server);
  return new Promise((resolve, reject) => {
    let log = "";
    server.stdout.on("data", (chunk) => {
      log += chunk;
      const address = /at (http:\/\/\S+?)\/?\s/.exec(log);
      // All it says, it says at once.
      if (address && log.includes("Ctrl+C")) setTimeout(() => resolve([address[1], log]), 100);
    });
    server.on("exit", () => reject(new Error(`spidder dev did not start:\n${log}`)));
  });
}
const [url, log] = await serve(folder);
const browser =
  which === "firefox"
    ? await firefox.launch()
    : which === "webkit"
      ? await webkit.launch()
      : await chromium.launch({
          channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
          executablePath: process.env.BREAKPOINTS_CHROME_PATH,
        });

try {
  const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
  page.setDefaultTimeout(5000);
  const errors = [];
  const asked = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (request) => asked.push(new URL(request.url()).pathname));
  await page.goto(url);
  await page.waitForSelector("#app-root");
  await page.waitForLoadState("networkidle").catch(() => {});

  const box = page.locator("spidder-inspect .box");
  const mark = page.locator("spidder-inspect .mark");
  const does = (what) => page.locator(`spidder-inspect [data-do=${what}]`);
  const middle = async (selector) => {
    const { x, y, width, height } = await page.locator(selector).first().boundingBox();
    return [x + width / 2, y + height / 2];
  };
  /** Choose the part at the middle of `selector`, and read the box. */
  const ask = async (selector) => {
    await page.locator(selector).first().scrollIntoViewIfNeeded();
    await page.keyboard.press("Alt+x");
    await page.waitForSelector("spidder-inspect[data-picking]");
    await page.mouse.click(...(await middle(selector)));
    await box.waitFor();
    if ((await does("more").count()) && (await does("more").textContent()) === "More") await does("more").click();
    return (await box.innerText()).replace(/\s*\n\s*/g, "\n");
  };
  const from = (name, file = "app.py") => `from ${file} line ${marks.get(name)}`;

  check(/press (Alt|Option)\+X/.test(log), "the terminal says how to ask");
  check((await page.locator("spidder-inspect").count()) === 0, "nothing of it is on the page until it is asked for");
  check(!asked.includes("/__spidder/places.json"), "nor has the page asked what its places are");

  await page.keyboard.press("Alt+x");
  await page.waitForSelector("spidder-inspect[data-picking]");
  check((await page.locator("spidder-inspect .hint").innerText()).includes("Esc to stop"), "the shortcut says what to do next");
  await page.mouse.move(...(await middle("#more")));
  await mark.waitFor();
  check((await mark.innerText()) === `button · line ${marks.get("more")}`, "the part under the pointer is marked, with its line");
  await page.keyboard.press("Escape");
  check((await page.locator("spidder-inspect").count()) === 0, "Escape takes it all away");

  // What it says of a part.
  let says = await ask("#total");
  check(says.startsWith(`p ${from("total")}\n`), "a part leads to its line");
  check(says.includes("Changes when open or count changes."), "what changes it is said in a sentence");
  check(/total is 20, line \d+\ncount is 1, line \d+\nprice is 20, line \d+/.test(says), "with the values it shows, and what they are worked out from");
  check(says.includes(`Clicking “More”, line ${marks.get("more")}`) && says.includes(`Clicking “Reset”, line ${marks.get("reset")}`), "and the buttons that change them");
  const link = await box.getByText("Open in editor").getAttribute("href");
  const column = readFileSync(path.join(folder, "app.py"), "utf8").split(/\r?\n/)[marks.get("total") - 1].search(/\S/) + 1;
  const file = decodeURIComponent(pathToFileURL(path.join(folder, "app.py")).pathname);
  check(decodeURIComponent(link) === `vscode://file${file}:${marks.get("total")}:${column}`, `Open in editor is a link to that line: ${link}`);

  const overlap = await page.evaluate(() => {
    const [a, b] = [document.querySelector("spidder-inspect").shadowRoot.querySelector(".box"), document.querySelector("#total")].map((element) => element.getBoundingClientRect());
    return a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
  });
  check(!overlap, "the box isn't on what it is about");

  await page.locator("#more").click();
  check((await page.locator("#total").innerText()) === "Total: 40", "the app works as usual beside the box");
  await box.getByText("count is 2").waitFor();
  check(true, "and the box follows the app's values");
  await does("close").click();
  check((await page.locator("spidder-inspect").count()) === 0, "the cross closes it");

  // The click that chooses a part isn't a click on the app.
  says = await ask("#more");
  check((await page.locator("#total").innerText()) === "Total: 40", "choosing a button doesn't press it");
  check(says.includes("Clicking it sets count.") && says.includes(`“Total: 40”, line ${marks.get("total")}`), "a button says what it sets, and what that updates");
  check(says.includes(`“Buy”, line ${marks.get("buy")}`), "by what it says on the page, for a component of spidder.ui too");

  says = await ask("#delete");
  check(says.startsWith(`button ${from("delete", "parts/row.py")}\n`) && says.includes("Clicking it sets todos."), "a button in a component of its own leads through its callback to the state it sets");
  check(/Row, made on app\.py line \d+/.test(says), "and says where that component is made");
  says = await ask("#panel-title");
  check(says.includes("Changes when count changes.") && says.includes("title is 'Panel 2'"), "a prop leads to what it was given");
  says = await ask("#in-card");
  check(says.includes("cart is [], parts/store.py line") && says.includes("Clicking “Buy”"), "shared state is followed to its file");
  says = await ask("#fixed");
  check(says.includes("Never changes."), "what never changes says so");

  // A button that is greyed out lets the pointer through.
  await page.locator("#reset").click();
  await page.waitForFunction(() => document.querySelector("#buy").disabled);
  says = await ask("#buy");
  check(says.startsWith(`Button ${from("buy")}\n`) && says.includes("Greyed out because count is 0."), "a greyed-out button says why");
  says = await ask("#send");
  check(says.includes("Greyed out. That depends on text (now '') and count (now 0)."), "with several reasons, it says what it depends on");
  says = await ask("#buy");
  await does("outer").click();
  check((await box.innerText()).startsWith(`div ${from("app-root")}`), "Parent goes to the part it is in");

  // What the app shows is text, whatever it is.
  await page.keyboard.press("Escape");
  await page.fill("#typed", `<img src=x onerror="window.__ran = true">`);
  says = await ask("#typed");
  check(says.includes("<img src=x"), "a value is shown as it is");
  await page.locator("#add").click();
  await page.waitForFunction(() => document.querySelectorAll("#row").length > 2);
  await ask("#reset");
  const ran = await page.evaluate(() => [window.__ran, document.querySelector("spidder-inspect").shadowRoot.querySelectorAll("img, script").length]);
  check(!ran[0] && ran[1] === 0, "and never becomes HTML in the box");

  // Nothing outside a modal dialog can be clicked: the box goes in with it.
  await page.keyboard.press("Escape");
  await page.evaluate(() => {
    const dialog = document.createElement("dialog");
    document.body.append(dialog);
    dialog.append(document.querySelector("#app"));
    dialog.showModal();
  });
  says = await ask("#total");
  check(says.startsWith(`p ${from("total")}\n`), "a part of a modal dialog can be asked about");
  await page.keyboard.press("Escape");
  check(await page.evaluate(() => document.querySelector("dialog").open), "and the Escape that closes the box leaves the dialog open");
  await page.keyboard.press("Escape");
  check(!(await page.evaluate(() => document.querySelector("dialog").open)), "the next one is the app's");

  check(errors.length === 0, `nothing goes wrong on the page${errors.length ? `: ${errors[0]}` : ""}`);

  // The settings: other keys, another editor, or none of it. The folder's
  // name is one a link has to escape.
  const settings = mkdtempSync(path.join(tmpdir(), "spidder é & {line} "));
  cpSync(folder, settings, { recursive: true });
  const started = async (lines) => {
    writeFileSync(path.join(settings, "pyproject.toml"), `[tool.spidder]\n${lines}\n`);
    const [address, log] = await serve(settings);
    await page.goto(address);
    await page.waitForSelector("#app-root");
    return log;
  };
  const said = await started('inspect = "ctrl+shift+1"  # Alt+X is taken\neditor = "cursor"');
  check(said.includes("press Ctrl+Shift+1 on the page"), "the terminal names the shortcut that is set");
  await page.keyboard.press("Alt+x");
  await page.keyboard.press("Control+1");
  check((await page.locator("spidder-inspect").count()) === 0, "Alt+X is the app's then");
  await page.keyboard.press("Control+Shift+Digit1");
  await page.waitForSelector("spidder-inspect[data-picking]");
  await page.mouse.click(...(await middle("#total")));
  const other = await box.getByText("Open in editor").getAttribute("href");
  const copy = pathToFileURL(path.join(settings, "app.py")).pathname;
  check(other.startsWith("cursor://file/") && new URL(other).pathname.replace(/:\d+:\d+$/, "") === copy.replaceAll("&", "%26"), `the link opens the editor that is set: ${other}`);

  const off = await started("inspect = false");
  await page.keyboard.press("Alt+x");
  const answers = await page.evaluate(() => Promise.all(["inspect.js", "places.json"].map(async (name) => (await fetch(`/__spidder/${name}`)).status)));
  const module = await page.evaluate(async () => (await fetch("/app.js")).text());
  check(!off.includes("see its Python") && (await page.locator("spidder-inspect").count()) === 0 && answers.join() === "404,404" && !module.includes("$from"), "inspect = false takes all of it away");
  for (const server of servers.splice(1)) server.kill();
  rmSync(settings, { recursive: true });

  if (which === "chrome") {
    const out = mkdtempSync(path.join(tmpdir(), "spidder-inspect-"));
    execFileSync(spidder, ["build", "app.py", "--out-dir", out], { cwd: folder });
    const built = readdirSync(out, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile());
    const text = built.map((entry) => readFileSync(path.join(entry.parentPath, entry.name), "utf8")).join("\n");
    check(built.length > 1 && !/spidder-inspect|__spidder\/|places\.json|\$from/.test(text), "a built site has none of it");
    rmSync(out, { recursive: true });
  }
} finally {
  await browser.close();
  for (const server of servers) server.kill();
}
console.log(failed === 0 ? `\nall inspect checks passed (${which})` : `\n${failed} inspect check(s) failed (${which})`);
process.exit(failed === 0 ? 0 : 1);
