// Click to code: the page `spidder dev` serves answers for itself. Alt+X
// (or the `inspect` setting's keys), then a click on any part of it, and a box says which line of Python makes
// that part, what changes it, and what it changes; with a link that opens
// the line in the editor.
//
// Nothing of it is on the page until it is asked for, and none of it is in a
// build. Elements know their place (`placeOf`), and /__spidder/places.json
// says what each place is: see src/inspect.rs. All it does is read those and
// make a link. It asks the server to open or change nothing.
//
// What the app shows is only ever put in the box as text, never as HTML.

import { placeOf, pyRepr, theme } from "/runtime.js";

/** What /__spidder/places.json says, once asked for. */
let info = null;
/** The files' own modules, for the shared state in them: file → module. */
const modules = new Map();
/** Whether the next click on the page chooses a part of it. */
let picking = false;
/** The part chosen: `{ place, element }`. */
let chosen = null;
let more = false;
/** Where the pointer was last, so the part under it is marked at once. */
let pointer = null;

// --- What a place is ------------------------------------------------------

const described = (place) => info.files[place.file]?.places[place.at];

/** The place in the project an element belongs to: its own, or, for one
 * spidder.ui made, the call in the project that its component came from. */
function ownPlace(element) {
  let place = placeOf(element);
  while (place && !described(place)) place = place.from;
  return place ?? null;
}

/** The whole of what `place` made, of which `element` is a part. */
function whole(element, place) {
  if (placeOf(element) === place) return element;
  const within = (at) => at && (at === place || within(at.from));
  while (within(placeOf(element.parentElement))) element = element.parentElement;
  return element;
}

const nameOf = (place) => {
  const is = described(place);
  return is.calls?.name ?? is.element ?? "Router";
};

/** The value `ref` names in the Python at `place`, and what it is now. */
function look(ref, place) {
  if (ref.page) return { name: "theme()", kind: "theme", reads: [], now: theme };
  if (ref.shared) {
    const now = () => modules.get(ref.file)[ref.shared].get();
    return { ...info.files[ref.file].shared[ref.shared], name: ref.shared, kind: "state", file: ref.file, reads: [], now, ref };
  }
  const here = described(place);
  const near = here.scope.findLast((known) => known.key === ref);
  if (near) return { ...near, reads: near.reads ?? [], file: place.file };
  const value = info.files[place.file].components[here.component].values[ref];
  return value && { ...value, reads: value.reads ?? [], file: place.file, component: here.component, now: place.now?.[ref], ref };
}

/** What `value`, read at `place`, is worked out from: `[ref, place]` pairs.
 * A prop leads to what the component was given for it. */
function inputs(value, ref, place) {
  if (value.kind !== "prop") return value.reads.map((read) => [read, place]);
  const given = place.from && described(place.from)?.parts.find((part) => part.part === ref);
  return (given?.reads ?? []).map((read) => [read, place.from]);
}

/** Everything that can change what reads `refs` at `place`: the state, the
 * answers and the address behind them, however many steps away. */
function sources(refs, place, found = new Map(), seen = new Map()) {
  for (const ref of refs) {
    const key = JSON.stringify(ref);
    if (!seen.has(place)) seen.set(place, new Set());
    if (seen.get(place).has(key)) continue;
    seen.get(place).add(key);
    const value = look(ref, place);
    if (!value) continue;
    // A page's own prop is part of the address: `/users/<id>`.
    const address = value.kind === "prop" && place.from && described(place.from)?.router;
    if (address || value.kind === "url") found.set("url", { kind: "url", set_by: [] });
    else if (["state", "fetched", "sent", "copied", "given", "theme"].includes(value.kind)) {
      found.set(`${value.file}:${value.line}:${value.name}`, value);
    }
    for (const [read, from] of inputs(value, ref, place)) sources([read], from, found, seen);
  }
  return [...found.values()];
}

/** What an event does, with the callbacks it calls followed to whoever gave
 * them: `{ sets: [[ref, place]], goes, theme }`. */
function effects(event, place, all = { sets: [], goes: false, theme: false }) {
  for (const ref of event.sets) all.sets.push([ref, place]);
  all.goes ||= event.goes;
  all.theme ||= event.theme;
  for (const name of event.calls) {
    const given = place.from && described(place.from)?.events.find((known) => known.event === name);
    if (given) effects(given, place.from, all);
  }
  return all;
}

