// Time the benchmark apps in bench/dist (node bench/build.mjs first):
//   node bench/run.mjs [--runs N] [--only spidder,solid] [--ops "remove,swap"] [--headed]
//
// Each operation follows the js-framework-benchmark's own steps: the same
// warm-up clicks, a forced garbage collection, and the same CPU slowdowns
// (4x for partial update, select, swap and clear; 2x for remove). Each run
// is a fresh page, and the frameworks take turns.
//
// One difference: the benchmark reads each duration from a Chrome
// performance trace, from the click event to the end of the next paint.
// This times the same span from inside the page: from just before the click
// to just after the next frame is painted (a message posted from
// requestAnimationFrame). It is simpler and close, but not identical, so
// compare these numbers with each other, not with the benchmark's own table.
//
// After every timed click, the page is checked the way the benchmark checks
// it, so an app that does the wrong thing fails instead of looking fast.

import { createServer } from "node:http";
import { readFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { cpus, totalmem } from "node:os";
import { chromium } from "playwright";

const bench = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : fallback;
};
const runs = Number(option("--runs", "15"));
const frameworks = option("--only", "vanillajs,spidder,solid,svelte,react-hooks").split(",");
// Operations whose name contains one of these words; all of them by default.
const only = option("--ops", "").split(",").filter(Boolean);

if (!existsSync(join(bench, "dist", "spidder", "main.js"))) {
  console.error("Build the apps first: node bench/build.mjs");
  process.exit(2);
}

