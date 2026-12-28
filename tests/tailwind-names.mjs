// Class names to try Tailwind with, for tests/tailwind.mjs: every class
// Tailwind itself lists, in every form one can take, and many that only look
// like one. The same names every time: nothing here is random between runs.

import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const tailwind = require("tailwindcss");

/** The Tailwind release the names come from. */
export const version = require("tailwindcss/package.json").version;

/** A list of numbers from 0 to 1 that looks random and is always the same. */
function numbers(seed) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const next = numbers(4_3_5);
export const pick = (list) => list[Math.floor(next() * list.length)];

/** `count` of `list`, each at most once. */
export function some(list, count) {
  const left = [...list];
  for (let i = 0; i < Math.min(count, left.length); i++) {
    const j = i + Math.floor(next() * (left.length - i));
    [left[i], left[j]] = [left[j], left[i]];
  }
  return left.slice(0, count);
}

// What people write in square and round brackets, and plain values that no
// theme lists. Each goes with every utility, whether it makes sense or not.
const VALUES = [
  "[37px]", "[-3.5rem]", "[50%]", "[3]", "[0.37]", "[calc(100%-1rem)]", "[calc(var(--a)*-1)]", "[clamp(1rem,2vw,3rem)]",
  "[#0a1b2c]", "[#0a1b2c80]", "[rgb(1_2_3/0.5)]", "[oklch(62%_0.1_200)]", "[red]", "[url(/a_b.png)]", "[url('/a\\_b.png')]",
  "[var(--my-value)]", "[--my-value]", "(--my-value)", "(--my-value,1px)", "[color:var(--my-value)]", "[length:var(--my-value)]",
  "(color:--my-value)", "(length:--my-value)", "(image:--my-value)", "[1fr_minmax(0,2fr)]", "['quoted']", "[theme(colors.red.500)]",
  "7", "13", "2.5", "3.3", "3/7", "100", "999", "auto", "none", "inherit", "accent", "accent-soft", "spidder-dots", "nothing",
];

// Variants with a value of their own, and ones made up on the spot.
const VARIANTS = [
  "[&>p]", "[&_li:nth-child(2n)]", "[&:hover]", "[.open_&]", "[@media(min-width:500px)]", "[@supports(display:grid)]",
  "data-open", "data-[state=open]", "data-[a='b_c']", "aria-busy", "aria-[sort=ascending]", "supports-grid", "supports-[display:grid]",
  "not-supports-[display:grid]", "nth-3", "nth-[3n+1]", "nth-last-2", "nth-of-type-2", "min-[500px]", "max-[40rem]", "max-md", "min-lg",
  "@[300px]", "@max-md", "@min-[20rem]", "@sm/side", "@lg", "has-checked", "has-[>img]", "not-hover", "not-[.a]", "in-focus", "in-[.dark]",
  "group-hover", "group-hover/card", "group-focus/card", "group-data-[x=y]/card", "group-aria-busy", "group-[.is-on]", "group-has-checked",
  "group-not-hover", "peer-checked", "peer-checked/one", "peer-invalid", "peer-[.is-on]", "peer-data-open", "peer-has-[p]",
  "dark", "hover", "focus-visible", "motion-reduce", "print", "rtl", "sm", "2xl",
];

