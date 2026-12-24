// `merge_classes` (the runtime's `mergeClasses`): a caller's className=
// replaces the component's own classes that set the same thing.
//
//     node tests/class-merge.mjs
import { existsSync, readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const load = (path) =>
  import("data:text/javascript," + encodeURIComponent(readFileSync(new URL(path, root), "utf8")));
const runtimes = [["source", "crates/spidder-compiler/src/runtime.js"]];
if (existsSync(new URL("dist/release/runtime.js", root))) runtimes.push(["release", "dist/release/runtime.js"]);

const cases = [
  // [ours, yours, expected, why]
  ["px-3 bg-zinc-900 text-white", "", "px-3 bg-zinc-900 text-white", "nothing passed: ours unchanged"],
  ["px-3 bg-zinc-900 text-white", "bg-blue-600", "px-3 text-white bg-blue-600", "a background replaces ours"],
  ["text-sm text-zinc-900", "text-red-600", "text-sm text-red-600", "a text colour leaves the text size"],
  ["text-sm text-zinc-900", "text-lg", "text-zinc-900 text-lg", "a text size leaves the colour"],
  ["rounded-lg ring-1 ring-zinc-950/10", "ring-2", "rounded-lg ring-zinc-950/10 ring-2", "ring width leaves ring colour"],
  ["ring-1 ring-zinc-950/10", "ring-accent/50", "ring-1 ring-accent/50", "ring colour leaves ring width"],
  ["shadow-md shadow-accent/25", "shadow-none", "shadow-accent/25 shadow-none", "shadow size leaves shadow colour"],
  ["hover:bg-zinc-50 bg-white", "bg-black", "hover:bg-zinc-50 bg-black", "variants are separate"],
  ["hover:bg-zinc-50 bg-white", "hover:bg-red-50", "bg-white hover:bg-red-50", "a variant replaces the same variant"],
  ["px-3 py-2", "p-4", "p-4", "padding replaces both directions"],
  ["p-6", "px-2", "p-6 px-2", "a narrower one only adds"],
  ["w-9 h-9 rounded-full", "size-12", "rounded-full size-12", "size replaces width and height"],
  ["rounded-t-lg rounded-b-none", "rounded-xl", "rounded-xl", "rounded replaces each corner"],
  ["font-medium font-sans", "font-bold", "font-sans font-bold", "weight leaves the family"],
  ["flex items-center", "hidden", "items-center hidden", "display replaces display"],
  ["absolute top-4", "relative", "top-4 relative", "position replaces position"],
  ["h-9 w-full", "w-[320px]", "h-9 w-[320px]", "an arbitrary width replaces ours"],
  ["bg-linear-to-b from-zinc-700 to-zinc-900", "bg-emerald-600", "bg-linear-to-b from-zinc-700 to-zinc-900 bg-emerald-600", "a colour leaves a gradient image"],
  ["bg-linear-to-b from-zinc-700 to-zinc-900", "from-sky-400 to-blue-600", "bg-linear-to-b from-sky-400 to-blue-600", "gradient stops replace ours"],
  ["border border-zinc-200", "border-red-500", "border border-red-500", "border colour leaves border width"],
  ["-mx-1.5 px-1.5", "mx-0", "px-1.5 mx-0", "a negative margin is a margin"],
  ["tracking-wider uppercase", "normal-case tracking-normal", "normal-case tracking-normal", "case and letter spacing"],
  ["duration-150 transition", "duration-500", "transition duration-500", "durations"],
  ["gap-4", "gap-x-2", "gap-4 gap-x-2", "gap-x only adds"],
  ["focus-visible:outline-3 focus-visible:outline-accent/50", "focus-visible:outline-blue-500", "focus-visible:outline-3 focus-visible:outline-blue-500", "outline colour under a variant"],
  ["text-xs", "!text-base", "!text-base", "the important mark still matches"],
  // Dark mode: a class for both themes replaces ours in dark too; a dark one only ours in dark.
  ["bg-white dark:bg-zinc-900 px-3", "bg-emerald-600", "px-3 bg-emerald-600", "a colour for both themes replaces our dark one too"],
  ["bg-white dark:bg-zinc-900", "dark:bg-black", "bg-white dark:bg-black", "a dark colour replaces only our dark one"],
  ["bg-white dark:bg-zinc-900", "bg-sky-50 dark:bg-sky-950", "bg-sky-50 dark:bg-sky-950", "both, given both"],
  ["hover:bg-zinc-50 dark:hover:bg-white/5", "hover:bg-red-50", "hover:bg-red-50", "under a variant, the same"],
  ["hover:bg-zinc-50 dark:hover:bg-white/5", "bg-red-50", "hover:bg-zinc-50 dark:hover:bg-white/5 bg-red-50", "another variant still leaves ours"],
  ["text-zinc-900 dark:text-zinc-50 text-sm", "text-lg", "text-zinc-900 dark:text-zinc-50 text-lg", "a size leaves both colours"],
  ["px-3 py-2 dark:px-4", "p-6", "p-6", "not only colours: anything ours sets in dark"],
];

let failed = 0;
let total = 0;
for (const [label, path] of runtimes) {
  const rt = await load(path);
  for (const [ours, yours, expected, why] of cases) {
    total++;
    const got = rt.mergeClasses(ours, yours);
    if (got !== expected) {
      failed++;
      console.log(`FAIL  [${label}] ${why}: merge("${ours}", "${yours}") gave "${got}", wanted "${expected}"`);
    }
  }
}
console.log(failed ? `${failed} of ${total} merges wrong` : `${total}/${total} merges right (source and release runtime)`);
process.exit(failed ? 1 : 0);