/** The places that set a value, as `set_by` lists them, with a callback a
 * component was given followed to the button in it that calls it. */
function setters(causes, seen = new Set()) {
  return causes.flatMap((cause) => {
    if (cause.runs) return [cause];
    const key = `${cause.file}:${cause.at}:${cause.event}`;
    if (seen.has(key)) return [];
    seen.add(key);
    const { calls } = info.files[cause.file].places[cause.at];
    const inside = calls?.file && info.files[calls.file].components[calls.name]?.callbacks[cause.event];
    return inside?.length ? setters(inside, seen) : [cause];
  });
}

/** The places written again when the value `ref` of `place` changes. */
function updates(ref, place) {
  const value = look(ref, place);
  const out = [];
  for (const [file, { places, components }] of Object.entries(info.files)) {
    const same = (read, component) =>
      value.component ? read === ref && component === value.component && file === place.file : read.shared === ref.shared && read.file === ref.file;
    for (const [name, { values }] of Object.entries(components)) {
      const changed = new Set();
      const changes = (read) => same(read, name) || (typeof read === "string" && changed.has(read));
      // Values are listed as they are written, but a fetch may come first.
      for (let size = -1; size !== changed.size; ) {
        size = changed.size;
        for (const [known, { reads = [] }] of Object.entries(values)) if (reads.some(changes)) changed.add(known);
      }
      for (const [at, is] of Object.entries(places)) {
        if (is.component !== name) continue;
        const rows = new Set();
        for (const near of is.scope) if (near.reads?.some((read) => changes(read) || rows.has(read))) rows.add(near.key);
        if (is.parts.some((part) => part.reads.some((read) => changes(read) || rows.has(read)))) out.push({ file, at });
      }
    }
  }
  return out;
}

// --- The page -------------------------------------------------------------

const host = document.createElement("spidder-inspect");
host.popover = "manual";
const root = host.attachShadow({ mode: "open" });

/** Whether an element has text of its own. */
const hasText = (element) => [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.data.trim());

/** The part of the app at a point of the window, if there is one. */
function partAt({ x, y }) {
  let element = document.elementsFromPoint(x, y).find((known) => known !== host);
  if (!element) return null;
  // What lets the pointer through, as a greyed-out button of spidder.ui
  // does, isn't among those, but it is what a developer points at.
  for (const inner of element.querySelectorAll("*")) {
    const { left, right, top, bottom } = inner.getBoundingClientRect();
    if (x < left || x > right || y < top || y > bottom) continue;
    if (getComputedStyle(inner).pointerEvents !== "none") continue;
    if (inner.checkVisibility?.({ opacityProperty: true, visibilityProperty: true }) === false) continue;
    if (hasText(inner) || inner.matches(":disabled, svg, img, canvas")) element = inner;
  }
  return partOf(element);
}

/** The part of the app an element is, or is in. */
function partOf(element) {
  for (; element; element = element.parentElement) {
    const place = ownPlace(element);
    if (place) return { place, element: whole(element, place) };
  }
  return null;
}

/** The first element on the page of each place, `app.py:250`, by its place.
 * Read again at most once a second. */
let onPage = { at: -Infinity, first: new Map() };
function firstOf(file, at) {
  if (performance.now() - onPage.at > 1000) {
    onPage = { at: performance.now(), first: new Map() };
    for (const element of document.body.querySelectorAll("*")) {
      const place = ownPlace(element);
      const key = place && `${place.file}:${place.at}`;
      if (key && !onPage.first.has(key)) onPage.first.set(key, element);
    }
  }
  const element = onPage.first.get(`${file}:${at}`);
  return element?.isConnected ? element : null;
}

const short = (text, most) => (text.length > most ? `${text.slice(0, most - 1)}…` : text);

/** The text an element shows, with a space between one element's and another's. */
function textOf(element) {
  let text = "";
  let parent = null;
  const nodes = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
  while (nodes.nextNode() && text.length < 200) {
    if (parent && nodes.currentNode.parentNode !== parent) text += " ";
    parent = nodes.currentNode.parentNode;
    text += nodes.currentNode.data;
  }
  return text.trim().replace(/\s+/g, " ");
}