// The apps from bench/dist, and the shared stylesheet and its icon font from bench/.
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2" };
const server = createServer((req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^\/+/, "");
  const file = join(bench, /^(css|fonts)\//.test(path) ? "" : "dist", path.endsWith("/") || path === "" ? join(path, "index.html") : path);
  if (!file.startsWith(bench) || !existsSync(file)) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, { "Content-Type": types[extname(file)] ?? "application/octet-stream" }).end(readFileSync(file));
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const base = `http://127.0.0.1:${server.address().port}`;

// --- Page helpers ------------------------------------------------------------

const row = (n, rest = "") => `tbody>tr:nth-of-type(${n})${rest}`;

async function click(page, selector) {
  await page.evaluate((s) => {
    const el = document.querySelector(s);
    if (!el) throw new Error(`no element ${s}`);
    el.click();
  }, selector);
}

/** Click, and the milliseconds until the next frame has been painted. */
function timedClick(page, selector) {
  return page.evaluate(
    (s) =>
      new Promise((resolve, reject) => {
        const el = document.querySelector(s);
        if (!el) return reject(new Error(`no element ${s}`));
        const start = performance.now();
        el.click();
        requestAnimationFrame(() => {
          const channel = new MessageChannel();
          channel.port1.onmessage = () => resolve(performance.now() - start);
          channel.port2.postMessage(null);
        });
      }),
    selector,
  );
}

/** Wait until `selector`'s text contains `text` (or the element exists, with no text). */
async function expect(page, selector, text) {
  await page.waitForFunction(
    ([s, t]) => {
      const el = document.querySelector(s);
      return el && (t === undefined || el.textContent.includes(t));
    },
    [selector, text],
    { timeout: 10_000 },
  );
}

async function expectGone(page, selector) {
  await page.waitForFunction((s) => !document.querySelector(s), selector, { timeout: 10_000 });
}

async function expectClass(page, selector, cls) {
  await page.waitForFunction(([s, c]) => document.querySelector(s)?.classList.contains(c), [selector, cls], { timeout: 10_000 });
}

async function createAndClear(page, times) {
  for (let i = 0; i < times; i++) {
    await click(page, "#run");
    await expect(page, row(1, ">td:nth-of-type(1)"), String(i * 1000 + 1));
    await click(page, "#clear");
    await expectGone(page, row(1000, ">td:nth-of-type(1)"));
  }
}

// --- The operations, as the benchmark defines them ---------------------------

const operations = [
  {
    name: "create rows",
    detail: "creating 1,000 rows",
    async init(page) {
      await createAndClear(page, 5);
    },
    run: "#run",
    async check(page) {
      await expect(page, row(1000, ">td:nth-of-type(1)"), "6000");
    },
  },
  {
    name: "replace all rows",
    detail: "updating all 1,000 rows",
    async init(page) {
      for (let i = 0; i < 5; i++) {
        await click(page, "#run");
        await expect(page, row(1, ">td:nth-of-type(1)"), String(i * 1000 + 1));
      }
    },
    run: "#run",
    async check(page) {
      await expect(page, row(1, ">td:nth-of-type(1)"), "5001");
    },
  },
  {
    name: "partial update",
    detail: "updating every 10th row for 1,000 rows",
    slowdown: 4,
    async init(page) {
      await click(page, "#run");
      await expect(page, row(1000, ">td:nth-of-type(1)"));
      for (let i = 0; i < 3; i++) {
        await click(page, "#update");
        await expect(page, row(991, ">td:nth-of-type(2)>a"), " !!!".repeat(i + 1));
      }
    },
    run: "#update",
    async check(page) {
      await expect(page, row(991, ">td:nth-of-type(2)>a"), " !!!".repeat(4));
    },
  },
  {
    name: "select row",
    detail: "highlighting a selected row",
    slowdown: 4,
    async init(page) {
      await click(page, "#run");
      await expect(page, row(1000, ">td:nth-of-type(1)"), "1000");
      await click(page, row(5, ">td:nth-of-type(2)>a"));
      await expectClass(page, row(5), "danger");
    },
    run: row(2, ">td:nth-of-type(2)>a"),
    async check(page) {
      await expectClass(page, row(2), "danger");
      const selected = await page.evaluate(() => document.querySelectorAll("tbody>tr.danger").length);
      if (selected !== 1) throw new Error(`${selected} rows selected`);
    },
  },
  {
    name: "swap rows",
    detail: "swap 2 rows for table with 1,000 rows",
    slowdown: 4,
    async init(page) {
      await click(page, "#run");
      await expect(page, row(1000, ">td:nth-of-type(1)"));
      for (let i = 0; i <= 5; i++) {
        await click(page, "#swaprows");
        await expect(page, row(999, ">td:nth-of-type(1)"), i % 2 === 0 ? "2" : "999");
      }
    },
    run: "#swaprows",
    async check(page) {
      // Six warm-up swaps put the rows back; the timed one swaps them again.
      await expect(page, row(999, ">td:nth-of-type(1)"), "2");
      await expect(page, row(2, ">td:nth-of-type(1)"), "999");
    },
  },
  {
    name: "remove row",
    detail: "removing one row",
    slowdown: 2,
    async init(page) {
      await click(page, "#run");
      await expect(page, row(1000, ">td:nth-of-type(1)"));
      for (let i = 0; i < 5; i++) {
        const n = 5 - i + 4;
        await expect(page, row(n, ">td:nth-of-type(1)"), String(n));
        await click(page, row(n, ">td:nth-of-type(3)>a>span:nth-of-type(1)"));
        await expect(page, row(n, ">td:nth-of-type(1)"), String(4 + 5 + 1));
      }
    },
    run: row(4, ">td:nth-of-type(3)>a>span:nth-of-type(1)"),
    async check(page) {
      // Rows 5 to 9 went in the warm-up, so row 4 is now the one with id 10.
      await expect(page, row(4, ">td:nth-of-type(1)"), "10");
    },
  },
  {
    name: "create many rows",
    detail: "creating 10,000 rows",
    async init(page) {
      await createAndClear(page, 5);
    },
    run: "#runlots",
    async check(page) {
      await expect(page, row(10000, ">td:nth-of-type(2)>a"));
    },
  },
  {
    name: "append rows to large table",
    detail: "appending 1,000 to a table of 1,000 rows",
    async init(page) {
      await createAndClear(page, 5);
      await click(page, "#run");
      await expect(page, row(1000, ">td:nth-of-type(1)"));
    },
    run: "#add",
    async check(page) {
      await expect(page, row(2000, ">td:nth-of-type(1)"));
    },
  },
  {
    name: "clear rows",
    detail: "clearing a table with 1,000 rows",
    slowdown: 4,
    async init(page) {
      await createAndClear(page, 5);
      await click(page, "#run");
      await expect(page, row(1, ">td:nth-of-type(1)"), "5001");
    },
    run: "#clear",
    async check(page) {
      await expectGone(page, row(1, ">td:nth-of-type(1)"));
    },
  },
];

// --- Running -------------------------------------------------------------------

const browser = await chromium.launch({
  channel: process.env.BENCH_CHROME_PATH ? undefined : "chrome",
  executablePath: process.env.BENCH_CHROME_PATH,
  headless: !args.includes("--headed"),
  args: ["--js-flags=--expose-gc"],
});
const chromeVersion = browser.version();

async function freshPage(framework) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  const cdp = await page.context().newCDPSession(page);
  await page.goto(`${base}/${framework}/`, { waitUntil: "networkidle" });
  await expect(page, "#run");
  return { page, cdp };
}

