// Write the list of Tailwind's class names that spidder has inside, or check it.
//
//     npm ci --prefix tests
//     node tools/tailwind-classes.mjs            write it
//     node tools/tailwind-classes.mjs --check    fail if it is out of date
//
// `spidder check` warns about a class name that gives no style, and says which
// one was meant (`src/class_names.rs`). Most names are in this list, so most
// files are checked without asking Tailwind. It has every name Tailwind itself
// lists for editors, with spidder's theme, and nothing it doesn't make.

import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const file = path.join(root, "crates/spidder-compiler/vendor/tailwind-classes.txt");
const source = readFileSync(path.join(root, "crates/spidder-compiler/src/cli/tailwind.rs"), "utf8");
const pinned = source.match(/pub const VERSION: &str = "(.*?)"/)[1];
const theme = source.match(/pub const THEME: &str = r#"(.*?)"#;/s)[1];

const require = createRequire(path.join(root, "tests/package.json"));
const tailwind = require("tailwindcss");
const { version } = require("tailwindcss/package.json");
if (version !== pinned) throw new Error(`tests/package.json has Tailwind ${version}, and spidder has ${pinned}`);

const base = path.dirname(require.resolve("tailwindcss/package.json"));
const design = await tailwind.__unstable__loadDesignSystem(`@import "tailwindcss" source(none);\n${theme}`, {
  base,
  loadStylesheet: async (id, from) => {
    const css = id === "tailwindcss" ? path.join(base, "index.css") : path.resolve(from, id);
    return { path: css, base: path.dirname(css), content: readFileSync(css, "utf8") };
  },
});
const makes = (names) => design.candidatesToCss(names).map((css) => css !== null);

/** Names that end in different ways after the same start: `[["bg-red", ["50", "100"]]]`. */
function grouped(names) {
  const starts = new Map();
  for (const name of names) {
    const dash = name.lastIndexOf("-");
    const [start, end] = dash > 0 ? [name.slice(0, dash), name.slice(dash + 1)] : ["", name];
    if (!starts.has(start)) starts.set(start, []);
    starts.get(start).push(end);
  }
  return starts;
}

const listed = design.getClassList();
const modifiers = new Map(listed.map(([name, { modifiers }]) => [name, modifiers.join(" ")]));
// `rounded` and a few more are left out of Tailwind's list, though it has them.
const words = new Set(listed.map(([name]) => name.replace(/^-/, "").split("-")[0]));
const missing = [...words].filter((name) => !modifiers.has(name));
makes(missing).forEach((made, i) => made && modifiers.set(missing[i], ""));

/** The step of the numbers that can come after `start`, or "" if none can. */
function step(start, ends) {
  if (!ends.some((end) => /^\d/.test(end))) return "";
  const all = (...numbers) => makes(numbers.map((number) => `${start}-${number}`)).every(Boolean);
  if (all("3.25", "1001")) return "0.25";
  return all("7", "33", "1001") ? "1" : "";
}

const lines = new Map();
for (const [start, ends] of grouped(modifiers.keys())) {
  const numbers = step(start, ends);
  // The ends that take the same modifiers go together: `bg-red-50/40`, but not `bg-none/40`.
  const taken = (end) => modifiers.get(start ? `${start}-${end}` : end);
  for (const [modifiers, some] of Map.groupBy(ends, taken)) {
    const like = `${some.join(" ")}|${modifiers}|${numbers}`;
    if (!lines.has(like)) lines.set(like, []);
    lines.get(like).push(start);
  }
}

const named = ({ name, values }) => [name, ...values.map((value) => name + (name.startsWith("@") ? "" : "-") + value)];
const variants = [...new Set(design.getVariants().flatMap(named))];
const works = makes(variants.map((variant) => `${variant}:flex`));

const text = `# Tailwind ${version}'s class names, for src/class_names.rs. Written by tools/tailwind-classes.mjs: don't edit it.
# The first line has the variants. Each line after it: starts | ends | what can come after a \`/\` | the step of
# the numbers that can stand for an end.
${variants.filter((_, i) => works[i]).join(" ")}
${[...lines].map(([rest, starts]) => `${starts.join(" ")}|${rest}`).join("\n")}
`;

if (process.argv.includes("--check")) {
  if (readFileSync(file, "utf8") !== text) {
    console.error(`${path.relative(root, file)} is out of date: run \`node tools/tailwind-classes.mjs\``);
    process.exit(1);
  }
  console.log(`${path.relative(root, file)} has Tailwind ${version}'s ${modifiers.size} names`);
} else {
  writeFileSync(file, text);
  console.log(`${modifiers.size} names, ${variants.length} variants, ${(text.length / 1000).toFixed(0)} KB`);
}