/** What a place is called in a list: what it says on the page, or its name. */
function called(file, at) {
  const place = { file, at };
  const element = firstOf(file, at);
  const shown = element && whole(element, ownPlace(element));
  const words = shown && (textOf(shown) || shown.getAttribute("aria-label") || shown.getAttribute("placeholder"));
  return words && words.length <= 40 ? `“${words}”` : code(nameOf(place));
}

// --- The box --------------------------------------------------------------

/** An element with text and elements in it; text stays text. */
function h(tag, attributes, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes ?? {})) if (value !== undefined) element.setAttribute(name, value);
  element.append(...children.flat(Infinity).filter((child) => child !== null && child !== undefined));
  return element;
}
const code = (text) => h("code", null, text);

/** `a`, `b` and `c`. */
const listed = (items, word = "and") =>
  items.flatMap((item, index) => [index === 0 ? "" : index === items.length - 1 ? ` ${word} ` : ", ", item]);

/** A link that opens a line in the editor. */
function line(file, at, text) {
  const href = info.files[file].link.replaceAll("{line}", at.line).replaceAll("{column}", at.column);
  return h("a", { href, title: `Open ${file}:${at.line} in the editor` }, text);
}
const lineOf = (file, at) => line(file, at, file === chosen.place.file ? `line ${at.line}` : `${file} line ${at.line}`);

/** How many values are in `value`, itself and all it holds; counted no
 * further than `most`. */
function size(value, most) {
  let count = 1;
  if (value === null || typeof value !== "object") return typeof value === "string" ? 1 + value.length / 60 : count;
  for (const item of Array.isArray(value) ? value : Object.values(value)) {
    if (count > most) break;
    count += size(item, most - count);
  }
  return count;
}

/** The beginning of a list, a dict or a text that is too long to show, so
 * that a million rows aren't written out for one line of the box. */
function beginning(value, left = { items: 60 }) {
  if (left.items-- <= 0) return null;
  if (typeof value === "string") return value.slice(0, 60);
  if (Array.isArray(value)) return value.slice(0, 20).map((item) => beginning(item, left));
  if (value === null || Object.getPrototypeOf(value) !== Object.prototype) return value;
  return Object.fromEntries(Object.entries(value).slice(0, 20).map(([key, item]) => [key, beginning(item, left)]));
}

/** What a value is now, as Python writes it. */
function now(value) {
  try {
    if (!value.now) return null;
    const is = value.now();
    return short(pyRepr(size(is, 60) > 60 ? beginning(is) : is), 34);
  } catch {
    // It raises an error, or its module isn't on the page.
    return null;
  }
}

/** What a source is called in a sentence. */
const sourceName = (value) =>
  value.kind === "url" ? "the page's address" : value.kind === "theme" ? "the theme" : value.kind === "given" ? ["what ", code(value.by), " gives it"] : code(value.name);

/** The value `ref` at `place`, what it is now and where it is written, then
 * what it is worked out from, a step further in. What the box has told
 * already, `seen`, isn't worked out again. */
function tree(ref, place, seen, depth = 0) {
  const value = look(ref, place);
  const key = value && `${value.file}:${value.line}:${value.name}`;
  if (!value || (depth && seen.has(key))) return [];
  const told = seen.has(key);
  seen.add(key);
  const is = now(value);
  const kind = { fetched: "the answer to a request", sent: "set by a request", copied: "set by copying", url: "from the page's address", theme: "the theme shown", row: "a row", given: ["from ", code(value.by ?? "")] }[value.kind];
  const about = [is === null ? null : [" is ", code(is)], kind ? [", ", kind] : null, value.line ? [", ", lineOf(value.file, value)] : null];
  return [
    h("div", { style: `padding-left:${depth * 14}px` }, code(value.name), about),
    ...(told ? [] : inputs(value, ref, place)).flatMap(([read, from]) => tree(read, from, seen, depth + 1)),
  ];
}