const median = (values) => {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = sorted.length >> 1;
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
};

// The frameworks take turns, one run each, so a machine that slows down or
// speeds up partway (heat, power saving, another program) affects them all
// alike instead of whichever happened to run then.
const results = { durations: {}, memory: {} };
for (const framework of frameworks) results.durations[framework] = {};
const chosen = operations.filter((op) => !only.length || only.some((word) => op.name.includes(word)));
for (const op of chosen) {
  const samples = Object.fromEntries(frameworks.map((f) => [f, []]));
  for (let i = 0; i < runs; i++) {
    for (const framework of frameworks) {
      const { page, cdp } = await freshPage(framework);
      try {
        await op.init(page);
        await cdp.send("HeapProfiler.collectGarbage");
        if (op.slowdown) await cdp.send("Emulation.setCPUThrottlingRate", { rate: op.slowdown });
        samples[framework].push(await timedClick(page, op.run));
        if (op.slowdown) await cdp.send("Emulation.setCPUThrottlingRate", { rate: 1 });
        await op.check(page);
      } catch (error) {
        throw new Error(`${framework}, ${op.name}: ${error.message}`);
      } finally {
        await page.close();
      }
    }
  }
  for (const framework of frameworks) {
    results.durations[framework][op.name] = { median: median(samples[framework]), samples: samples[framework] };
  }
  process.stdout.write(`${op.name.padEnd(28)} ${frameworks.map((f) => `${f} ${median(samples[f]).toFixed(1)}`).join("  ")}\n`);
}

// Memory: the JavaScript heap after loading, and after creating 1,000 rows.
const memory = Object.fromEntries(frameworks.map((f) => [f, { ready: [], run: [] }]));
for (let i = 0; i < Math.min(runs, 5); i++) {
  for (const framework of frameworks) {
    const { page, cdp } = await freshPage(framework);
    await cdp.send("HeapProfiler.collectGarbage");
    memory[framework].ready.push((await cdp.send("Runtime.getHeapUsage")).usedSize);
    await click(page, "#run");
    await expect(page, row(1000, ">td:nth-of-type(1)"));
    await cdp.send("HeapProfiler.collectGarbage");
    memory[framework].run.push((await cdp.send("Runtime.getHeapUsage")).usedSize);
    await page.close();
  }
}
for (const framework of frameworks) {
  results.memory[framework] = { ready: median(memory[framework].ready), run: median(memory[framework].run) };
}
await browser.close();
server.close();

// --- Report ----------------------------------------------------------------------

const sizes = JSON.parse(readFileSync(join(bench, "dist", "sizes.json"), "utf8"));
// On Linux, whether the machine ran on battery: numbers taken on battery
// (or with a power-saving CPU governor) are slower and noisier.
const readFirst = (paths) => {
  for (const path of paths) {
    try {
      return readFileSync(path, "utf8").trim();
    } catch {}
  }
  return null;
};
const onPower = readFirst(["AC", "AC0", "ADP0", "ADP1"].map((name) => `/sys/class/power_supply/${name}/online`));
const governor = readFirst(["/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"]);
const power = [onPower === "0" ? "on battery" : onPower === "1" ? "on mains power" : null, governor && `${governor} governor`]
  .filter(Boolean)
  .join(", ");
