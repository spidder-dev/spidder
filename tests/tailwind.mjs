// The CSS spidder makes itself (the `tailwind-inside` feature) is the CSS
// Tailwind's own program makes, byte for byte. One spidder builds everything
// twice: once with that program, once by itself.
//
//     cargo build --release --features tailwind-inside
//     npm ci --prefix tests
//     node tests/tailwind.mjs                 this repository's apps, and
//                                             every class name there is
//     node tests/tailwind.mjs --site DIR      with the website's apps too: DIR
//                                             is a checkout of spidder-info
//     node tests/tailwind.mjs --speed         how long a build takes, both ways
//     node tests/tailwind.mjs --plant         CSS that differs is caught, so
//                                             the check can fail
//
// SPIDDER is the program to test, TAILWIND a copy of Tailwind's own if you
// have one: without it, the right one is downloaded.

import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { names, pick, some, version } from "./tailwind-names.mjs";

const root = fileURLToPath(new URL("..", import.meta.url));
const exe = process.platform === "win32" ? ".exe" : "";
const spidder = process.env.SPIDDER ?? path.join(root, `target/release/spidder${exe}`);
const source = readFileSync(path.join(root, "crates/spidder-compiler/src/cli/tailwind.rs"), "utf8");
const pinned = source.match(/pub const VERSION: &str = "(.*?)"/)[1];
const theme = source.match(/pub const THEME: &str = r#"(.*?)"#;/s)[1];

const args = process.argv.slice(2);
const has = (flag) => args.includes(flag);
const site = has("--site") ? args[args.indexOf("--site") + 1] : null;
const work = mkdtempSync(path.join(tmpdir(), "spidder-tailwind-"));

/** Print a line, and in GitHub's checks show it on the pull request too. */
function say(title, text) {
  console.log(`${title}: ${text}`);
  if (process.env.GITHUB_ACTIONS) console.log(`::notice title=${title}::${text}`);
}

/** Tailwind's own program, of the release spidder pins, checked as spidder checks it. */
function official() {
  if (process.env.TAILWIND) return process.env.TAILWIND;
  const system = { linux: "linux", darwin: "macos", win32: "windows" }[process.platform];
  const cpu = { x64: "x86_64", arm64: "aarch64" }[process.arch];
  const [, name, sha256] = source.match(new RegExp(`\\("${system}", "${cpu}", false, "(.*?)", "(.*?)"\\)`));
  const cache = path.join(tmpdir(), `spidder-tailwind-${pinned}`);
  const program = path.join(cache, name);
  if (existsSync(program)) return program;
  mkdirSync(cache, { recursive: true });
  const url = `https://github.com/tailwindlabs/tailwindcss/releases/download/v${pinned}/${name}`;
  execFileSync("curl", ["--fail", "--location", "--silent", "--show-error", "--retry", "3", "--output", `${program}.part`, url], { stdio: "inherit" });
  const actual = createHash("sha256").update(readFileSync(`${program}.part`)).digest("hex");
  if (actual !== sha256) throw new Error(`${url} has the checksum ${actual}, not ${sha256}`);
  chmodSync(`${program}.part`, 0o755);
  renameSync(`${program}.part`, program);
  return program;
}
const tailwind = official();

/** `spidder build` of an app, its CSS made by Tailwind's program or inside spidder. */
function build(app, out, way) {
  const { SPIDDER_TAILWIND, ...env } = process.env;
  if (way === "official") env.SPIDDER_TAILWIND = tailwind;
  return new Promise((resolve, reject) => {
    const started = performance.now();
    const options = ["build", path.basename(app), "--no-inline", "--no-prerender", "--out-dir", out];
    const child = spawn(spidder, options, { cwd: path.dirname(app), env, stdio: ["ignore", "pipe", "pipe"], timeout: 300_000 });
    let said = "";
    child.stdout.on("data", (chunk) => (said += chunk));
    child.stderr.on("data", (chunk) => (said += chunk));
    child.on("error", reject);
    child.on("close", (code, signal) => resolve({ code: code ?? signal, said: said.trim(), ms: performance.now() - started }));
  });
}

let folders = 0;
/** Build `app` both ways. `stops` says why there is no CSS to compare, `differs` where the CSS is not the same. */
async function compare(app, planted = null) {
  const out = path.join(work, `out-${folders++}`);
  const [theirs, ours] = [path.join(out, "official"), path.join(out, "inside")];
  const [a, b] = [await build(app, theirs, "official"), await build(planted ?? app, ours, "inside")];
  if (a.code !== 0) return { stops: `it does not build with Tailwind's own program: ${a.said}` };
  if (b.code !== 0) return { stops: `it stops inside spidder (${b.code}): ${b.said}` };
  const [css, own] = [theirs, ours].map((dir) => readFileSync(path.join(dir, "styles.css")));
  rmSync(out, { recursive: true });
  if (css.equals(own)) return { bytes: css.length };
  let at = 0;
  while (css[at] === own[at]) at++;
  const near = (text) => JSON.stringify(text.subarray(Math.max(0, at - 80), at + 80).toString());
  return { differs: `the CSS differs from byte ${at} (${css.length} and ${own.length} bytes)\n    official: ${near(css)}\n    inside:   ${near(own)}` };
}

/** Every file in `dir`, however deep, that is an app: the ones `spidder build` takes. */
function appsIn(dir) {
  return readdirSync(dir, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".py") && !entry.name.startsWith("test_"))
    .map((entry) => path.join(entry.parentPath, entry.name))
    .filter((file) => /^@component/m.test(readFileSync(file, "utf8")))
    // A file beside an app.py is a part of that app.
    .filter((file) => path.basename(file) === "app.py" || !nearestApp(path.dirname(file), dir))
    .sort();
}
function nearestApp(folder, stop) {
  for (; ; folder = path.dirname(folder)) {
    if (existsSync(path.join(folder, "app.py"))) return true;
    if (folder === stop || folder === path.dirname(folder)) return false;
  }
}