const DOING = { click: "Clicking", input: "Typing in", change: "Changing", submit: "Submitting" };
/** An event on `what`, as the start of a sentence: "Clicking “Add”". */
function doing(event, what) {
  const does = DOING[event.replace(/^on_/, "")];
  // Its own name for the rest: `on_select`, or a function in a prop, `actions`.
  const name = code(event.startsWith("on_") || described(chosen.place).calls ? event : `on_${event}`);
  if (what === "it") return does ? `${does} it` : ["Its ", name];
  return does ? [does, " ", what] : [name, " of ", what];
}
const PARTS = { text: "Text", class: "Style", style: "Style", disabled: "Greyed out", value: "Value", inside: "What's inside", rows: "Rows", use: "Its JavaScript" };
const RUNS = { every: "A timer", after: "A timer", mount: "The page opening", cleanup: "Leaving the page" };

/** What the box says of the part chosen: a sentence or two, and the rest. */
function describe({ place, element }) {
  const is = described(place);
  const says = [];
  const rows = [];
  const row = (name, ...lines) => lines.flat().length && rows.push(h("dt", null, name), h("dd", null, ...lines));

  const refs = is.parts.flatMap((part) => part.reads);
  const from = sources(refs, place);
  const off = element.matches(":disabled") || element.getAttribute("aria-disabled") === "true";
  if (off) {
    const why = sources(is.parts.find((part) => part.part === "disabled")?.reads ?? [], place);
    const each = why.map((value) => [sourceName(value), now(value) === null ? "" : [" (now ", code(now(value)), ")"]]);
    if (why.length === 1 && now(why[0]) !== null) says.push(["Greyed out because ", sourceName(why[0]), " is ", code(now(why[0])), "."]);
    // Of several, which one did it isn't known.
    else says.push(why.length ? ["Greyed out. That depends on ", listed(limit(each)), "."] : "Greyed out.");
  }

  const sets = new Map();
  for (const event of is.events) {
    const all = effects(event, place);
    const does = [];
    const names = new Set();
    for (const [ref, at] of all.sets) {
      const value = look(ref, at);
      if (!value) continue;
      names.add(value.name);
      sets.set(`${value.file}:${value.line}:${value.name}`, [ref, at]);
    }
    if (names.size) does.push(["sets ", listed(limit([...names].map(code)))]);
    if (all.goes) does.push("opens another page");
    if (all.theme) does.push("changes the theme");
    if (does.length) says.push([doing(event.event, "it"), " ", listed(does), "."]);
  }
  if (from.length) says.push(["Changes when ", listed(limit(from.map(sourceName)), "or"), " changes."]);
  // spidder.ui's own may hold state, and fetch.
  else if (!says.length && is.calls) says.push("Nothing in your code changes it.");
  else if (!says.length) says.push(element.childElementCount ? "Never changes itself. A part inside it may." : "Never changes.");

  const seen = new Set();
  const trees = (reads) => [...new Set(reads.map((read) => JSON.stringify(read)))].flatMap((read) => tree(JSON.parse(read), place, seen));
  const parts = new Map();
  for (const part of is.parts) {
    const name = PARTS[part.part] ?? part.part;
    parts.set(name, [...(parts.get(name) ?? []), ...part.reads]);
  }
  for (const [name, reads] of parts) row(Object.values(PARTS).includes(name) ? name : code(name), trees(reads));
  row("On the page because of", trees(is.shown.flatMap(({ reads }) => reads)));
  const changers = setters(from.flatMap((value) => value.set_by ?? []));
  row("Changed by", limit(changers.map((cause) => h("div", null, cause.runs ? RUNS[cause.runs] : doing(cause.event, called(cause.file, cause.at)), ", ", lineOf(cause.file, cause))), 6));
  for (const [ref, at] of sets.values()) {
    const value = look(ref, at);
    const others = updates(ref, at).map((known) => h("div", null, called(known.file, known.at), ", ", lineOf(known.file, info.files[known.file].places[known.at])));
    row([code(value.name), " updates"], limit(others, 6));
  }
  if (place.from) row("Part of", h("div", null, code(is.component), ", made on ", lineOf(place.from.file, described(place.from))));
  return { says, rows };
}

/** The first `most` of a list, and how many more there are. */
function limit(items, most = 3) {
  return items.length <= most + 1 ? items : [...items.slice(0, most), `${items.length - most} more`];
}

