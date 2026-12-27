// Every element on the page that `spidder dev` serves knows the line of
// Python that makes it (`__rt.placeOf`), and /__spidder/places.json says what
// changes it and which buttons do. Each app named on the command line, or
// every one in examples/ and tests/fixtures/, is opened in a browser and
// each element's place is compared with the Python itself; then
// tests/fixtures/places is asked about, part by part.
//
//     node tests/places.mjs [app.py ...]     (after `cargo build`)

import { spawn } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;

let failed = 0;
const check = (ok, message) => {
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${message}`);
};

const browser = await chromium.launch({
  channel: process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.BREAKPOINTS_CHROME_PATH,
});

/** Serve `app` with `spidder dev`, open it, and give `use` the page and what the server says of its places. */
async function open(app, use) {
  const server = spawn(spidder, ["dev", path.basename(app), "--port", "0"], {
    cwd: path.dirname(app),
    stdio: ["ignore", "pipe", "pipe"],
  });
  const page = await browser.newPage();
  try {
    const base = await new Promise((resolve, reject) => {
      let log = "";
      const read = (chunk) => {
        log += chunk;
        const address = /at (http:\/\/\S+?)\/?\s/.exec(log);
        if (address) resolve(address[1]);
      };
      server.stdout.on("data", read);
      server.stderr.on("data", read);
      server.on("exit", () => reject(new Error(`spidder dev did not start:\n${log}`)));
    });
    await page.goto(base);
    const places = await (await fetch(`${base}/__spidder/places.json`)).json();
    return await use(page, places, base);
  } finally {
    await page.close();
    server.kill();
  }
}

/** Each element in the app, its tag and its place, with the calls it was made in. */
const elements = (page) =>
  page.evaluate(async () => {
    const { placeOf } = await import("/runtime.js");
    const plain = (place) => place && { file: place.file, at: place.at, from: plain(place.from) };
    return [...document.querySelectorAll("#app *")].map((element) => ({
      tag: element.localName,
      id: element.id,
      place: plain(placeOf(element)),
    }));
  });

/** What is wrong with an element's place, read against the Python. */
function wrong({ tag, place }, places, folder) {
  if (!place) return `<${tag}> has no place`;
  // spidder.ui's own elements belong to the call in the project.
  let own = place;
  while (own && !places.files[own.file]) own = own.from;
  if (!own) return `<${tag}> of ${place.file} came from no call in the project`;
  const file = places.files[own.file];
  const known = file.places[own.at];
  if (!known) return `<${tag}> at ${own.at} of ${own.file} is not described`;
  const source = readFileSync(path.resolve(folder, file.path));
  const before = source.subarray(0, own.at).toString();
  const line = before.split("\n").length;
  const column = [...before.slice(before.lastIndexOf("\n") + 1)].length + 1;
  if (known.line !== line || known.column !== column) return `<${tag}> is at ${line}:${column}, not ${known.line}:${known.column}`;
  const name = own === place ? known.element : known.calls?.name;
  if (!name) return `<${tag}> at line ${line} of ${own.file} is ${JSON.stringify(known)}`;
  // The Python there is the call that makes it: `div(`, `div["p-4"](`, `ui.Button(`.
  const text = source.subarray(own.at).toString();
  const written = /^[\w.]+/.exec(text)?.[0].split(".").at(-1);
  if (own === place && known.element.replaceAll("_", "").toLowerCase() !== tag.toLowerCase())
    return `<${tag}> says it is <${known.element}>, line ${line} of ${own.file}`;
  if (written !== name) return `<${tag}> leads to \`${text.split("\n")[0]}\`, line ${line} of ${own.file}, not to ${name}`;
}

const folders = ["examples", "tests/fixtures"];
const apps = process.argv.slice(2).length
  ? process.argv.slice(2)
  : folders
      .flatMap((folder) => readdirSync(root + folder).filter((name) => name.endsWith(".py")).map((name) => `${folder}/${name}`))
      // It opens on an empty page.
      .filter((name) => name !== "tests/fixtures/leaks.py");

/** The app as it opens, then with each of its buttons pressed once: rows, branches and pages made later too. */
async function sweep(name) {
  try {
    return await open(path.resolve(root, name), async (page, places) => {
      const folder = path.dirname(path.resolve(root, name));
      await page.waitForFunction(() => document.querySelector("#app")?.childElementCount, undefined, { timeout: 5000 });
      await page.waitForTimeout(100);
      const found = await elements(page);
      await page.evaluate(() => {
        for (const button of document.querySelectorAll("#app button:not([type=submit])")) button.click();
      });
      await page.waitForTimeout(100);
      const later = await elements(page);
      const bad = [...found, ...later].map((element) => wrong(element, places, folder)).filter(Boolean);
      return { name, count: found.length, later: later.length, bad: [...new Set(bad)] };
    });
  } catch (error) {
    return { name, count: 0, bad: [String(error).split("\n")[0]] };
  }
}

const waiting = [...apps];
const results = [];
await Promise.all(
  Array.from({ length: 4 }, async () => {
    while (waiting.length) results.push(await sweep(waiting.shift()));
  }),
);
for (const { name, count, later, bad } of results.sort((a, b) => a.name.localeCompare(b.name))) {
  check(bad.length === 0 && count > 0, `${name}: ${count} elements, then ${later}${bad.length ? `\n      ${bad.slice(0, 4).join("\n      ")}` : ""}`);
}

// tests/fixtures/places: each element whose id is `name` is made on the line
// its comment `# @name` is on, however it came to be on the page.
const folder = `${root}tests/fixtures/places`;
const marks = new Map();
for (const file of ["app.py", "parts/row.py"]) {
  readFileSync(`${folder}/${file}`, "utf8").split("\n").forEach((line, index) => {
    const mark = /# @([\w-]+)$/.exec(line);
    if (mark) marks.set(mark[1], `${file}:${index + 1}`);
  });
}
await open(`${folder}/app.py`, async (page, places) => {
  const lines = async () =>
    (await elements(page)).filter(({ id }) => id).map(({ id, place }) => {
      let own = place;
      while (own && !places.files[own.file]) own = own.from;
      return [id, own && `${own.file}:${places.files[own.file].places[own.at]?.line}`];
    });
  const right = async (what, ...expected) => {
    const found = await lines();
    const off = found.filter(([id, line]) => marks.get(id) !== line);
    const missing = expected.filter((id) => !found.some(([known]) => known === id));
    check(off.length === 0 && missing.length === 0, `${what}${off.length ? `: wrong ${JSON.stringify(off)}` : ""}${missing.length ? `: not on the page ${missing}` : ""}`);
  };
  await page.waitForSelector("#app-root");
  await right("the page as it opens, children and spidder.ui's elements among it", "fixed", "panel-title", "child", "buy", "in-card", "home", "row");
  await page.fill("#typed", "two");
  await page.click("#add");
  await page.waitForFunction(() => document.querySelectorAll("#row").length === 2);
  await page.click("#open");
  await page.waitForSelector("#inside");
  await right("a row and a branch that came later", "inside", "delete");
  await page.click("#go");
  await page.waitForSelector("#item");
  await right("another page of the Router's", "item");

  // The call that made each component is known too, so a prop leads to
  // what was passed for it.
  const callOf = (selector) =>
    page.evaluate(async (selector) => {
      const { placeOf } = await import("/runtime.js");
      const { from } = placeOf(document.querySelector(selector));
      return from && { file: from.file, at: from.at };
    }, selector);
  const described = (call) => call && places.files[call.file].places[call.at];
  check((await callOf("#app-root")) === null, "nothing called the component on the page itself");
  check(described(await callOf("#panel-title"))?.calls?.name === "Panel", "an element in a component knows its call");
  check((await callOf("#child")) === null, "a child belongs to the caller that wrote it, not to the component it is given to");
  check(described(await callOf("#item"))?.router === true, "a page was made by its Router");
  await page.evaluate(() => document.querySelectorAll("#delete")[0].click());
  check(described(await callOf("#row"))?.calls?.name === "Row", "a row knows its call");

  const alone = await page.evaluate(async () => {
    const [{ placeOf }, { Home }] = await Promise.all([import("/runtime.js"), import("/app.js")]);
    return placeOf(Home()).from;
  });
  check(alone === null, "a component JavaScript makes itself isn't given the call before it");

  check(!/place|\$from|app\.py/.test(await page.locator("#app").innerHTML()), "nothing is written on the elements themselves");
});

await browser.close();
console.log(failed === 0 ? "\nall place checks passed" : `\n${failed} place check(s) failed`);
process.exit(failed === 0 ? 0 : 1);