let written = 0;
/** An app that gives its elements `list` as classes, with an accent colour if there is one. */
function appWith(list, accent = null) {
  const dir = path.join(work, `app-${written++}`);
  mkdirSync(dir);
  const rows = [];
  for (let i = 0; i < list.length; i += 20) rows.push(`        div(class_name=${JSON.stringify(list.slice(i, i + 20).join(" "))}),`);
  writeFileSync(path.join(dir, "app.py"), `from spidder import component, div\n\n\n@component\ndef App():\n    return div(\n${rows.join("\n")}\n    )\n`);
  writeFileSync(path.join(dir, "pyproject.toml"), `[tool.spidder]\n${accent ? `accent = "${accent}"\n` : ""}`);
  return path.join(dir, "app.py");
}

let compared = 0;
/** Compare each of `jobs`, `[name, app]`, a few at a time. Gives the names of those that differ. */
async function compareAll(jobs) {
  const wrong = [];
  const left = [...jobs];
  const worker = async () => {
    for (let job; (job = left.shift()); ) {
      const [name, app] = job;
      const { stops, differs, bytes } = await compare(app);
      compared += bytes ?? 0;
      const broken = stops ?? differs;
      if (broken) wrong.push(name), console.log(`FAIL ${name}: ${broken}`);
    }
  };
  await Promise.all(Array.from({ length: Math.min(4, availableParallelism()) }, worker));
  return wrong;
}

const system = `${process.platform} ${process.arch}`;
const colours = ["blue-600", "rose-50", "#2563eb", "#abc", "rgb(37 99 235)", "hsl(220, 80%, 50%)", "oklch(62% 0.1 200)", "tomato"];