const CSS = `
:host{all:initial!important;position:fixed!important;inset:0!important;width:auto!important;height:auto!important;margin:0!important;padding:0!important;border:0!important;background:none!important;overflow:hidden!important;pointer-events:none!important;z-index:2147483647!important;color-scheme:inherit!important}
:host([data-picking]){pointer-events:auto!important;cursor:crosshair!important}
*{box-sizing:border-box}
[hidden]{display:none!important}
.mark{position:absolute;border:2px solid #e40c1c;border-radius:5px;background:#e40c1c14;pointer-events:none}
.mark b{position:absolute;left:-2px;top:100%;margin-top:3px;padding:1px 7px;border-radius:4px;background:#d10a19;color:#fff;font:500 12px/1.5 ui-monospace,Menlo,Consolas,monospace;white-space:nowrap}
.mark.over b{top:auto;bottom:100%;margin:0 0 3px}
.hint,.box{background:#fff;color:#111114;border:1px solid #d4d4da;box-shadow:0 8px 28px #0003;font:14px/1.5 system-ui,sans-serif}
.hint{position:absolute;left:50%;bottom:20px;transform:translateX(-50%);max-width:calc(100% - 24px);padding:7px 16px;border-radius:99px;pointer-events:none}
.box{position:absolute;width:min(380px,calc(100% - 16px));max-height:min(460px,calc(100% - 16px));display:flex;flex-direction:column;padding:14px 16px 16px;border-radius:10px;pointer-events:auto;cursor:default;user-select:none;-webkit-user-select:none}
h2{margin:0 32px 0 0;font:600 15px/1.5 system-ui,sans-serif;overflow-wrap:anywhere}
p{margin:6px 0 0}
code{font:500 13px ui-monospace,Menlo,Consolas,monospace;overflow-wrap:anywhere}
h2 code{color:#c70a18}
a{color:#c70a18;text-underline-offset:3px;cursor:pointer}
dl{flex:0 1 auto;min-height:60px;overflow:auto;display:grid;grid-template-columns:minmax(0,auto) minmax(0,1fr);gap:8px 16px;margin:12px 0 0;padding-top:12px;border-top:1px solid #e4e4e7;font-size:13px}
dl a{white-space:nowrap}
dt{max-width:104px;color:#55555e;overflow-wrap:anywhere}
dd{margin:0;min-width:0}
.acts{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.acts>*{padding:6px 13px;border:1px solid #d4d4da;border-radius:7px;background:none;color:inherit;font:500 13px/1.5 system-ui,sans-serif;text-decoration:none;cursor:pointer}
.acts>:hover{border-color:currentColor}
.acts>a{border-color:#111114;background:#111114;color:#fff}
.x{position:absolute;top:8px;right:8px;width:30px;height:30px;border:0;border-radius:7px;background:none;color:#55555e;font:20px/1 system-ui,sans-serif;cursor:pointer}
.x:hover{color:inherit}
:focus-visible{outline:2px solid #e40c1c;outline-offset:2px}
@supports (color:light-dark(#fff,#000)){
.hint,.box{background:light-dark(#fff,#18181b);color:light-dark(#111114,#f4f4f5);border-color:light-dark(#d4d4da,#3f3f46)}
h2 code,a{color:light-dark(#c70a18,#ff7a85)}
dl{border-color:light-dark(#e4e4e7,#3f3f46)}
dt,.x{color:light-dark(#55555e,#a9a9b4)}
.acts>*{border-color:light-dark(#d4d4da,#3f3f46)}
.acts>a{border-color:light-dark(#111114,#f4f4f5);background:light-dark(#111114,#f4f4f5);color:light-dark(#fff,#111114)}
}`;

const mark = h("div", { class: "mark", hidden: "" }, h("b"));
const box = h("div", { class: "box", role: "dialog", "aria-label": "The Python behind this part", hidden: "" });
const hint = h("div", { class: "hint", role: "status", hidden: "" });
root.append(h("style", null, CSS), mark, hint, box);

/** Mark `part` on the page, with its name and line. */
function outline(part) {
  const rect = part?.element.isConnected && part.element.getBoundingClientRect();
  mark.hidden = !rect || (!rect.width && !rect.height);
  if (mark.hidden) return;
  mark.style.cssText = `left:${rect.left - 3}px;top:${rect.top - 3}px;width:${rect.width + 6}px;height:${rect.height + 6}px`;
  mark.classList.toggle("over", rect.bottom + 28 > innerHeight && rect.top > 28);
  // The box says it once it is there.
  mark.firstChild.hidden = !picking;
  mark.firstChild.textContent = `${nameOf(part.place)} · line ${described(part.place).line}`;
}

