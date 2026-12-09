// Verifies the architectural claim against generated output: one DOM write per
// update, and zero element re-creation. Run after `spidderc`:  node tests/surgical-dom.mjs
import { signal, effect, mount } from "../dist/runtime.js";
import { Counter } from "../dist/counter.js";

let created = 0, textWrites = 0;

class Node {
  constructor() { this.children = []; }
  appendChild(c) { this.children.push(c); return c; }
}
class El extends Node {
  constructor(tag) { super(); this.tag = tag; this.listeners = {}; created++; }
  setAttribute(k, v) { (this.attrs ??= {})[k] = v; }
  addEventListener(e, fn) { this.listeners[e] = fn; }
}
class Txt extends Node {
  constructor(d) { super(); this._d = d; }
  get data() { return this._d; }
  set data(v) { this._d = v; textWrites++; }
}
globalThis.document = {
  createElement: (t) => new El(t),
  createTextNode: (d) => new Txt(d),
};

const root = new Node();
mount(Counter, root);
await new Promise(r => queueMicrotask(r));

const find = (n, p) => n instanceof Txt && p(n.data) ? n
  : (n.children ?? []).reduce((a, c) => a ?? find(c, p), null);
const label = find(root, d => d.startsWith("Clicks:"));
const btn = (function walk(n) {
  return n.tag === "button" ? n : (n.children ?? []).reduce((a, c) => a ?? walk(c), null);
})(root);

const assert = (ok, msg) => console.log(`${ok ? "PASS" : "FAIL"}  ${msg}`);

assert(label?.data === "Clicks: 0", `initial text is "Clicks: 0" (got "${label?.data}")`);
const elementsAfterMount = created;

// One click -> one text write, and no new elements created.
const writesBefore = textWrites;
btn.listeners.click();
await new Promise(r => queueMicrotask(r));
assert(label.data === "Clicks: 1", `after 1 click text is "Clicks: 1" (got "${label.data}")`);
assert(textWrites - writesBefore === 1, `exactly 1 text write per click (got ${textWrites - writesBefore})`);
assert(created === elementsAfterMount, `no elements re-created on update (got ${created - elementsAfterMount} new)`);

// Many clicks: elements must never be rebuilt.
for (let i = 0; i < 50; i++) { btn.listeners.click(); await new Promise(r => queueMicrotask(r)); }
assert(label.data === "Clicks: 51", `after 51 clicks text is "Clicks: 51" (got "${label.data}")`);
assert(created === elementsAfterMount, "still zero element re-creation after 51 updates");

// Setting an equal value must not touch the DOM at all.
const w = textWrites;
const s = signal(7);
let runs = 0;
effect(() => { s.get(); runs++; });
s.set(7);
await new Promise(r => queueMicrotask(r));
assert(runs === 1, `equal value does not re-run effect (runs=${runs})`);

// An effect must only fire for signals it actually read.
const a = signal(1), b = signal(1);
let aRuns = 0;
effect(() => { a.get(); aRuns++; });
b.set(2);
await new Promise(r => queueMicrotask(r));
assert(aRuns === 1, `unrelated signal does not fire effect (aRuns=${aRuns})`);