// Not classes, or not quite. The finder has to pass these by, or the
// compiler has to turn them down, in the same way as Tailwind's program.
const NOT_CLASSES = [
  "", "-", "--", "---", ":", "::", "!", "!!", "/", "[", "]", "[]", "()", "p-", "p--4", "-p-4", "--p-4", "p-4-", "P-4", "p_4", "p-4!!", "!p-4!",
  "p-[", "p-]", "p-[]", "p-[ ]", "p-[}]", "p-[4px", "p-4px]", "p-[4px]]", "p-[[4px]", "p-(4px)", "p-(--)", "p-()", "p-(--a", "p-[;color:red]",
  "p-[4px;color:red]", "p-[{}]", "p-[</style>]", "bg-blue-1234", "bg-blue-55", "bg-blue-500/", "bg-blue-500/abc", "bg-blue-500/500", "bg-blue-500/50/50",
  "bg-blue-500/[", "bg-blue-500/[]", "bg-[#12", "bg-[url(a]", "md:", ":md", "md::p-4", "md:p-4:", "md:md:", "hover:hover:p-4", "nope:p-4", "md:nope", "nope",
  "[color:red]", "[color:red", "[color:]", "[:red]", "[--a:1px]", "[Color:red]", "[&:hover]:", "[&]:p-4", "[p]:p-4", "[@media]:p-4", "data-[]:p-4",
  "group-:p-4", "group-hover/:p-4", "@:p-4", "@[]:p-4", "min-[]:p-4", "w-1/0", "w-0/0", "w-1/", "w-/2", "grid-cols-0", "grid-cols--1", "z--1", "-z-auto",
  "text-[", "text-xs/", "text-xs/[17px]", "text-xs/7", "text-[12px]/none", "https://spidder.in/a:b", "a.b.c", "x=1", "<div", "</div>", "&amp;", "{{x}}", "${x}",
  "été", "日本語", "👋", "p-[👋]", "content-['👋']", "before:content-['a_b']", "content-[\"x\"]", "constructor", "__proto__", "toString", "hasOwnProperty", "null", "undefined",
];

/** One character of `name` gone, doubled, moved or changed. */
function misspelt(name) {
  const at = Math.floor(next() * name.length);
  const [before, letter, after] = [name.slice(0, at), name[at], name.slice(at + 1)];
  return pick([before + after, before + letter + letter + after, before + (after[0] ?? "") + letter + after.slice(1), before + pick([..."-:/[]()!_.x0"]) + after]);
}

/**
 * The names, by what they are. `theme` is spidder's own (`THEME` in
 * tailwind.rs), whose colours and animations are classes too.
 */
export async function names(theme) {
  const css = readFileSync(require.resolve("tailwindcss/index.css"), "utf8");
  const system = await tailwind.__unstable__loadDesignSystem(`@import "tailwindcss";\n${theme}`, {
    base: "/",
    loadStylesheet: async (path, base) => ({ path, base, content: css }),
  });

  const listed = system.getClassList();
  const plain = listed.map(([name]) => name);
  const utilities = [...system.utilities.keys("functional")].map((name) => name.replace(/^-/, ""));
  // Every variant Tailwind has, with every value it lists for it.
  const variants = system
    .getVariants()
    .flatMap(({ name, values, hasDash }) => (values.length > 0 ? values.map((value) => name + (hasDash ? "-" : "") + value) : [name]))
    .concat(VARIANTS);

  const opacity = listed.flatMap(([name, { modifiers }]) => (modifiers.length > 0 ? [`${name}/${pick(modifiers)}`] : []));
  const colours = listed.flatMap(([name, { modifiers }]) => (modifiers.includes("50") ? [name] : []));
  const all = {
    "every class": plain,
    "every opacity": opacity.concat(some(colours, 1500).map((name) => name + pick(["/37", "/[0.37]", "/[37%]", "/(--my-value)", "/[var(--a)]", "/2.5"]))),
    "values in brackets": [...new Set(utilities)].flatMap((utility) => VALUES.flatMap((value) => [`${utility}-${value}`, `-${utility}-${value}`])),
    negative: plain.filter((name) => !name.startsWith("-")).map((name) => `-${name}`),
    // Each variant with a few classes, and each class with some variant.
    "every variant": variants.flatMap((variant) => some(plain, 6).map((name) => `${variant}:${name}`)),
    "with a variant": plain.map((name) => `${pick(variants)}:${name}`),
    "with two or three": some(plain, 4000).map((name) => `${pick(variants)}:${pick(variants)}:${next() < 0.3 ? `${pick(variants)}:` : ""}${name}`),
    important: some(plain, 2500).flatMap((name) => [`${name}!`, `!${name}`, `${pick(variants)}:${name}!`, `${pick(variants)}:!${name}`]),
    "not classes": NOT_CLASSES.concat(some(plain.concat(opacity), 6000).map(misspelt), some(plain, 1000).map((name) => misspelt(`${pick(variants)}:${name}`))),
  };
  return Object.fromEntries(Object.entries(all).map(([kind, list]) => [kind, [...new Set(list)].filter((name) => name && !/\s/.test(name))]));
}