/** How much of the app the box would hide at a place: of some points in it,
 * those with text or, worse, something to press under them. */
function hides(left, top, width, height) {
  let covered = 0;
  for (let x = 0.02; x < 1; x += 0.16) {
    for (let y = 0.02; y < 1; y += 0.12) {
      const under = document.elementsFromPoint(left + width * x, top + height * y).find((known) => known !== host);
      if (under?.closest("button, input, select, textarea, a")) covered += 3;
      else if (under && (hasText(under) || under.closest("svg, img, canvas"))) covered++;
    }
  }
  return covered;
}

/** Put the box near what it is about, where it hides least of the app
 * (`"choose"`). It stays there when the page scrolls or the text changes,
 * only kept in the window; but opened up (`"more"`), it mustn't cover what it
 * is about. */
function placeBox(why) {
  const { width, height } = box.getBoundingClientRect();
  const about = chosen.element.getBoundingClientRect();
  const apart = (left, top) =>
    Math.hypot(Math.max(about.left - left - width, left - about.right, 0), Math.max(about.top - top - height, top - about.bottom, 0));
  const farRight = Math.max(8, innerWidth - width - 8);
  const farDown = Math.max(8, innerHeight - height - 8);
  let left = Math.min(box.offsetLeft, farRight);
  let top = Math.min(box.offsetTop, farDown);
  if (why === "choose" || (why === "more" && !apart(left, top))) {
    const x = Math.max(8, Math.min(about.left, farRight));
    const y = Math.max(8, Math.min(about.top, farDown));
    const below = [14, 84, 154].flatMap((gap) => [[x, about.bottom + gap], [farRight, about.bottom + gap]]);
    const beside = [...below, [x, about.top - height - 14], [about.right + 14, y], [about.left - width - 14, y]];
    const corners = [[farRight, farDown], [farRight, 8], [8, farDown], [8, 8]];
    let least = Infinity;
    for (const [atX, atY] of [...beside, ...corners]) {
      if (atX < 8 || atY < 8 || atX > farRight || atY > farDown) continue;
      // On the part itself is worst; then what it hides, then how far it is.
      const cost = (apart(atX, atY) ? 0 : 30) + hides(atX, atY, width, height) + apart(atX, atY) / 150;
      if (cost < least) [least, left, top] = [cost, atX, atY];
    }
  }
  box.style.left = `${left}px`;
  box.style.top = `${top}px`;
}

/** Write the box again, if what it says has changed. */
let written = "";
function write() {
  const { place, element } = chosen;
  const is = described(place);
  const { says, rows } = describe(chosen);
  const outer = partOf(element.parentElement);
  const content = [
    h("h2", null, code(nameOf(place)), " from ", line(place.file, is, `${place.file} line ${is.line}`)),
    says.map((sentence) => h("p", null, sentence)),
    more && rows.length ? h("dl", null, rows) : null,
    h(
      "div",
      { class: "acts" },
      line(place.file, is, "Open in editor"),
      rows.length ? h("button", { "data-do": "more", "aria-expanded": String(more) }, more ? "Less" : "More") : null,
      outer ? h("button", { "data-do": "outer", title: `${nameOf(outer.place)}, line ${described(outer.place).line}` }, "Parent") : null,
    ),
    h("button", { class: "x", "data-do": "close", "aria-label": "Close" }, "×"),
  ].flat().filter(Boolean);
  const text = content.map((element) => element.outerHTML).join("");
  if (text === written) return;
  written = text;
  const focused = root.activeElement?.dataset.do;
  const down = box.querySelector("dl")?.scrollTop;
  box.replaceChildren(...content);
  if (down) box.querySelector("dl")?.scrollTo(0, down);
  if (focused) box.querySelector(`[data-do=${focused}]`)?.focus({ preventScroll: true });
}

// --- When it shows --------------------------------------------------------

/** What happens on the box, or while a part is being chosen, isn't the
 * app's: its menus stay open and its buttons aren't pressed. */