const machine = `${cpus()[0].model.trim()}, ${cpus().length} threads, ${Math.round(totalmem() / 2 ** 30)} GB, ${process.platform}${power ? `, ${power}` : ""}`;
const date = new Date().toISOString().slice(0, 10);
const names = { vanillajs: "plain JS", spidder: "spidder", solid: "Solid", svelte: "Svelte", "react-hooks": "React" };
const versions = JSON.parse(readFileSync(join(bench, "package.json"), "utf8")).devDependencies;
const label = (f) => {
  const v = { solid: versions["solid-js"], svelte: versions.svelte, "react-hooks": versions.react }[f];
  return v ? `${names[f]} ${v}` : names[f];
};

const lines = [];
lines.push(`Chrome ${chromeVersion}, ${machine}. ${runs} runs of each operation; the median, in milliseconds,`);
lines.push(`with the factor against plain JS in brackets (lower is better). ${date}.`);
lines.push("");
lines.push(`| Operation | ${frameworks.map(label).join(" | ")} |`);
lines.push(`|---|${frameworks.map(() => "--:").join("|")}|`);
const factors = Object.fromEntries(frameworks.map((f) => [f, []]));
for (const op of chosen) {
  const cells = frameworks.map((f) => {
    const ms = results.durations[f][op.name].median;
    const plain = results.durations.vanillajs?.[op.name].median;
    if (!plain) return ms.toFixed(1);
    factors[f].push(ms / plain);
    return `${ms.toFixed(1)} (${(ms / plain).toFixed(2)})`;
  });
  const note = op.slowdown ? `, ${op.slowdown}x slower CPU` : "";
  lines.push(`| ${op.name}: ${op.detail}${note} | ${cells.join(" | ")} |`);
}
if (results.durations.vanillajs) {
  const geo = (xs) => Math.exp(xs.reduce((s, x) => s + Math.log(x), 0) / xs.length);
  lines.push(`| **Geometric mean of the factors** | ${frameworks.map((f) => `**${geo(factors[f]).toFixed(2)}**`).join(" | ")} |`);
}
// How noisy the runs were: for each cell, the spread of its middle half of
// runs against its median. A large spread means a busy or throttled machine.
const spreads = [];
for (const f of frameworks) {
  for (const op of chosen) {
    const sorted = [...results.durations[f][op.name].samples].sort((a, b) => a - b);
    const q = (p) => sorted[Math.min(sorted.length - 1, Math.floor(p * (sorted.length - 1)))];
    spreads.push((q(0.75) - q(0.25)) / results.durations[f][op.name].median);
  }
}
results.spread = median(spreads);
lines.push("");
lines.push(`Run-to-run spread: the middle half of each cell's runs lies within ${(results.spread * 100).toFixed(0)}% of its median (the median over all cells).`);
lines.push("");
lines.push(`| Size and memory | ${frameworks.map(label).join(" | ")} |`);
lines.push(`|---|${frameworks.map(() => "--:").join("|")}|`);
lines.push(`| JavaScript, minified and gzipped | ${frameworks.map((f) => `${(sizes[f].gzipped / 1024).toFixed(1)} KB`).join(" | ")} |`);
lines.push(`| JavaScript heap after loading | ${frameworks.map((f) => `${(results.memory[f].ready / 2 ** 20).toFixed(2)} MB`).join(" | ")} |`);
lines.push(`| JavaScript heap with 1,000 rows | ${frameworks.map((f) => `${(results.memory[f].run / 2 ** 20).toFixed(2)} MB`).join(" | ")} |`);

const report = lines.join("\n");
console.log("\n" + report);
mkdirSync(join(bench, "results"), { recursive: true });
writeFileSync(join(bench, "results", "latest.md"), report + "\n");
writeFileSync(join(bench, "results", "latest.json"), JSON.stringify({ date, chrome: chromeVersion, machine, runs, sizes, ...results }, null, 2) + "\n");