async function check() {
  if (version !== pinned) throw new Error(`tests/package.json has Tailwind ${version}, and spidder has ${pinned}`);
  const failed = [];

  const repo = ["examples", "tests/older-apps"].map((dir) => path.join(root, dir));
  const online = site ? ["apps/web/spidder/cookbook", "apps/web/public/live/components"].map((dir) => path.resolve(site, dir)) : [];
  // One of the examples is a part of another, not an app by itself.
  const apps = [...repo, ...online].flatMap(appsIn).filter((file) => !file.endsWith(path.join("widgets", "stat.py")));
  failed.push(...(await compareAll(apps.map((app) => [path.relative(root, app), app]))));
  say(`Tailwind: apps (${system})`, `${apps.length - failed.length} of ${apps.length} apps have the same CSS, byte for byte`);

  const kinds = await names(theme);
  const every = [...new Set(Object.values(kinds).flat())];
  const accented = kinds["every class"].filter((name) => name.includes("accent"));
  const lists = [
    // All of one kind together, then small mixes the size of an app, where
    // other rules end up side by side.
    ...Object.entries(kinds).map(([kind, list]) => [kind, appWith(list)]),
    ...Array.from({ length: 100 }, (_, i) => [`mix ${i + 1}`, appWith(some(every, 300))]),
    ...colours.map((colour) => [`accent ${colour}`, appWith(accented.concat(some(accented, 300).map((name) => `${pick(["dark", "hover", "md"])}:${name}/40`), some(every, 300)), colour)]),
  ];
  const wrong = await compareAll(lists);
  failed.push(...wrong);
  say(`Tailwind: names (${system})`, `${every.length} class names and ${colours.length} accent colours, in ${lists.length} apps: ${lists.length - wrong.length} have the same CSS, byte for byte (${(compared / 1e6).toFixed(1)} MB of CSS in all)`);

  // A name so deep that whatever reads it could run out of stack.
  const deep = await compare(appWith([`p-[${"(".repeat(20_000)}1${")".repeat(20_000)}]`, "p-4"]));
  if (!deep.bytes) failed.push("a deep name"), console.log(`FAIL a deep name: ${deep.stops ?? deep.differs}`);
  return failed;
}

const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

/** How long `app` takes to build each way, in ms: the median of `rounds`, taken in turn. */
async function time(app, rounds) {
  const times = { official: [], inside: [] };
  // The first round only warms the files up.
  for (let round = 0; round <= rounds; round++) {
    for (const way of Object.keys(times)) {
      const { code, said, ms } = await build(app, path.join(work, `speed-${way}`), way);
      if (code !== 0) throw new Error(`${app}: ${said}`);
      if (round > 0) times[way].push(ms);
    }
  }
  return { official: median(times.official), inside: median(times.inside) };
}

/** Real apps must not take longer to build. Very large ones may: how much is only shown. */
async function speed() {
  const apps = appsIn(path.join(root, "tests/older-apps"));
  const times = [];
  for (let i = 0; i < 10; i++) times.push(await time(apps[Math.floor((i * apps.length) / 10)], 5));
  const [theirs, ours] = ["official", "inside"].map((way) => Math.round(median(times.map((each) => each[way]))));
  say(`Tailwind: speed (${system})`, `a build takes ${ours} ms inside spidder and ${theirs} ms with Tailwind's own program: the middle of ten apps`);

  const kinds = await names(theme);
  const many = [...kinds["every class"], ...kinds["with a variant"]];
  const large = [];
  for (const count of [300, 1000, 3000]) {
    const each = await time(appWith(some(many, count)), 3);
    large.push(`${count}: ${Math.round(each.inside)} and ${Math.round(each.official)} ms`);
  }
  say(`Tailwind: speed by size (${system})`, `different classes in the app, then inside spidder and with Tailwind's own program. ${large.join("; ")}`);
  return ours > theirs * 1.2 ? [`a build is clearly slower: ${ours} ms, not ${theirs} ms`] : [];
}

/** Two apps whose CSS differs, and one that stops: all three must be caught. */
async function plant() {
  const list = ["bg-accent", "p-4", "md:flex"];
  const broken = appWith(list);
  writeFileSync(broken, "from spidder import nothing\n");
  const caught = {
    "a class left out": (await compare(appWith(list), appWith(["bg-accent", "p-4"]))).differs,
    "another accent colour": (await compare(appWith(list), appWith(list, "#123456"))).differs,
    "a build that stops": (await compare(appWith(list), broken)).stops,
    "nothing wrong with the same app twice": (await compare(appWith(list), appWith(list))).bytes,
  };
  for (const [what, how] of Object.entries(caught)) console.log(`${how ? "ok  " : "FAIL"} ${what}`);
  return Object.keys(caught).filter((what) => !caught[what]);
}

if (!existsSync(spidder) || !statSync(spidder).isFile()) throw new Error(`there is no ${spidder}: build it first, or set SPIDDER`);
const failed = has("--speed") ? await speed() : has("--plant") ? await plant() : await check();
rmSync(work, { recursive: true, force: true });
console.log(failed.length === 0 ? "ok" : `${failed.length} failed: ${failed.join(", ")}`);
process.exit(failed.length === 0 ? 0 : 1);
