// Apps written for older releases of spidder still build, and still do what
// their own tests say. tests/older-apps/<version>/<app> holds each one as it
// was; `spidder check` takes every app, and `spidder test` runs the tests of
// those that have them. See tests/older-apps/README.md for what to do when
// one fails: don't edit the app.
//
//     node tests/older-apps.mjs [name ...]   (after `cargo build`)
//     node tests/older-apps.mjs --plant      two apps that stopped working
//                                            are caught, so the check can fail

import { spawn } from "node:child_process";
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const spidder = process.env.SPIDDER ?? `${root}target/debug/spidder`;
const older = path.join(root, "tests/older-apps");

const args = process.argv.slice(2);
const plant = args.includes("--plant");
const named = args.filter((arg) => arg !== "--plant");

/** Run spidder in `cwd`. Gives its exit code, null if it took too long, and what it printed. */
function run(cwd, ...command) {
  return new Promise((resolve, reject) => {
    const child = spawn(spidder, command, { cwd, stdio: ["ignore", "pipe", "pipe"], timeout: 120_000 });
    let said = "";
    child.stdout.on("data", (chunk) => (said += chunk));
    child.stderr.on("data", (chunk) => (said += chunk));
    child.on("error", reject);
    child.on("close", (code) => resolve({ code, said }));
  });
}

const folders = (dir) =>
  readdirSync(dir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name);

/** What stopped working in the app in `dir`: a list, empty when all is well. */
async function wrong(dir) {
  const files = readdirSync(dir).filter((file) => file.endsWith(".py"));
  const tests = files.filter((file) => file.startsWith("test_"));
  // A folder without an app.py holds several small apps, a file each.
  const apps = files.includes("app.py")
    ? ["app.py"]
    : files.filter((file) => /^@component/m.test(readFileSync(path.join(dir, file), "utf8")));
  if (apps.length === 0) return ["there is no app in this folder"];
  const problems = [];
  for (const app of apps) {
    const { code, said } = await run(dir, "check", app);
    if (code !== 0) problems.push(said.trim());
  }
  if (problems.length === 0 && tests.length > 0) {
    const { code, said } = await run(dir, "test");
    if (code !== 0) problems.push(code === null ? `spidder test took over two minutes\n${said.trim()}` : said.trim());
  }
  return problems;
}

/** Look at every app, a few at a time. Gives the names of those that stopped working. */
async function look(all) {
  const broken = [];
  const next = all.values();
  const worker = async () => {
    for (const { name, dir } of next) {
      const problems = await wrong(dir);
      console.log(`${problems.length === 0 ? "PASS" : "FAIL"}  ${name}`);
      for (const problem of problems) console.log(problem.replace(/^/gm, "      "));
      if (problems.length > 0) broken.push(name);
    }
  };
  await Promise.all(Array.from({ length: Math.min(4, availableParallelism()) }, worker));
  return broken;
}

if (plant) {
  const scratch = mkdtempSync(path.join(tmpdir(), "older-apps-"));
  const planted = (name, change) => {
    const dir = path.join(scratch, name);
    cpSync(path.join(older, "0.24.0/number-as-text"), dir, { recursive: true });
    const app = path.join(dir, "app.py");
    const before = readFileSync(app, "utf8");
    const after = change(before);
    if (after === before) throw new Error(`nothing was planted in ${name}`);
    writeFileSync(app, after);
    return { name, dir };
  };
  const broken = await look([
    planted("a name that is gone", (app) => app.replaceAll("Stat", "Statistic")),
    planted("a page that shows something else", (app) => app.replace("value=count", "value=count * 2")),
    planted("nothing planted", (app) => `${app}\n`),
  ]);
  rmSync(scratch, { recursive: true });
  const caught = broken.sort().join(", ") === "a name that is gone, a page that shows something else";
  console.log(caught ? "\nboth planted breaks were caught" : `\nthe planted breaks were not caught: ${broken.join(", ") || "none"}`);
  process.exit(caught ? 0 : 1);
}

const all = folders(older)
  .flatMap((version) => folders(path.join(older, version)).map((app) => ({ name: `${version}/${app}`, dir: path.join(older, version, app) })))
  .filter(({ name }) => named.length === 0 || named.some((part) => name.includes(part)));
if (all.length === 0) {
  console.error(`no older app is called ${named.join(" or ")}`);
  process.exit(1);
}
const broken = await look(all);
if (broken.length === 0) {
  console.log(`\nall ${all.length} older apps still work`);
} else {
  console.log(`\n${broken.length} of ${all.length} older apps stopped working: ${broken.sort().join(", ")}`);
  console.log("They worked with the release they were written for, so people's apps will stop too.");
  console.log("What to do: tests/older-apps/README.md");
}
process.exit(broken.length === 0 ? 0 : 1);