const EVENTS = "pointerdown pointerup pointermove pointerover pointerout mousedown mouseup mousemove mouseover mouseout click dblclick auxclick contextmenu touchstart touchend focusin focusout keyup".split(" ");
function ours(event) {
  if (!event.composedPath().includes(host)) return;
  event.stopImmediatePropagation();
  // The app's own field keeps its focus.
  if (event.type === "mousedown") event.preventDefault();
  if (event.type === "contextmenu" && picking) event.preventDefault();
  if (event.type === "pointermove") pointer = { x: event.clientX, y: event.clientY };
  if (event.type !== "click") return;
  if (picking) {
    const part = partAt({ x: event.clientX, y: event.clientY });
    if (part) choose(part);
    return;
  }
  const does = event.composedPath()[0].closest?.("[data-do]")?.dataset.do;
  if (does === "close") close();
  if (does === "outer") choose(partOf(chosen.element.parentElement));
  if (does === "more") {
    more = !more;
    write();
    placeBox("more");
  }
}

/** Put it all above everything on the page, whatever the app's own z-index.
 * A modal dialog lets nothing outside it be clicked, so it goes in with it. */
function attach() {
  const top = [...document.querySelectorAll("dialog:modal")].at(-1) ?? document.documentElement;
  if (host.parentNode === top) return;
  top.append(host);
  host.showPopover?.();
}

/** Follow the page while the box or the mark is on it. */
let last = 0;
let under = { pointer: null, part: null };
function follow(time) {
  if (!picking && !chosen) return;
  attach();
  // The app may change what is under a pointer that stays where it is.
  const again = time - last > 250;
  if (again) last = time;
  if (picking && pointer && (again || under.pointer !== pointer)) under = { pointer, part: partAt(pointer) };
  outline(picking ? under.part : chosen);
  if (chosen && again) {
    write();
    placeBox();
  }
  requestAnimationFrame(follow);
}

function show() {
  if (host.isConnected) return;
  attach();
  for (const type of EVENTS) addEventListener(type, ours, true);
  requestAnimationFrame(follow);
}

async function start() {
  try {
    if (!info) {
      const answer = await fetch("/__spidder/places.json");
      if (!answer.ok) throw new Error(answer.statusText);
      info = await answer.json();
    }
    for (const [file, { shared }] of Object.entries(info.files)) {
      if (Object.keys(shared).length) modules.set(file, await import(`/${file.replace(/\.py$/, ".js")}`));
    }
  } catch {
    console.error("spidder dev isn't answering, so it can't say which Python makes the page. Is it still running?");
    return;
  }
  chosen = null;
  picking = true;
  under = { pointer: null, part: null };
  box.hidden = true;
  hint.hidden = false;
  hint.textContent = "Click a part of the page to see its Python. Esc to stop.";
  host.toggleAttribute("data-picking", true);
  show();
}

function choose(part) {
  picking = false;
  chosen = part;
  written = "";
  host.toggleAttribute("data-picking", false);
  hint.hidden = true;
  box.hidden = false;
  write();
  placeBox("choose");
}

function close() {
  picking = false;
  chosen = null;
  more = false;
  host.remove();
  for (const type of EVENTS) removeEventListener(type, ours, true);
}

/** Whether these are the keys of the `inspect` setting, `alt+x`. */
const held = new Set(document.querySelector("script[data-shortcut]").dataset.shortcut.split("+"));
const key = [...held].at(-1);
held.delete(key);
function pressed(event) {
  // The key that types this letter: on a Mac, Option+X types ≈, and a
  // keyboard of other letters has none. Shift+1 types another sign too.
  const same = /^[a-z]$/i.test(event.key) ? event.key.toLowerCase() === key : event.code === (/\d/.test(key) ? `Digit${key}` : `Key${key.toUpperCase()}`);
  return same && event.altKey === held.has("alt") && event.ctrlKey === held.has("ctrl") && event.metaKey === held.has("cmd") && event.shiftKey === held.has("shift");
}

addEventListener("pointermove", (event) => (pointer = { x: event.clientX, y: event.clientY }), { capture: true, passive: true });
addEventListener(
  "keydown",
  (event) => {
    const open = picking || chosen;
    if (pressed(event)) {
      if (picking) close();
      else start();
    } else if (open && event.key === "Escape") close();
    else {
      if (open && event.composedPath().includes(host)) event.stopImmediatePropagation();
      return;
    }
    event.preventDefault();
    event.stopImmediatePropagation();
  },
  true,
);
