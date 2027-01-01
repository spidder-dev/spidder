// spidder runtime — fine-grained reactivity with ownership.
//
// A signal holds a value and the set of effects that read it. Setting a signal
// notifies only those effects, and each one writes a single DOM node. There is
// no virtual tree and nothing is diffed.
//
// Effects belong to the scope that created them. When a conditional branch or
// a list row is removed, its scope is disposed, which stops every effect
// inside it — so nodes that have left the page are never written to again.
//
// Where Python and JavaScript disagree (truthiness, ==, +, sorting), the
// helpers at the bottom implement Python's rules. The compiler only calls
// them where its kind inference cannot prove JavaScript already agrees.

/** The effect currently running. Signal reads during a run subscribe to it. */
let CURRENT = null;

/** Cleanups for the scope currently being built, or null at the top level. */
let OWNER = null;

/**
 * Told about an error in an effect or computed value created while it is
 * set: a `Router` sets it while it builds a page, so that a page that fails
 * is taken away. Null outside any page.
 */
let CATCHER = null;

/** Errors already reported, so one that passes through several readers is
 * reported once. */
const REPORTED = new WeakSet();

/** Effects and computed values queued for the next microtask: a binary heap
 * on `order`, oldest first (see `flush`). A queued node has `queued` set, so
 * it is queued once; a disposed one stays in until its turn, and is skipped. */
const QUEUE = [];
let flushing = false;
/** How many effects and computed values have been made: each node's `order`. */
let CREATED = 0;

/**
 * A reactive value. A class, not a closure, so that a debugger shows what it
 * holds: `count` in a paused component reads `Signal {value: 3, ...}`.
 */
class Signal {
  constructor(value) {
    this.value = value;
    this.subscribers = new Set();
  }

  get() {
    // Reading inside an effect is what wires the dependency. This is why
    // there are no dependency arrays.
    if (CURRENT) {
      this.subscribers.add(CURRENT);
      CURRENT.sources.add(this.subscribers);
    }
    return this.value;
  }

  set(next) {
    if (Object.is(this.value, next)) return; // Equal values change nothing.
    this.value = next;
    for (const sub of this.subscribers) schedule(sub);
  }
}

/** Create a reactive value. */
export function signal(initial) {
  return new Signal(initial);
}

// --- Keeping state over a reload (spidder dev) ----------------------------

/** Each `state()` of a development build that is still on the page, in the
 * order made: `{ key, sig, initial }`. */
const DEV_STATES = new Set();
/** What `saveDevState` saved before the page reloaded: key → a list, in the
 * order made, of `[value, initial]` as JSON, or null for one it could not
 * keep. Read once, when the first `state()` is made. */
let DEV_STATE_BEFORE = null;

/**
 * `state()` in a development build: a signal that keeps its value when
 * `spidder dev` reloads the page after a save. The n-th `Counter.count`
 * made after the reload takes the value of the n-th one that was on the
 * page, if the code still starts it at the same value, and both are plain
 * data: numbers, text, booleans, None, and lists and dicts of them. A
 * release build calls `signal` instead, so none of this ships.
 */
export function devState(key, initial) {
  if (DEV_STATE_BEFORE === null) {
    DEV_STATE_BEFORE = new Map();
    try {
      const saved = sessionStorage.getItem("spidder-kept");
      sessionStorage.removeItem("spidder-kept");
      if (saved) DEV_STATE_BEFORE = new Map(Object.entries(JSON.parse(saved)));
    } catch {
      // No storage (a sandboxed frame), or not ours: start afresh.
    }
    // Only what the page builds as it loads takes a value back: a row that
    // appears later is new.
    setTimeout(() => DEV_STATE_BEFORE.clear());
  }
  let value = initial;
  const was = DEV_STATE_BEFORE.get(key)?.shift();
  if (was && was[1] === devJson(initial)) value = JSON.parse(was[0]);
  const sig = new Signal(value);
  const entry = { key, sig, initial };
  DEV_STATES.add(entry);
  if (OWNER) OWNER.push(() => DEV_STATES.delete(entry));
  return sig;
}

/** Save every `state()` on the page for `devState` to take after a reload:
 * the `spidder dev` page calls it just before it reloads. */
export function saveDevState() {
  const saved = {};
  for (const { key, sig, initial } of DEV_STATES) {
    const value = devJson(sig.value);
    const from = devJson(initial);
    (saved[key] ??= []).push(value === undefined || from === undefined ? null : [value, from]);
  }
  try {
    sessionStorage.setItem("spidder-kept", JSON.stringify(saved));
  } catch {
    // Too big, or no storage: the reload starts afresh.
  }
}

/** `value` as JSON if it is plain data that JSON gives back as it was, else undefined. */
function devJson(value) {
  const plain = (v) =>
    v === null ||
    typeof v === "string" ||
    typeof v === "boolean" ||
    (typeof v === "number" && Number.isFinite(v)) ||
    (Array.isArray(v) && !isTuple(v) && v.every(plain)) ||
    // A dict with keys that are not strs keeps them in a table JSON would lose.
    (typeof v === "object" && Object.getPrototypeOf(v) === Object.prototype && !v[KEYS] && Object.values(v).every(plain));
  return plain(value) ? JSON.stringify(value) : undefined;
}

// --- Kept in the browser between visits -----------------------------------

/** Each `saved_state()` on the page, by name: every component that asks for
 * one name shares one value. */
const SAVED = new Map();
/** Whether values go to the browser's storage: not in a test, whose page
 * starts with nothing kept and leaves nothing behind. */
let STORED = true;
/** Whether the console was told that a value could not be kept. */
let UNSAVED = false;

/** `saved_state(name, initial)`: a signal that writes each value it is set
 * to in `localStorage`, under the app's name and its own. */
class SavedSignal extends Signal {
  constructor(name, initial) {
    super(initial);
    this.name = name;
    this.initial = initial;
    // Every `spidder dev` is at localhost:8000: the page's head names the
    // app, so that two at one address don't read each other's values.
    const app = document.querySelector('meta[name="spidder-app"]')?.content ?? "";
    this.key = `spidder-saved:${app}:${name}`;
    this.value = this.kept();
  }

  /** What the browser holds, or the starting value: when it holds nothing,
   * or what an older version of the app kept, of another kind. */
  kept() {
    if (!STORED) return this.initial;
    try {
      const value = JSON.parse(localStorage.getItem(this.key) ?? "");
      return sameKind(value, this.initial) ? value : this.initial;
    } catch {
      return this.initial; // Nothing kept, not ours, or no storage.
    }
  }

  set(next) {
    if (Object.is(this.value, next)) return;
    checkSaved(this.name, next);
    super.set(next);
    if (!STORED) return;
    try {
      localStorage.setItem(this.key, JSON.stringify(next));
    } catch (error) {
      if (!UNSAVED) console.warn(`saved_state(${repr(this.name)}) works, but this browser did not keep it: ${error.message}`);
      UNSAVED = true;
    }
  }

  /** The app in another tab set it, or the browser's storage was cleared. */
  follow() {
    super.set(this.kept());
  }
}

/** `saved_state(name, initial)`: the signal called `name`, made the first time. */
export function savedState(name, initial) {
  checkSaved(name, initial);
  let sig = SAVED.get(name);
  if (!sig) {
    if (SAVED.size === 0) {
      addEventListener("storage", (event) => {
        // A null key: all of it was cleared.
        for (const sig of SAVED.values()) if (event.key === null || event.key === sig.key) sig.follow();
      });
    }
    SAVED.set(name, (sig = new SavedSignal(name, initial)));
  } else if (!sameKind(sig.initial, initial)) {
    const [one, other] = [typeName(sig.initial), typeName(initial)];
    throw pyError("ValueError", `saved_state(${repr(name)}) starts as ${one} in one place and ${other} in another: give each a name of its own`);
  }
  return sig;
}

/** For `spidder test`: keep values in this page's memory only. */
export function savedInMemory() {
  STORED = false;
}

/** Whether both are text, or both lists, and so on. None goes with anything. */
function sameKind(a, b) {
  return a === null || b === null || (typeof a === typeof b && Array.isArray(a) === Array.isArray(b));
}

/** Refuse a value that JSON would not give back as it was. */
function checkSaved(name, value) {
  const wrong = unkept(value);
  if (wrong) {
    throw pyError(
      "TypeError",
      `saved_state(${repr(name)}) can't keep ${wrong}: a browser keeps text, numbers, True and False, None, and lists and dicts of them`,
    );
  }
}

/** What in `value` is not plain data, in words, or null. */
function unkept(value) {
  if (value === null || typeof value === "string" || typeof value === "boolean") return null;
  if (typeof value === "number") return Number.isFinite(value) ? null : `the number ${repr(value)}`;
  const list = Array.isArray(value) && !isTuple(value);
  if (!list && Object.getPrototypeOf(Object(value)) !== Object.prototype) return `a value of type ${typeName(value)}`;
  // Its other keys are in a table that JSON would lose.
  if (value[KEYS]) return "a dict with a key that is not text";
  for (const item of Object.values(value)) {
    const wrong = unkept(item);
    if (wrong) return wrong;
  }
  return null;
}

// --- Where an element is in the Python (spidder dev) ----------------------

/** The place of each element that a module served by `spidder dev` made:
 * `{ file, at, from, now }`, the file and the byte offset of the Python that
 * makes it; the call of the component it is in, a place too: null for the
 * component on the page itself; and, by name, a function that gives each
 * value of that component as it is now. A release build makes none of this. */
const PLACES = new WeakMap();
/** The call that is about to be made, until its component asks. */
let CALLING = null;

/** `element`, which the Python at `at` in `file` makes. */
export function placed(element, file, at, from, now) {
  PLACES.set(element, { file, at, from, now });
  return element;
}

/** The Python at `at` in `file` calls a component, which it does next. */
export function calls(file, at, from, now) {
  CALLING = { file, at, from, now };
}

/** The call that made the component asking, null if none did. */
export function caller() {
  const call = CALLING;
  CALLING = null;
  return call;
}

/** The place of `element`, undefined for one no Python makes. */
export function placeOf(element) {
  return PLACES.get(element);
}

/**
 * A computed value as its readers see it: a signal that the calculation
 * sets, and that raises the calculation's error, if it failed, when read.
 */
class Computed extends Signal {
  constructor() {
    super(undefined);
    this.failure = null;
  }

  get() {
    const current = super.get();
    if (this.failure) throw this.failure;
    return current;
  }
}

/** Run `fn` now, and again whenever a signal it read changes. */
export function effect(fn) {
  const node = { fn, sources: new Set(), disposed: false, catcher: CATCHER, order: ++CREATED };
  // The node itself, not a closure: a list of 5,000 rows makes 10,000 of them.
  if (OWNER) OWNER.push(node);
  run(node);
  return () => dispose(node);
}

/**
 * A value worked out from other values: `total = sum(...)` in a component.
 * It is recalculated once when something it read changes, and the places
 * that show it update only if the result is different, so an unrelated
 * change costs nothing.
 *
 * If working it out raises an error, reading it raises the same error, as
 * Python would at the line that computed it: what shows the value is not
 * written, rather than written with a wrong one, and nothing is ever shown
 * as `undefined` or `NaN`. It recovers when a later calculation succeeds.
 */
export function computed(fn) {
  const value = new Computed();
  let last;
  let first = true;
  const node = {
    fn() {
      let next;
      try {
        next = fn();
      } catch (error) {
        value.failure = error;
        first = true;
        // A new object each time, so whatever reads the value runs, and fails too.
        value.set({});
        throw error;
      }
      value.failure = null;
      // A list or dict that comes out equal changes nothing either.
      if (first || !eq(last, next)) value.set(next);
      first = false;
      last = next;
    },
    sources: new Set(),
    disposed: false,
    catcher: CATCHER,
    order: ++CREATED,
  };
  if (OWNER) OWNER.push(node);
  run(node);
  return value;
}

/** Run `fn` without subscribing the current effect to anything it reads. */
export function untrack(fn) {
  const previous = CURRENT;
  CURRENT = null;
  try {
    return fn();
  } finally {
    CURRENT = previous;
  }
}

/**
 * Conditional rendering.
 *
 * Renders `buildThen()` while `test()` is truthy and `buildElse()` otherwise
 * (either may be null, meaning nothing). Only truthiness is tracked: if
 * `count > 0` stays true as count goes 1 -> 2, the branch is left untouched.
 *
 * Returns a fragment holding the current branch followed by an empty comment
 * used as a position marker, so the parent can append it like any node.
 */
export function when(test, buildThen, buildElse) {
  const anchor = document.createComment("");
  const fragment = document.createDocumentFragment();
  fragment.appendChild(anchor);

  let shown; // undefined until the first run, then true or false
  let nodes = []; // top-level DOM nodes of the mounted branch
  let disposeBranch = null; // tears down the branch's effects

  const clear = () => {
    if (disposeBranch) disposeBranch();
    for (const node of nodes) node.remove();
    nodes = [];
    disposeBranch = null;
  };

  // If the scope containing this conditional is torn down, remove our nodes
  // too. A nested conditional relies on this when its parent branch closes.
  if (OWNER) {
    OWNER.push(() => {
      clear();
      anchor.remove();
    });
  }

  effect(() => {
    // The compiler has already applied Python truthiness where needed.
    const next = Boolean(test());
    if (next === shown) return;
    shown = next;

    untrack(() => {
      clear();
      const build = next ? buildThen : buildElse;
      if (!build) return;

      const [node, dispose] = scope(build);
      // A branch can itself be a fragment (a nested conditional); record its
      // children before insertion empties it.
      nodes = node.nodeType === 11 ? [...node.childNodes] : [node];
      disposeBranch = dispose;
      anchor.parentNode.insertBefore(node, anchor);
    });
  });

  return fragment;
}

/** The chooser a caller's lambda gives for these live values (see `pick`). */
function chooserOf(builder, args) {
  if (typeof builder !== "function") {
    throw pyError("TypeError", `'${typeName(builder)}' object is not callable`);
  }
  return builder(...args);
}

/**
 * `cell(row, key)` in a lambda that is itself given to a prop that builds
 * elements: what `builder` chooses, for that lambda's own chooser. So its
 * `None` stays `None`, and whoever calls the lambda can use its fallback.
 *
 * `builder` is first called when this is chosen: `cell(key) if cell else
 * None` never calls a `cell` that was not given.
 */
export function given(builder, args) {
  let choose = null;
  return () => (choose ??= chooserOf(builder, args))();
}

/**
 * Where a component calls a prop that builds elements: `cell(row, key) or
 * fallback` in its view.
 *
 * `builder(...args)` is the caller's lambda, given live values (objects with
 * `get()`). It returns a chooser, which gives the build function of the
 * branch to show, or null for `None`. Like `when`, the branch is built in its
 * own scope and swapped only when the choice changes; while the chooser gives
 * null, `fallback` is built instead (or nothing, if there is none).
 */
export function pick(builder, args, fallback) {
  const choose = chooserOf(builder, args);
  const anchor = document.createComment("");
  const fragment = document.createDocumentFragment();
  fragment.appendChild(anchor);

  let shown; // the build function shown, null for nothing
  let nodes = [];
  let disposeBranch = null;

  const clear = () => {
    if (disposeBranch) disposeBranch();
    for (const node of nodes) node.remove();
    nodes = [];
    disposeBranch = null;
  };
  if (OWNER) {
    OWNER.push(() => {
      clear();
      anchor.remove();
    });
  }

  effect(() => {
    const next = choose() ?? fallback ?? null;
    if (next === shown) return;
    shown = next;
    untrack(() => {
      clear();
      if (!next) return;
      const [node, dispose] = scope(next);
      nodes = node.nodeType === 11 ? [...node.childNodes] : [node];
      disposeBranch = dispose;
      anchor.parentNode.insertBefore(node, anchor);
    });
  });

  return fragment;
}

/**
 * Keyed list rendering.
 *
 * `source()` yields the list. `keyOf(item)` gives each item's identity (or
 * `keyOf` is null to key by the item itself). `buildRow(item)` builds one row
 * from a signal holding that row's item, and returns a single DOM node.
 *
 * On every change: rows whose key survives are kept and given their new item;
 * rows whose key vanished are disposed and removed; new keys get new rows.
 * Kept rows that are already in the right relative order stay put; only the
 * rest are moved.
 */
export function each(source, keyOf, buildRow) {
  const anchor = document.createComment("");
  const fragment = document.createDocumentFragment();
  fragment.appendChild(anchor);

  let rows = []; // { key, item, node, cleanups }, in DOM order
  let warned = false;

  const removeRow = (row) => {
    cleanUp(row.cleanups);
    row.node.remove();
  };

  // If the scope containing this list is torn down, remove every row.
  if (OWNER) {
    OWNER.push(() => {
      for (const row of rows) removeRow(row);
      rows = [];
      anchor.remove();
    });
  }

  const reconcile = (items) => {
    const parent = anchor.parentNode;

    // Fast path: everything removed.
    if (items.length === 0) {
      // A list that is all its parent holds (a table's body, say) empties
      // it in one write, as hand-written code does, rather than taking the
      // rows out one by one.
      if (rows.length > 1 && parent.childNodes.length === rows.length + 1) {
        for (const row of rows) cleanUp(row.cleanups);
        parent.textContent = "";
        parent.appendChild(anchor);
      } else {
        for (const row of rows) removeRow(row);
      }
      return [];
    }

    // Index surviving rows by key. A key can repeat (e.g. a list of equal
    // strings), so each key holds a queue matched in order.
    const pool = new Map();
    rows.forEach((row, position) => {
      row.position = position;
      const queue = pool.get(row.key);
      if (queue) queue.push(row);
      else pool.set(row.key, [row]);
    });

    const seen = keyOf ? new Set() : null;
    const next = items.map((item) => {
      const key = keyOf ? keyOf(item) : item;
      if (seen) {
        if (seen.has(key) && !warned) {
          warned = true;
          console.warn(`spidder: duplicate list key ${str(key)}; keys should be unique.`);
        }
        seen.add(key);
      }
      const reused = pool.get(key)?.shift();
      if (reused) {
        reused.item.set(item); // Equal items cost nothing (Object.is).
        return reused;
      }
      return { key, item, node: null, cleanups: null, position: -1 };
    });

    for (const queue of pool.values()) for (const row of queue) removeRow(row);

    // Each new row is built in a scope of its own, as `scope()` makes one,
    // without its closure and array: a list of thousands makes thousands.
    for (const row of next) {
      if (row.node) continue;
      const item = signal(row.item);
      const cleanups = [];
      const previous = OWNER;
      OWNER = cleanups;
      try {
        row.node = buildRow(item);
      } catch (error) {
        cleanUp(cleanups);
        throw error;
      } finally {
        OWNER = previous;
      }
      row.item = item;
      row.cleanups = cleanups;
    }

    // Fast path: first render. Build off-page, then insert once.
    if (rows.length === 0) {
      const batch = document.createDocumentFragment();
      for (const row of next) batch.appendChild(row.node);
      parent.insertBefore(batch, anchor);
      return next;
    }

    // Walk backwards, placing each row before its successor. Rows on the
    // longest already-ordered run are left where they are.
    const stays = longestIncreasing(next.map((row) => row.position));
    let successor = anchor;
    for (let i = next.length - 1; i >= 0; i--) {
      const row = next[i];
      if (!stays[i]) parent.insertBefore(row.node, successor);
      successor = row.node;
    }
    return next;
  };

  effect(() => {
    const items = toList(source());
    untrack(() => {
      rows = reconcile(items);
    });
  });

  return fragment;
}

/**
 * The folder the app is served from, without its last slash: "" at the
 * site's root, "/docs" for an app at `example.com/docs/`. `spidder build
 * --base /docs/` writes it into the page as
 * `<meta name="spidder-base" content="/docs/">`.
 */
let APP_BASE = null;

function appBase() {
  if (APP_BASE === null) {
    const meta = document.querySelector('meta[name="spidder-base"]');
    APP_BASE = (meta?.content ?? "").replace(/\/+$/, "");
  }
  return APP_BASE;
}

/**
 * An address in the app: a path starting with `/` gets the app's folder in
 * front, so `a(href="/people")` works wherever the app is served. Anything
 * else (another site, `//cdn...`, `#top`, a relative path) is left as it is.
 *
 * Except a `javascript:` address, which runs code when the link is followed:
 * if one comes from text a user typed or a server sent, following the link
 * runs the attacker's code in your app. It is left off instead (`None`, so
 * the attribute is removed), with an error in the console saying why.
 */
export function appUrl(value) {
  if (typeof value !== "string") return value;
  if (isScriptUrl(value)) {
    console.error(`spidder left out a javascript: address, which would run code when followed: ${value.slice(0, 80)}`);
    return null;
  }
  if (value.startsWith("/") && !value.startsWith("//")) {
    return appBase() + value;
  }
  return value;
}

/**
 * Whether the browser would treat `url` as a `javascript:` address. Browsers
 * ignore leading spaces and control characters, and tabs and line breaks
 * anywhere, so `" java\tscript:..."` is one too.
 */
function isScriptUrl(url) {
  return /^javascript:/i.test(String(url).replace(/[\t\n\r]/g, "").replace(/^[\u0000- ]+/, ""));
}

/**
 * The URL, as signals: the path within the app (`/users/42`, the folder
 * left off) and the query string as a dict of its first values. Created on
 * first use, with the listeners that keep them current: the back and
 * forward buttons, and clicks on the app's own links.
 */
let PATH = null;
let QUERY = null;
/** Whether the app shows pages by path: it has a `Router`, or a component
 * that reads the path. */
let PAGED = false;

function urlSignals() {
  if (!PATH) {
    PATH = signal(appPath());
    QUERY = signal(readQuery());
    startHistory();
    addEventListener("popstate", () => {
      readLocation();
      // Once the page is built, have the browser lay it out. It scrolls to
      // where this visit was next, and Firefox does so by the last layout:
      // from a short page, it couldn't go further down than that one went.
      queueMicrotask(() => document.documentElement.getBoundingClientRect());
    });
    document.addEventListener("click", followLink);
  }
  return PATH;
}

/** `path, query = location()`: the first name, `used` unless it is `_`. */
export function urlPath(used = true) {
  if (used) PAGED = true;
  return urlSignals();
}

/** `path, query = location()`: the second name. */
export function urlQuery() {
  urlSignals();
  return QUERY;
}

/**
 * The path within the app, or null when the URL is outside its folder. A
 * folder's `index.html` is the folder, as a static host serves it:
 * `/myapp/index.html` is `/`, and `/docs/index.html` is `/docs/`.
 */
function appPath() {
  const folder = appBase();
  let pathname = location.pathname;
  if (pathname.endsWith("/index.html")) pathname = pathname.slice(0, -"index.html".length);
  if (!folder) return pathname;
  if (pathname === folder) return "/";
  return pathname.startsWith(folder + "/") ? pathname.slice(folder.length) : null;
}

function readQuery() {
  const values = {};
  for (const [key, value] of new URLSearchParams(location.search)) {
    if (!(key in values)) values[key] = value;
  }
  return values;
}

/** Bring the signals up to date with the address bar. */
function readLocation() {
  PATH.set(appPath());
  const next = readQuery();
  // A dict that comes out equal changes nothing, as with a computed value.
  if (!eq(QUERY.get(), next)) QUERY.set(next);
}

/**
 * Where each visit was scrolled, for when the page loads anew: a reload, or
 * back from another site. The browser returns to where it was too, but before
 * the app has built the page, so the app does it after. Each visit the app
 * makes carries a key in `history.state`, and the positions are kept in
 * sessionStorage.
 *
 * Going back or forward in the page already loaded is the browser's: it
 * scrolls after `popstate`, and so after the page is built. The app must not.
 * It may be one part of a page whose other visits aren't its own, as in a
 * site made with React, and those positions it can't know.
 *
 * Only the latest MAX_SCROLLS are kept: browsers keep 50 entries of
 * history, so one further back can't be returned to, and an app that moves
 * between pages all day would otherwise keep a position for every visit.
 */
let SCROLLS = new Map();
let ENTRIES_MADE = 0;
const MAX_SCROLLS = 50;

function newEntry() {
  return `${Date.now().toString(36)}.${ENTRIES_MADE++}`;
}

function startHistory() {
  try {
    SCROLLS = new Map(JSON.parse(sessionStorage.getItem("spidder-scroll") ?? "[]"));
  } catch {
    SCROLLS = new Map();
  }
  const entry = history.state?.spidder;
  const position = SCROLLS.get(entry);
  if (!entry) history.replaceState({ ...history.state, spidder: newEntry() }, "");
  // Once the first page is built. A component that comes later, to a page
  // that has loaded, leaves it where the visitor has scrolled it since.
  else if (position && document.readyState !== "complete") queueMicrotask(() => scrollTo(...position));
  addEventListener("pagehide", () => {
    leaveEntry();
    try {
      sessionStorage.setItem("spidder-scroll", JSON.stringify([...SCROLLS]));
    } catch {
      // Storage full or blocked: positions are lost on reload, nothing else.
    }
  });
}

/** Remember where the current visit is scrolled to, before leaving it, if it is the app's. */
function leaveEntry() {
  const entry = history.state?.spidder;
  if (!entry) return;
  // Set anew, so the order is the order entries were last left in.
  SCROLLS.delete(entry);
  SCROLLS.set(entry, [scrollX, scrollY]);
  if (SCROLLS.size > MAX_SCROLLS) SCROLLS.delete(SCROLLS.keys().next().value);
}

/** Once the new page is built: to its `#section`, else to the top. */
function showTop(hash) {
  queueMicrotask(() => {
    let target = null;
    try {
      target = hash && document.getElementById(decodeURIComponent(hash.slice(1)));
    } catch {
      target = null;
    }
    if (target) target.scrollIntoView();
    else scrollTo(0, 0);
  });
}

/**
 * A click on a link to another page of this app changes the page in place,
 * without reloading it. Left alone, as a browser would treat them: links to
 * other sites or outside the app's folder, links opened in a new tab or
 * window (a modifier key, or `target`), downloads, links marked
 * `rel="external"`, and links to a `#section` of the page already shown. In
 * an app that doesn't show pages by path, so are links to another path: the
 * server has the page.
 */
function followLink(event) {
  if (event.defaultPrevented || event.button !== 0) return;
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  const link = event.target.closest?.("a[href]");
  if (!link || !(link instanceof HTMLAnchorElement)) return;
  if ((link.target && link.target !== "_self") || link.hasAttribute("download")) return;
  if (link.relList.contains("external")) return;
  const to = new URL(link.href);
  if (to.origin !== location.origin) return;
  if (!PAGED && to.pathname !== location.pathname) return;
  if (to.pathname === location.pathname && to.search === location.search && to.hash) return;
  const folder = appBase();
  if (folder && to.pathname !== folder && !to.pathname.startsWith(folder + "/")) return;
  event.preventDefault();
  goTo(to, false);
}

/**
 * `navigate("/users/42")`: show another page of the app. The address bar
 * changes and the back button returns, as with a link; with `replace`, the
 * visit takes the place of the current one instead, as for a search box
 * that updates `?q=` while typing. Without `scroll`, the page stays where it
 * is, as for a table that keeps its page number in the address. A path
 * starting with `/` is within the app's folder. A full URL to another site
 * is opened the ordinary way.
 *
 * A `javascript:` address is refused with an error: opening one would run
 * its code, and the address may have come from a user.
 */
export function navigate(to, replace = false, scroll = true) {
  const address = str(to);
  if (isScriptUrl(address)) {
    throw new Error(`navigate() refused a javascript: address, which would run code: ${address.slice(0, 80)}`);
  }
  const target = new URL(appUrl(address), location.href);
  if (target.origin !== location.origin) {
    location.assign(target.href);
    return;
  }
  goTo(target, replace, scroll);
}

function goTo(target, replace, scroll = true) {
  urlSignals();
  const next = target.pathname + target.search + target.hash;
  // A link to the page already shown: to its `#section`, or the top.
  if (next === location.pathname + location.search + location.hash) {
    if (scroll) showTop(target.hash);
    return;
  }
  if (replace) {
    history.replaceState(history.state, "", next);
    readLocation();
    return;
  }
  leaveEntry();
  history.pushState({ spidder: newEntry() }, "", next);
  readLocation();
  if (scroll) showTop(target.hash);
}

/**
 * The page for the URL's path, from a table of `[pattern, build]` rows.
 *
 * A pattern is `/users/<id>`: fixed parts, and params that match any one
 * part of the path. Where several patterns match, the most specific wins:
 * fixed text beats a param at the first place they differ, so
 * `/users/new` shows its own page rather than `/users/<id>` with `id`
 * "new". A trailing slash in the path is ignored. `build(p)` builds a page,
 * reading its params with `p("id")`; `notFound` (or null) is built when no
 * pattern matches.
 *
 * A page is built when its route starts to match and disposed when another
 * one does. Between two paths of the same route only the params change, so
 * the page stays and only the nodes that read them are written.
 *
 * A page that raises an error, while it is built or later, is taken away:
 * `failed` (or null, for nothing) is built in its place, and reads the
 * error's message as the param `message`, such as "ValueError: invalid
 * literal for int() with base 10: 'abc'". The next change of path builds
 * the page for it afresh. An error in an event handler is not the page's:
 * it is reported, and the page stays.
 */
/** The pages of a release split by page, by URL: the module once it has
 * loaded, or the promise of it while it loads. */
const PAGES = new Map();

/**
 * A page in a file of its own (`spidder build --split`): `build(module)`
 * builds it from the file at `url`, loaded the first time it shows, and
 * at once after that. Until it arrives the page shows nothing; if it
 * cannot load, that is reported as an error in the page.
 */
export function lazy(url, build) {
  const known = PAGES.get(url);
  if (known && !(known instanceof Promise)) return build(known);
  const anchor = document.createComment("");
  const fragment = document.createDocumentFragment();
  fragment.appendChild(anchor);
  const catcher = CATCHER;
  let gone = false;
  let nodes = [];
  let disposeBuilt = null;
  if (OWNER) {
    OWNER.push(() => {
      gone = true;
      if (disposeBuilt) disposeBuilt();
      for (const node of nodes) node.remove();
      anchor.remove();
    });
  }
  let loading = known;
  if (!loading) {
    loading = import(url).then((module) => (PAGES.set(url, module), module));
    PAGES.set(url, loading);
    // Not kept: going to the page again tries again.
    loading.catch(() => PAGES.delete(url));
  }
  loading.then(
    (module) => {
      if (gone || !anchor.parentNode) return;
      const previous = CATCHER;
      CATCHER = catcher;
      try {
        const [node, dispose] = scope(() => untrack(() => build(module)));
        disposeBuilt = dispose;
        nodes = node.nodeType === 11 ? [...node.childNodes] : [node];
        anchor.parentNode.insertBefore(node, anchor);
      } catch (error) {
        report(error);
        catcher?.(error);
      } finally {
        CATCHER = previous;
      }
    },
    (error) => {
      if (gone) return;
      report(error);
      catcher?.(error);
    },
  );
  return fragment;
}

export function router(routes, notFound, failed = null) {
  PAGED = true;
  const table = routes.map(([pattern, build]) => [
    pattern.split("/").filter(Boolean).map((part) => (part.startsWith("<") ? { param: part.slice(1, -1) } : part)),
    build,
  ]);
  const anchor = document.createComment("");
  const fragment = document.createDocumentFragment();
  fragment.appendChild(anchor);

  let shown; // the index of the route shown, -1 for not found, -2 for a failed page
  let params = {}; // one signal per param of the route shown
  const outer = CATCHER; // told if the page shown for a failure fails too
  let nodes = [];
  let disposePage = null;

  const clear = () => {
    if (disposePage) disposePage();
    for (const node of nodes) node.remove();
    nodes = [];
    disposePage = null;
  };
  if (OWNER) {
    OWNER.push(() => {
      clear();
      anchor.remove();
    });
  }

  // Build a page with its params, and place it. Errors in it go to `catcher`.
  const show = (build, values, catcher) => {
    params = {};
    for (const name in values) params[name] = signal(values[name]);
    const previous = CATCHER;
    CATCHER = catcher;
    let built;
    try {
      built = scope(() => build((name) => params[name].get()));
    } finally {
      CATCHER = previous;
    }
    const [node, dispose] = built;
    nodes = node.nodeType === 11 ? [...node.childNodes] : [node];
    disposePage = dispose;
    anchor.parentNode.insertBefore(node, anchor);
  };

  // The page shown has failed: once, after the effect that failed has
  // finished, take it away and show `failed` with the message.
  let page = 0; // which page is shown, so a late error from an old one is ignored
  const fail = (error) => {
    const which = page;
    queueMicrotask(() => {
      if (which !== page || shown === -2) return;
      page++;
      shown = -2;
      untrack(() => {
        clear();
        if (failed) show(failed, { message: errorMessage(error) }, outer);
      });
    });
  };

  effect(() => {
    const current = urlSignals().get();
    const [index, values] = current === null ? [-1, {}] : matchRoute(table, current);
    if (index === shown) {
      page++; // an error from the old params is no longer this page's
      for (const name in values) params[name].set(values[name]);
      return;
    }
    shown = index;
    page++;
    untrack(() => {
      clear();
      const build = index === -1 ? notFound : table[index][1];
      if (!build) return;
      try {
        show(build, values, fail);
      } catch (error) {
        // The component itself raised, not one of its live values.
        report(error);
        fail(error);
      }
    });
  });

  return fragment;
}

/** An error as Python prints its last line: `ValueError: invalid literal ...`. */
function errorMessage(error) {
  if (error instanceof Error) return error.message ? `${error.name}: ${error.message}` : error.name;
  return String(error);
}

/** The index of the route `path` shows, and its params; -1 if none. */
function matchRoute(table, path) {
  let parts;
  try {
    parts = path.split("/").filter(Boolean).map(decodeURIComponent);
  } catch {
    return [-1, {}]; // A malformed `%` escape is no page of the app.
  }
  let best = -1;
  let bestRank = "";
  let bestValues = {};
  table.forEach(([segments], index) => {
    if (segments.length !== parts.length) return;
    const values = {};
    let rank = "";
    for (let i = 0; i < segments.length; i++) {
      const segment = segments[i];
      if (typeof segment === "string") {
        if (segment !== parts[i]) return;
        rank += "1";
      } else {
        values[segment.param] = parts[i];
        rank += "0";
      }
    }
    if (best === -1 || rank > bestRank) {
      best = index;
      bestRank = rank;
      bestValues = values;
    }
  });
  return [best, bestValues];
}

/**
 * Put a component on the page.
 *
 * Builds `component(props)` inside its own scope and appends it to `target`.
 * Returns a function that unmounts it: every effect inside stops, and its
 * nodes are removed. Props are getters (`{ label: () => "Hi" }`), as the
 * compiler passes them; callbacks and `children` are plain functions.
 */
export function mount(component, target, props = {}) {
  const [node, dispose] = scope(() => untrack(() => component(props)));
  // A component can render a fragment (a conditional, a list); record its
  // nodes before appending empties it.
  const nodes = node.nodeType === 11 ? [...node.childNodes] : [node];
  target.appendChild(node);
  return () => {
    dispose();
    for (const child of nodes) child.remove();
  };
}

/**
 * Set an attribute the way Python values read: `None` and `False` remove it,
 * `True` sets it empty (as HTML boolean attributes expect), and anything else
 * is written as Python's `str()` would print it.
 *
 * `checked` and `value` are written as properties, which is what an input
 * shows once the user has touched it.
 *
 * Skips the write when the attribute already holds that value. An effect
 * re-runs whenever anything it reads changes: with 1,000 rows reading a
 * shared `selected` prop, all 1,000 re-run, and this keeps the DOM writes
 * to the two rows whose class actually changed.
 */
export function attr(el, name, value) {
  // A form control's live state is a property. Once the user has typed or
  // clicked, the browser ignores later changes to these attributes.
  if (name === "checked") {
    const next = truthy(value);
    if (el.checked !== next) el.checked = next;
    return;
  }
  // An option's value is not live state: it is set as an attribute, below.
  // As a property it would be skipped when it looks unchanged, and an option
  // with no value and no text yet reads "": value="" was lost (#233).
  if (name === "value" && el.tagName !== "OPTION") {
    const next = value === null || value === undefined ? "" : str(value);
    if (el.value !== next) el.value = next;
    return;
  }
  if (value === null || value === undefined || value === false) {
    if (el.hasAttribute(name)) el.removeAttribute(name);
    return;
  }
  const next = value === true ? "" : str(value);
  if (el.getAttribute(name) !== next) el.setAttribute(name, next);
}

/** Never on the page: `styleText` has the browser read each style on it. */
let styleProbe;

/**
 * Whether a style's text ends by itself. A browser keeps a `--gap` or a
 * `var()` as it was typed, so one with an open quote, bracket or comment
 * would take in the styles after it. One more is put after it, to see.
 */
function endsItself(name, text) {
  const { style } = document.createElement("i");
  style.cssText = `${name}: ${text}; --end: 1`;
  return style.getPropertyValue("--end") !== "";
}

/**
 * `style={"background_color": "red", "padding": 16}`: a dict as CSS text.
 * Anything else, such as text that is CSS already, is given back.
 *
 * A name can be CSS's, with `_` for `-`, or React's `backgroundColor`. A
 * number is pixels, unless the property takes a plain one, as `opacity` does.
 * `None`, `False` and `""` leave a style out.
 *
 * The browser reads each value alone, so one that came from a visitor can
 * give its own property a wrong value, and never set another: `"red; top: 0"`
 * is no colour, and is left out. `constant_style` in the compiler does the
 * same for a dict that never changes.
 */
export function styleText(value) {
  if (!isDict(value)) return value;
  const { style } = (styleProbe ??= document.createElement("i"));
  style.cssText = "";
  for (const [key, item] of dictEntries(value)) {
    if (item === null || item === undefined || typeof item === "boolean") continue;
    let name = str(key);
    if (!name.startsWith("--")) name = name.replace(/_/g, "-").replace(/[A-Z]/g, (letter) => "-" + letter.toLowerCase());
    let text = str(item).trim();
    const important = /\s*!\s*important$/i;
    const priority = important.test(text) ? "important" : "";
    text = text.replace(important, "");
    if (typeof item === "number" && !CSS.supports(name, text)) text += "px";
    if (/["'\\([{]|\/\*/.test(text) && !endsItself(name, text)) continue;
    if (text) style.setProperty(name, text, priority);
  }
  return style.cssText || null;
}

// --- Merging classes -------------------------------------------------------

/**
 * Python `merge_classes(ours, yours)`: a component's own Tailwind classes
 * with the caller's `className=` on top. Where one of yours sets what one of
 * ours sets (the same property, under the same variants such as `hover:`),
 * ours is dropped, so yours wins whatever order Tailwind wrote the CSS in.
 * A broader class also drops the narrower ones it covers: `p-4` drops
 * `px-3`, `size-10` drops `w-9`, `rounded-xl` drops `rounded-t-lg`.
 */
export function mergeClasses(ours, yours) {
  const theirs = String(yours ?? "").split(/\s+/).filter(Boolean);
  if (!theirs.length) return String(ours ?? "");
  const taken = new Set();
  for (const cls of theirs) {
    const [variants, group] = classGroup(cls);
    if (!group) continue;
    taken.add(variants + group);
    for (const narrower of CLASS_COVERS[group] ?? []) taken.add(variants + narrower);
  }
  const kept = String(ours ?? "").split(/\s+/).filter((cls) => {
    if (!cls) return false;
    const [variants, group] = classGroup(cls);
    if (!group) return true;
    if (taken.has(variants + group)) return false;
    // A class of yours for both themes replaces ours for dark too:
    // `bg-emerald-600` takes our `dark:bg-zinc-900` with our `bg-white`.
    const anyTheme = variants.replace(/(^|:)dark:/g, "$1");
    return anyTheme === variants || !taken.has(anyTheme + group);
  });
  return [...kept, ...theirs].join(" ");
}

// The settings a broader one includes.
const CLASS_COVERS = {
  p: ["px", "py", "pt", "pr", "pb", "pl", "ps", "pe"],
  px: ["pl", "pr", "ps", "pe"],
  py: ["pt", "pb"],
  m: ["mx", "my", "mt", "mr", "mb", "ml", "ms", "me"],
  mx: ["ml", "mr", "ms", "me"],
  my: ["mt", "mb"],
  size: ["w", "h"],
  inset: ["inset-x", "inset-y", "top", "right", "bottom", "left"],
  "inset-x": ["left", "right"],
  "inset-y": ["top", "bottom"],
  gap: ["gap-x", "gap-y"],
  rounded: ["rounded-t", "rounded-r", "rounded-b", "rounded-l", "rounded-tl", "rounded-tr", "rounded-br", "rounded-bl"],
  "border-w": ["border-x-w", "border-y-w", "border-t-w", "border-r-w", "border-b-w", "border-l-w"],
};

const SINGLE_CLASSES = {
  display: "block inline-block inline flex inline-flex grid inline-grid hidden contents table table-row table-cell flow-root",
  position: "static fixed absolute relative sticky",
  "text-transform": "uppercase lowercase capitalize normal-case",
  "font-style": "italic not-italic",
  "text-decoration": "underline overline line-through no-underline",
  visibility: "visible invisible collapse",
  "flex-direction": "flex-row flex-row-reverse flex-col flex-col-reverse",
  "flex-wrap": "flex-wrap flex-wrap-reverse flex-nowrap",
  "sr-only": "sr-only not-sr-only",
};
const SINGLE = new Map(
  Object.entries(SINGLE_CLASSES).flatMap(([group, names]) => names.split(" ").map((name) => [name, group])),
);

// Families whose classes set either a colour or something else.
const COLOURED = ["inset-shadow", "inset-ring", "from", "via", "to", "text", "bg", "border", "ring", "shadow", "outline", "divide", "fill", "stroke", "decoration", "accent", "caret", "placeholder"];
const HUES = "slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose";
const COLOUR = new RegExp(`^(inherit|current|transparent|black|white|(${HUES})-\\d+|accent(-[a-z]+)?)(/.+)?$|^\\[(#|rgb|hsl|oklch|oklab|color|var\\(--color)`);
const TEXT_SIZE = /^(xs|sm|base|lg|[2-9]?xl|\[\d.*(px|rem|em)\])(\/.+)?$/;
const FONT_WEIGHT = /^(thin|extralight|light|normal|medium|semibold|bold|extrabold|black|\[\d+\])$/;

/** `[variants, group]` for a class, e.g. `hover:bg-red-500` → `["hover:", "bg-color"]`. */
function classGroup(cls) {
  // Variants end at the last `:` outside brackets.
  let depth = 0;
  let cut = 0;
  for (let i = 0; i < cls.length; i++) {
    if (cls[i] === "[") depth++;
    else if (cls[i] === "]") depth--;
    else if (cls[i] === ":" && depth === 0) cut = i + 1;
  }
  const variants = cls.slice(0, cut);
  const utility = cls.slice(cut).replace(/^!|!$/g, "").replace(/^-/, "");
  if (!utility) return [variants, null];
  if (SINGLE.has(utility)) return [variants, SINGLE.get(utility)];
  for (const family of COLOURED) {
    if (utility !== family && !utility.startsWith(family + "-")) continue;
    const value = utility.slice(family.length + 1);
    if (COLOUR.test(value)) return [variants, `${family}-color`];
    if (family === "text") {
      if (TEXT_SIZE.test(value)) return [variants, "text-size"];
      if (/^(left|center|right|justify|start|end)$/.test(value)) return [variants, "text-align"];
      return [variants, `text-${value.split("-")[0]}`];
    }
    if (family === "bg") {
      if (/^(linear|radial|conic|none)|^\[.*gradient/.test(value)) return [variants, "bg-image"];
      if (/^(size|cover|contain|auto)/.test(value)) return [variants, "bg-size"];
      if (/^(fixed|local|scroll|clip|origin|repeat|no-repeat|center|top|bottom|left|right)/.test(value)) {
        return [variants, `bg-${value.split("-")[0]}`];
      }
      return [variants, "bg-color"];
    }
    if (family === "border" || family === "outline") {
      if (/^(solid|dashed|dotted|double|hidden|none)$/.test(value)) return [variants, `${family}-style`];
      if (family === "outline" && value.startsWith("offset")) return [variants, "outline-offset"];
      const side = family === "border" ? value.match(/^([xytrblse])(-|$)/) : null;
      return [variants, side ? `border-${side[1]}-w` : `${family}-w`];
    }
    if (family === "ring" || family === "inset-ring") {
      if (value === "inset") return [variants, "ring-inset"];
      if (value.startsWith("offset")) return [variants, `${family}-offset`];
      return [variants, `${family}-w`];
    }
    if (family === "shadow" || family === "inset-shadow") return [variants, `${family}-size`];
    return [variants, `${family}-${value.split("-")[0]}`];
  }
  if (utility.startsWith("font-")) {
    return [variants, FONT_WEIGHT.test(utility.slice(5)) ? "font-weight" : "font-family"];
  }
  // Everything else: the class without its value, so `w-9` and `w-full`
  // are both `w`, and `rounded-t-lg` is `rounded-t`. Values: a number, a
  // fraction, a size word, or `[...]`.
  const name = utility
    .replace(/-\[.*\]$/, "")
    .replace(/-(\d+(\.\d+)?|\d+\/\d+|px|full|screen|auto|fit|min|max|dvh|svh|lvh|none|xs|sm|md|lg|[2-9]?xl|base|prose)$/, "")
    .replace(/-(normal|tight|tighter|snug|relaxed|loose|wide|wider|widest|nowrap|pre|pre-line|pre-wrap|break-spaces|hidden|visible|scroll|clip|pointer|default|wait|text|move|not-allowed|in|out|in-out|linear|start|end|center|between|around|evenly|stretch|baseline)$/, "");
  return [variants, name];
}

// --- Focus and dialogs ---------------------------------------------------

/**
 * Show a `dialog(modal=True)` with `showModal()` once it is on the page: the
 * browser then keeps focus inside it, makes the rest of the page inert, and
 * closes it on Escape (firing `close`). When it leaves, focus goes back to
 * where it was.
 */
export function modal(el) {
  const previous = document.activeElement;
  queueMicrotask(() => {
    if (el.isConnected && !el.open) el.showModal();
  });
  // After it has left: while an open modal is on the page, everything else
  // is inert and cannot take focus.
  if (OWNER) OWNER.push(() => queueMicrotask(() => giveFocusBack(previous, el)));
}

/**
 * Focus an `autofocus` element once it is on the page (browsers only honour
 * the attribute while the page loads), and give focus back when it leaves.
 */
export function focusSoon(el) {
  const previous = document.activeElement;
  queueMicrotask(() => {
    if (el.isConnected) el.focus();
  });
  if (OWNER) OWNER.push(() => giveFocusBack(previous, el));
}

/** How many ids `uniqueId` has given, so the next is new. */
let LAST_ID = 0;

/**
 * `unique_id("field")` in a component body: an id no other element on the
 * page has, made once for each copy of the component: `field-sp1`, then
 * `field-sp2`. `sp` keeps it apart from ids written by hand.
 */
export function uniqueId(prefix = "") {
  LAST_ID += 1;
  return prefix ? `${prefix}-sp${LAST_ID}` : `sp${LAST_ID}`;
}

/**
 * `focus(id)` in a handler: move the keyboard focus to the element with that
 * id once the page shows what the handler changed, so it may be one the same
 * handler made appear. No element has the id: nothing happens.
 */
export function focus(id) {
  queueMicrotask(function focusNow() {
    // Updates the handler queued are still to run: wait for them. A flush
    // always finishes (`run` catches what an effect throws).
    if (flushing) return queueMicrotask(focusNow);
    document.getElementById(str(id))?.focus();
  });
}

function giveFocusBack(previous, el) {
  const active = document.activeElement;
  // Only if focus is still in what is leaving: never steal it from elsewhere.
  const lost = !active || active === document.body || el.contains(active);
  if (lost && previous && previous !== document.body && previous.isConnected) previous.focus();
}

const NAV_KEYS = new Set([
  "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End", "PageUp", "PageDown", " ", "Enter",
]);

/**
 * Keep navigation keys pressed on a custom widget from scrolling the page,
 * and Enter from going on to click what has the focus once the handler is
 * done: a menu that Enter closes gives the focus back to its button, which
 * would otherwise open it again.
 */
export function widgetKeys(event) {
  if (event.target === event.currentTarget && NAV_KEYS.has(event.key)) event.preventDefault();
}

// --- Lifetime -----------------------------------------------------------

/**
 * Run `fn` once the component being built is on the page. Mounting finishes
 * within the current task, so a microtask runs after it; if the component
 * has already left by then, `fn` does not run.
 */
export function onMount(fn) {
  const alive = lifetime();
  queueMicrotask(() => {
    if (alive()) untrack(fn);
  });
}

/**
 * `use=lambda el: draw_chart(el, points)`: give `element` to JavaScript
 * once it is on the page. `fn(element)` runs in an effect, so it runs
 * again when what it read changes (`points`). If it returns a function,
 * that is called before the next run and when the element leaves the page,
 * so a chart or a map can take itself down.
 */
export function use(element, fn) {
  let cleanup = null;
  const clean = () => {
    const done = cleanup;
    cleanup = null;
    if (typeof done === "function") untrack(done);
  };
  const owner = OWNER;
  const alive = lifetime(clean);
  queueMicrotask(() => {
    if (!alive()) return;
    // Made under the component, so it stops when the component leaves.
    const previous = OWNER;
    OWNER = owner;
    try {
      effect(() => {
        clean();
        cleanup = fn(element);
      });
    } finally {
      OWNER = previous;
    }
  });
}

/** Run `fn` when the component being built leaves the page. */
export function onCleanup(fn) {
  if (OWNER) OWNER.push(() => untrack(fn));
}

/**
 * Run `fn` every `seconds()` seconds while the component is on the page.
 * Starts when it is mounted and stops by itself when it leaves, so a timer
 * can never outlive its component.
 */
export function every(seconds, fn) {
  let id = null;
  const alive = lifetime(() => clearInterval(id));
  queueMicrotask(() => {
    if (alive()) id = setInterval(() => untrack(fn), untrack(seconds) * 1000);
  });
}

/** Run `fn` once, `seconds()` seconds after mounting, unless it left first. */
export function after(seconds, fn) {
  let id = null;
  const alive = lifetime(() => clearTimeout(id));
  queueMicrotask(() => {
    if (alive()) id = setTimeout(() => untrack(fn), untrack(seconds) * 1000);
  });
}

/**
 * The titles `page_title()` has set that are still on the page, oldest
 * first. The tab shows the newest: a page a Router shows names itself over
 * the layout around it. When the last leaves, the page's own title comes
 * back (see `pageOwnTitle`). A stack, not "put back the one before",
 * because a Router builds the new page before the old one leaves.
 */
const TITLES = [];
let TITLE_BEFORE = "";

/** `page_title(text)`: the tab's title while this component is on the page, following what `text` reads. */
export function pageTitle(text) {
  const entry = { text: "" };
  if (TITLES.length === 0) TITLE_BEFORE = pageOwnTitle();
  TITLES.push(entry);
  effect(() => {
    entry.text = str(text());
    showTitle();
  });
  lifetime(() => {
    TITLES.splice(TITLES.indexOf(entry), 1);
    showTitle();
  });
}

function showTitle() {
  const title = TITLES.length > 0 ? TITLES[TITLES.length - 1].text : TITLE_BEFORE;
  if (document.title !== title) document.title = title;
}

/**
 * The page's own title, which comes back when the last `page_title()` leaves:
 * its `<title>`, unless the build pre-rendered the page under the title a
 * `page_title()` gave it. Then `<meta name="spidder-title">` holds the
 * project's title, the one to put back.
 */
function pageOwnTitle() {
  const meta = document.querySelector('meta[name="spidder-title"]');
  return meta ? meta.content : document.title;
}

// --- Light and dark --------------------------------------------------------

/**
 * What the page shows, "light" or "dark", for `theme()`: `<html
 * data-theme>`, which the script the compiler writes in the page's head
 * sets before the page is drawn, from the visitor's choice, else the
 * `theme` setting. Made the first time it is read.
 */
let THEME = null;
/** What the visitor chose, for `theme_choice()`: `<html data-theme-choice>`, beside it. */
let THEME_CHOICE = null;
/** On a page without the head script, the last `set_theme()`, or `render(theme=)`'s. */
let CHOSEN = null;

function themeSignal() {
  if (!THEME) {
    THEME = new Signal(shownTheme());
    THEME_CHOICE = new Signal(chosenTheme());
    // The head script says when it shows the other one: the device changed
    // under "auto", or the app in another tab chose.
    addEventListener("spidder-theme", () => {
      THEME.set(shownTheme());
      THEME_CHOICE.set(chosenTheme());
    });
  }
  return THEME;
}

function shownTheme() {
  return document.documentElement.dataset.theme === "dark" ? "dark" : "light";
}

/** "light", "dark" or "auto": the visitor's choice, else the `theme` setting. */
function chosenTheme() {
  const choice = document.documentElement.dataset.themeChoice;
  return ["light", "dark", "auto"].includes(choice) ? choice : (CHOSEN ?? shownTheme());
}

/** `theme()`: "light" or "dark", whichever the page shows. What reads it follows it. */
export function theme() {
  return themeSignal().get();
}

/**
 * `theme_choice()`: "light", "dark" or "auto", what `set_theme()` last kept
 * for this app, else the `theme` setting. What reads it follows it.
 */
export function themeChoice() {
  themeSignal();
  return THEME_CHOICE.get();
}

/**
 * `set_theme(choice)`: show "light", "dark" or "auto" (the device's) now,
 * and on the visitor's next visit, which the head script reads before the
 * page is drawn.
 */
export function setTheme(choice) {
  if (choice !== "light" && choice !== "dark" && choice !== "auto") {
    throw pyError("ValueError", `set_theme() takes "light", "dark" or "auto", not ${repr(choice)}`);
  }
  if (typeof window.__spidderTheme === "function") {
    window.__spidderTheme(choice);
  } else {
    // A page without the head script: shown, not kept.
    const dark = choice === "dark" || (choice === "auto" && matchMedia("(prefers-color-scheme: dark)").matches);
    showTheme(dark ? "dark" : "light");
    CHOSEN = choice;
  }
  themeSignal().set(shownTheme());
  THEME_CHOICE.set(chosenTheme());
  return null;
}

/** Show `shown`, "light" or "dark", without keeping it: `render(theme=)` in a test. */
export function showTheme(shown) {
  const root = document.documentElement;
  root.dataset.theme = shown;
  root.style.colorScheme = shown;
  delete root.dataset.themeChoice;
  CHOSEN = shown;
  if (THEME) THEME.set(shown);
  if (THEME_CHOICE) THEME_CHOICE.set(shown);
}

/**
 * Whether the component being built is still on the page, as a function;
 * `stop` runs when it leaves.
 */
function lifetime(stop) {
  let alive = true;
  if (OWNER) {
    OWNER.push(() => {
      alive = false;
      if (stop) stop();
    });
  }
  return () => alive;
}

/**
 * `data, loading, error = fetch(url)`. Fetches `url()` and fills the three
 * signals: `data` with the parsed JSON (or text), `loading` while a request
 * is out, `error` with a message when one fails.
 *
 * `url()` is read inside an effect, so when what it reads changes, the old
 * request is cancelled and a new one made: no dependency list. A response
 * that arrives after a newer request was made is ignored, so a slow old
 * answer can never overwrite a fresh one. A URL of None fetches nothing,
 * and nor does one that raises a ValueError, `int("abc")` or an address
 * function's for an empty value: `error` holds what it says.
 * Leaving the page cancels the request. Returns a function that fetches the
 * current URL again (`reload`).
 */
export function fetchJson(url, data, loading, error, options) {
  let controller = null;
  let latest = 0; // which request may still write its answer
  let current = null;
  let refused = null; // what a ValueError in `url()` said

  const load = (target) => {
    const request = ++latest;
    if (controller) controller.abort();
    controller = null;
    if (refused !== null) error.set(refused);
    if (target === null || target === undefined) {
      loading.set(false);
      return;
    }
    controller = new AbortController();
    loading.set(true);
    error.set(null);
    // A streamed value starts again from empty.
    if (options && options.reading) data.set(options.empty);
    const init = requestInit(null, options, controller.signal);
    const attempt = () => fetch(target, init);
    (options && options.retrying ? options.retrying(attempt, options, init.signal) : attempt())
      .then((response) =>
        ((options && options.reading) || readResponse)(response, (sofar) => {
          if (request === latest) data.set(sofar);
        }),
      )
      .then((value) => {
        if (request !== latest) return;
        data.set(value);
        loading.set(false);
      })
      .catch((failure) => {
        if (request !== latest || failure.name === "AbortError") return;
        // A streamed answer may still be coming: nothing more of it is wanted.
        controller.abort();
        error.set(String(failure.message || failure));
        loading.set(false);
      });
  };

  effect(() => {
    current = refused = null;
    try {
      current = url();
    } catch (failure) {
      if (failure.name !== "ValueError") throw failure;
      refused = failure.message;
    }
    // Headers that read state (a sign-in token) are read here too, so a
    // change fetches again with the new ones.
    if (options && options.headers) options.headers();
    untrack(() => load(current));
  });
  lifetime(() => {
    latest++;
    if (controller) controller.abort();
  });
  return () => load(current);
}

/**
 * `create, creating, error = post(url)` (and put, patch, delete). Returns
 * the function that sends: calling it with an optional body sends `method`
 * to `url()`, read at that moment. A dict or list body is sent as JSON, a
 * string as text; a dict holding a picked file as multipart form data, and
 * a picked file on its own as its bytes (see `requestInit`).
 *
 * While a request is out, `pending` is True and further calls are ignored,
 * so a double-clicked Submit sends once. On success, `result` (if asked for)
 * holds the answer and `then(answer)` runs; on failure, `error` holds the
 * message and `then` does not run. Leaving the page cancels the request,
 * and so does `fn.cancel()` (`upload.cancel()` in Python): `pending` goes
 * back to False and `progress` to 0, with no error, and `then` does not run.
 * A URL that raises sends nothing: a ValueError is the `error`, as `fetch`'s is.
 *
 * With `stream=`, `options.reading` shows the answer in `result` as it
 * arrives (see `readPieces`), from `options.empty`; for a download it saves
 * the file.
 *
 * With a fifth name, `progress` goes from 0 to 100 as the body is sent, and
 * the compiler passes `xhrFetch` as `transport`: `fetch()` can't report
 * upload progress. Only apps that ask for progress ship it.
 */
export function send(method, url, pending, error, result, then, options, progress, transport) {
  let controller = null;
  // Which request is the current one: an answer that arrives after its
  // request was cancelled is ignored.
  let latest = 0;
  // Puts back what `optimistic=` set for the request still out, if it
  // does not succeed: it fails, is cancelled, or the component leaves.
  let undo = null;
  const alive = lifetime(() => {
    if (controller) controller.abort();
    if (undo) undo();
  });
  const fn = (body) => {
    if (!alive() || untrack(() => pending.get())) return;
    // Shown before the request goes; an error in it sends nothing.
    undo = options && options.recording ? options.recording(() => options.optimistic(body)) : null;
    const request = ++latest;
    controller = new AbortController();
    pending.set(true);
    error.set(null);
    if (progress) progress.set(0);
    // A streamed answer starts again from empty.
    if (result && options && "empty" in options) result.set(options.empty);
    const failed = (failure) => {
      // A streamed answer may still be coming: nothing more of it is wanted.
      controller.abort();
      controller = null;
      if (undo) undo();
      error.set(String(failure.message || failure));
      pending.set(false);
    };
    const init = requestInit({ method, body }, options, controller.signal);
    let address;
    try {
      address = untrack(url);
    } catch (failure) {
      failed(failure);
      if (failure.name !== "ValueError") throw failure;
      return;
    }
    const attempt = () => (transport ? transport(address, init, progress) : fetch(address, init));
    (options && options.retrying ? options.retrying(attempt, options, init.signal) : attempt())
      .then((response) =>
        ((options && options.reading) || readResponse)(response, (sofar) => {
          if (result && alive() && request === latest) result.set(sofar);
        }),
      )
      .then((value) => {
        if (!alive() || request !== latest) return;
        controller = null;
        undo = null;
        if (result) result.set(value);
        if (progress) progress.set(100);
        pending.set(false);
        if (then) untrack(() => then(value));
      })
      .catch((failure) => {
        if (alive() && request === latest && failure.name !== "AbortError") failed(failure);
      });
  };
  fn.cancel = () => {
    if (!controller) return;
    latest++;
    controller.abort();
    controller = null;
    if (undo) undo();
    if (progress) progress.set(0);
    pending.set(false);
  };
  return fn;
}

/**
 * `copy, copied, error = clipboard()`: the function that copies. `copied` is
 * True for two seconds after it worked, counted from the last copy. When the
 * browser refuses, `error` says so until a copy works. A browser gives the
 * clipboard only to an https:// page, or one on this machine.
 */
export function clipboard(copied, error) {
  let timer = null;
  // Only the last copy says how it went.
  let latest = 0;
  const alive = lifetime(() => clearTimeout(timer));
  return (text) => {
    if (!alive()) return;
    const mine = ++latest;
    const ended = (problem) => {
      if (!alive() || mine !== latest) return;
      clearTimeout(timer);
      error.set(problem);
      copied.set(!problem);
      if (!problem) timer = setTimeout(() => copied.set(false), 2000);
    };
    if (!navigator.clipboard) return ended("Copying needs an https:// page");
    navigator.clipboard.writeText(str(text)).then(
      () => ended(null),
      () => ended("The browser didn't allow copying"),
    );
  };
}

/**
 * What `save, saving, error = download(url)` does with the answer: saves it
 * as a file, and gives the file's name. That is `name`, or what the server
 * calls it in `Content-Disposition`, or the end of its address. An error
 * status saves nothing: it is an error as `fetch`'s is.
 */
export function saveResponse(response, name) {
  if (!response.ok) return readResponse(response);
  return response.blob().then((blob) => {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = name ||= sentName(response);
    link.click();
    // Not at once: the browser may still be reading it.
    setTimeout(() => URL.revokeObjectURL(link.href), 60000);
    return name;
  });
}

/** `stream="text"`: the answer as text that grows (see `readPieces`). */
export function streamText(response, show) {
  let text = "";
  const add = (piece) => {
    text += piece;
    return true;
  };
  return readPieces(response, show, add, () => text);
}

/**
 * `stream="jsonl"`: the answer as a list that grows, one item for each line,
 * which is JSON of its own (see `readPieces`). A line that isn't stops the
 * reading: it is the error, by its number, and the items before it stay.
 */
export function streamJsonl(response, show) {
  const items = [];
  let rest = "";
  let number = 0;
  const add = (piece, done) => {
    const lines = (rest + piece).split("\n");
    // The last line may still be on its way; at the end, it needs no break.
    rest = done ? "" : lines.pop();
    const before = items.length;
    for (const line of lines) {
      number++;
      if (!line.trim()) continue;
      try {
        items.push(JSON.parse(line));
      } catch {
        throw new Error(`Line ${number} of the answer is not JSON`);
      }
    }
    return items.length > before;
  };
  // A new list each time: a list that is the same one is not a change.
  return readPieces(response, show, add, () => [...items]);
}

/** Runs what shows a streamed answer when the page is next drawn. */
let NEXT_FRAME = (write) => requestAnimationFrame(write);

/** In a test each piece shows as it comes: its page may draw no frames. */
export function showAtOnce() {
  NEXT_FRAME = (write) => {
    write();
    return 0;
  };
}

/**
 * Read an answer as it arrives, and `show` what has come of it, once a frame
 * at most, however many pieces come between two. `add(piece, done)` takes
 * the text of each, and says whether there is something new; `sofar()` is
 * the value it makes. Gives the whole value. If the connection drops
 * part-way or `add` fails, what had come is shown and it fails; if the
 * request is cancelled, what is shown stays. An error status fails as
 * `fetch`'s does, with nothing shown.
 */
function readPieces(response, show, add, sofar) {
  if (!response.ok || !response.body) return readResponse(response).then(sofar);
  const reader = response.body.getReader();
  // It keeps the first bytes of a letter split between two pieces.
  const decoder = new TextDecoder();
  let frame = 0;
  const write = () => {
    frame = 0;
    show(sofar());
  };
  const lost = (failure) => {
    // Each browser has its own words for this, and none says much.
    throw failure.name === "AbortError" ? failure : new Error("The connection was lost before the end of the answer");
  };
  const read = async () => {
    try {
      for (;;) {
        const { done, value } = await reader.read().catch(lost);
        const news = add(decoder.decode(value, { stream: !done }), done);
        if (done) return sofar();
        // A page in the background draws no frames.
        if (news && document.hidden) show(sofar());
        else if (news) frame ||= NEXT_FRAME(write);
      }
    } catch (failure) {
      if (failure.name !== "AbortError") show(sofar());
      throw failure;
    } finally {
      cancelAnimationFrame(frame);
    }
  };
  return read();
}

/** What the server calls the file it sent: `filename*=UTF-8''...` can hold any letter, so it goes first. */
function sentName(response) {
  const said = response.headers.get("content-disposition") || "";
  const [, any] = /filename\*=utf-8''([^;]+)/i.exec(said) || [];
  const [, quoted, plain] = /filename=(?:"([^"]+)"|([^;\s]+))/i.exec(said) || [];
  const end = new URL(response.url || "/", location.href).pathname.split("/").pop();
  try {
    return decodeURIComponent(any || "") || quoted || plain || decodeURIComponent(end) || "download";
  } catch {
    return quoted || plain || "download";
  }
}

/**
 * Run `fn`, a sending function's `optimistic=`, and return a function that
 * puts back each value it set. Each goes back only while it still holds
 * what `fn` gave it, so a newer change, such as a reload's answer, stays.
 * `fn` sets values with setters, which call `Signal.set`: it is watched for
 * as long as `fn` runs, and effects run later, so only what `fn` itself
 * sets is recorded. If `fn` raises, what it set goes back at once.
 */
export function recordSets(fn) {
  const before = new Map();
  const set = Signal.prototype.set;
  Signal.prototype.set = function (next) {
    if (!before.has(this)) before.set(this, this.value);
    set.call(this, next);
  };
  const putBack = (after) => {
    for (const [signal, value] of before) {
      if (!after || Object.is(signal.value, after.get(signal))) signal.set(value);
    }
  };
  try {
    untrack(fn);
  } catch (failure) {
    Signal.prototype.set = set;
    putBack(null);
    throw failure;
  } finally {
    Signal.prototype.set = set;
  }
  const after = new Map([...before.keys()].map((signal) => [signal, signal.value]));
  // Once: a request that fails as its component leaves puts back once.
  let done = false;
  return () => {
    if (!done) putBack(after);
    done = true;
  };
}

/**
 * The options for `fetch()`: the method and body to send, if any, plus the
 * `headers` and `credentials` a component asked for.
 */
function requestInit(sending, options, signal) {
  const init = { signal, headers: {} };
  if (options && options.headers) Object.assign(init.headers, untrack(options.headers) || {});
  if (options && options.credentials) init.credentials = options.credentials;
  if (sending) {
    init.method = sending.method;
    const body = sending.body;
    if (body !== undefined && body !== null) {
      const named = Object.keys(init.headers).some((key) => key.toLowerCase() === "content-type");
      if (!(FILE_BODY && FILE_BODY(body, init, named))) {
        const text = typeof body === "string";
        init.body = text ? body : JSON.stringify(body, sendable);
        if (!named) init.headers["Content-Type"] = text ? "text/plain; charset=utf-8" : "application/json";
      }
    }
  }
  return init;
}

/**
 * `retries=`: make the request with `attempt()`, and again, up to
 * `options.retries()` more times, when the network fails or the server
 * answers 408, 429, 500, 502, 503 or 504, which say to try later. It waits
 * 0.5 seconds, then 1, 2, 4..., or what a `Retry-After` header in seconds
 * asks, up to 30. Any other answer, an error status included, is the
 * answer. `signal` aborting stops it, waiting or not.
 */
export function retrying(attempt, options, signal) {
  const times = Math.max(0, Math.floor(Number(untrack(options.retries)) || 0));
  const again = (tried, response) => {
    const asked = response && response.headers.get("retry-after");
    const seconds = asked && /^\d+$/.test(asked.trim()) ? Math.min(Number(asked), 30) : 0.5 * 2 ** tried;
    return new Promise((resolve, reject) => {
      const stop = () => {
        clearTimeout(id);
        reject(new DOMException("Aborted", "AbortError"));
      };
      const id = setTimeout(() => {
        signal.removeEventListener("abort", stop);
        resolve();
      }, seconds * 1000);
      if (signal.aborted) stop();
      else signal.addEventListener("abort", stop, { once: true });
    }).then(() => go(tried + 1));
  };
  const go = (tried) =>
    attempt().then(
      (response) => (tried < times && RETRY_STATUSES.includes(response.status) ? again(tried, response) : response),
      (failure) => {
        if (tried >= times || failure.name === "AbortError") throw failure;
        return again(tried, null);
      },
    );
  return go(0);
}

/** The statuses that say to try again later. */
const RETRY_STATUSES = [408, 429, 500, 502, 503, 504];

/**
 * How a body holding picked files is sent, once one has been picked: set by
 * `files()`. A body can hold a file only after a pick, so an app with no
 * file input never ships this.
 */
let FILE_BODY = null;

/**
 * Put a body that holds files in `init`, if it does: a picked file on its
 * own as its bytes, as a storage service's upload URL expects; a dict
 * holding one as multipart form data, whose Content-Type the browser
 * writes, with its boundary. False for any other body.
 */
function fileBody(body, init, named) {
  if (body[FILE]) {
    init.body = body[FILE];
    if (!named) init.headers["Content-Type"] = body[FILE].type || "application/octet-stream";
    return true;
  }
  if (!isDict(body) || !Object.values(body).some(holdsFile)) return false;
  init.body = formData(body);
  return true;
}

/** Whether a dict's value is a picked file, or a list holding one. */
function holdsFile(value) {
  return Array.isArray(value) ? value.some(holdsFile) : Boolean(value && value[FILE]);
}

/**
 * A dict holding files, as multipart form data: what FastAPI's `UploadFile`,
 * Django's `request.FILES` and Flask's `request.files` read. A file goes as
 * itself, with its name; a list, as its key once per item; any other value
 * as text, written as Python's `str()` writes it (`True`, `3.5`, `None`).
 */
function formData(body) {
  const data = new FormData();
  const add = (key, value) => {
    if (value && value[FILE]) data.append(key, value[FILE], value.name);
    else data.append(key, str(value));
  };
  for (const [key, value] of Object.entries(body)) {
    if (Array.isArray(value)) value.forEach((item) => add(key, item));
    else add(key, value);
  }
  return data;
}

/**
 * `fetch(url, init)` over XMLHttpRequest, which, unlike `fetch`, reports how
 * much of the body has gone: `progress` goes from 0 to 100 as it is sent.
 * Gives a Response, so the answer is read as `fetch`'s is, and stops when
 * `init.signal` aborts, as `fetch` does.
 */
export function xhrFetch(url, init, progress) {
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest();
    request.open(init.method || "GET", url);
    for (const [key, value] of Object.entries(init.headers)) request.setRequestHeader(key, value);
    if (init.credentials === "include") request.withCredentials = true;
    request.upload.onprogress = (event) => {
      if (event.lengthComputable) progress.set(Math.floor((event.loaded / event.total) * 100));
    };
    request.onload = () => {
      const headers = new Headers();
      const type = request.getResponseHeader("content-type");
      if (type) headers.set("content-type", type);
      // A Response can't carry a 1xx, 204 or 304 status with a body.
      const empty = [204, 205, 304].includes(request.status);
      resolve(new Response(empty ? null : request.responseText, { status: request.status, statusText: request.statusText, headers }));
    };
    request.onerror = () => reject(new TypeError("Failed to send"));
    init.signal.addEventListener("abort", () => {
      request.abort();
      reject(new DOMException("Aborted", "AbortError"));
    });
    request.send(init.body ?? null);
  });
}

/**
 * A response's answer: parsed JSON, or text, or None for an empty answer
 * (such as 204 No Content). An HTTP error status becomes an Error whose
 * message starts with the status, "404 Not Found", so `error.startswith("404")`
 * tells them apart, and goes on with what the server said, when it said
 * something short a person can read: "413 Content Too Large: Pictures can
 * be up to 5 MB." (see `serverMessage`).
 */
function readResponse(response) {
  const type = response.headers.get("content-type") || "";
  if (!response.ok) {
    const status = `${response.status} ${response.statusText}`.trim();
    return response.text().then(
      (text) => {
        const said = serverMessage(text, type);
        // Many servers only say the status again: {"detail": "Not Found"}.
        const again = [response.statusText, status].some((words) => words && said.toLowerCase() === words.toLowerCase());
        throw new Error(said && !again ? `${status}: ${said}` : status);
      },
      () => {
        throw new Error(status);
      },
    );
  }
  return response.text().then((text) => {
    if (text === "") return null;
    return type.includes("json") ? JSON.parse(text) : text;
  });
}

/** The longest message from a server that an error keeps; past it, the answer is likely a page, not a sentence. */
const SERVER_MESSAGE_LIMIT = 300;

/**
 * What a server said in a failed answer, or "" when it said nothing an app
 * could show: in JSON, a string `detail` (FastAPI's HTTPException), the
 * first item of a `detail` list (FastAPI's validation errors, see `invalid`),
 * or a string `message` or `error`; in plain text, the text itself. HTML
 * error pages, and messages longer than SERVER_MESSAGE_LIMIT, are left out.
 */
function serverMessage(text, type) {
  let said = "";
  if (type.includes("json")) {
    let body;
    try {
      body = JSON.parse(text);
    } catch {
      return "";
    }
    if (typeof body === "string") said = body;
    else if (body && typeof body === "object" && !Array.isArray(body)) {
      const detail = body.detail;
      if (typeof detail === "string") said = detail;
      else if (Array.isArray(detail) && detail[0] && typeof detail[0].msg === "string") said = invalid(detail[0]);
      else if (typeof body.message === "string") said = body.message;
      else if (typeof body.error === "string") said = body.error;
    }
  } else if (type.startsWith("text/plain")) {
    said = text;
  }
  said = said.trim();
  return said.length <= SERVER_MESSAGE_LIMIT ? said : "";
}

/**
 * One of FastAPI's validation errors, with what it is about: "email: Field
 * required", since "Field required" alone says little. `loc` is where the
 * value was, `["body", "lines", 0, "price"]`: the first says which part of
 * the request, which a person can't use.
 */
function invalid({ loc, msg }) {
  const [part, ...rest] = Array.isArray(loc) ? loc : [];
  const name = ["path", "query", "header", "cookie", "body"].includes(part) ? rest : [];
  // A number alone is a place in the text of a body that isn't JSON.
  return name.some((one) => typeof one === "string") ? `${name.join(".")}: ${msg}` : msg;
}

/**
 * The value an event gives a handler that takes a parameter: the key for a
 * key event; `checked` for a checkbox or radio; a number (or `None` when
 * empty) for a number or range input; otherwise the text typed or picked
 * (a file input's is `files()`). The event object itself never reaches
 * Python code.
 */
export function value(event) {
  if (event.type === "keydown" || event.type === "keyup") return event.key;
  const el = event.target;
  if (el.type === "checkbox" || el.type === "radio") return el.checked;
  if (el.type === "number" || el.type === "range") return el.value === "" ? null : Number(el.value);
  return el.value;
}

/**
 * What an `on_scroll` handler gets: how far down the element is scrolled,
 * in pixels (its `scrollTop`). A list that shows only the rows in view, say,
 * works out which those are from it.
 */
export function scrolled(event) {
  return event.currentTarget.scrollTop;
}

/**
 * An `@js` function, callable as Python calls it: a JavaScript class is
 * made with `new`, as calling a class makes an object in Python (Chart.js's
 * `Chart`, say). Anything else is itself, so a call costs nothing more.
 */
export function jsFunction(f) {
  if (typeof f === "function" && /^class\b/.test(Function.prototype.toString.call(f))) {
    return (...args) => new f(...args);
  }
  return f;
}

/**
 * Pause or play a video or an audio, as `paused=` says. A browser may refuse
 * to start one with sound before someone has clicked on the page: it stays
 * paused, and the element hears `error`, with what happened, and `pause`, so
 * state that follows `on_pause` turns back. Pausing while it was starting is
 * no error.
 */
export function mediaPaused(el, paused) {
  if (truthy(paused) === el.paused) return;
  if (truthy(paused)) {
    el.pause();
    return;
  }
  const started = el.play();
  if (!started) return;
  started.catch((reason) => {
    if (reason.name !== "NotAllowedError") return;
    console.warn(`spidder: the browser wouldn't start this ${el.tagName.toLowerCase()} before someone clicks on the page: start it from a button, or mute it`);
    el.dispatchEvent(new CustomEvent("error", { detail: { blocked: true } }));
    el.dispatchEvent(new Event("pause"));
  });
}

/**
 * Seek a video or an audio to `seconds`, as `current_time=` says. A time
 * within a quarter of a second of where it is changes nothing: state that
 * follows `on_timeupdate` is always a little behind, and seeking to it
 * would stutter.
 */
export function mediaSeek(el, seconds) {
  if (seconds === null || seconds === undefined || Number.isNaN(Number(seconds))) return;
  if (Math.abs(el.currentTime - seconds) > 0.25) el.currentTime = seconds;
}

/** Set a video's or an audio's volume, as `volume=` says: from 0 to 1, a value outside kept within. */
export function mediaVolume(el, volume) {
  el.volume = Math.min(1, Math.max(0, Number(volume)));
}

/**
 * Set a video's or an audio's speed, as `playback_rate=` says, 1 being as
 * recorded. Loading a new source resets the speed to the default, so both
 * are set.
 */
export function mediaSpeed(el, rate) {
  el.defaultPlaybackRate = rate;
  el.playbackRate = rate;
}

/**
 * What a video's or an audio's event gives, in seconds where it is a time:
 * where it is (`timeupdate`, `seeking`, `seeked`), how long it is
 * (`durationchange`, `loadedmetadata`: `None` while unknown, `inf` for a
 * live stream), its volume from 0 to 1 (`volumechange`), its speed
 * (`ratechange`), and how far it has loaded from where it is (`progress`).
 */
export function media(event) {
  const el = event.currentTarget;
  switch (event.type) {
    case "durationchange":
    case "loadedmetadata":
      return Number.isNaN(el.duration) ? null : el.duration;
    case "volumechange":
      return el.volume;
    case "ratechange":
      return el.playbackRate;
    case "progress":
      return loadedTo(el);
    default:
      return el.currentTime;
  }
}

/**
 * The end of what has loaded around where a video or an audio is, in
 * seconds: the stretch it would play without waiting. 0 if nothing has.
 */
function loadedTo(el) {
  const ranges = el.buffered;
  for (let i = 0; i < ranges.length; i++) {
    if (ranges.start(i) <= el.currentTime + 0.5 && el.currentTime <= ranges.end(i)) return ranges.end(i);
  }
  return ranges.length ? ranges.end(ranges.length - 1) : 0;
}

/**
 * Whether an error heard on a video or an audio means it can't play: its own
 * (`src=`), or its last `source`'s. The browser tries each source in turn,
 * so one that fails while another is left is no error to the app.
 */
export function mediaFailed(event) {
  const el = event.target;
  if (el === event.currentTarget) return true;
  if (el.tagName !== "SOURCE") return false;
  const sources = event.currentTarget.querySelectorAll(":scope > source");
  return sources[sources.length - 1] === el;
}

/** What went wrong, in a sentence, for a video's or an audio's `on_error`. */
export function mediaError(event) {
  const el = event.currentTarget;
  const what = el.tagName === "VIDEO" ? "video" : "audio";
  // A play the browser refused (see `mediaPaused`).
  if (event.detail && event.detail.blocked) {
    return `The browser wouldn't start the ${what} before someone clicked on the page: start it from a button, or mute it.`;
  }
  // A source that failed sets no code on the element: its file or type was
  // refused, as the fourth code says.
  const code = event.target === el && el.error ? el.error.code : 4;
  switch (code) {
    case 1:
      return `Loading the ${what} was stopped.`;
    case 2:
      return `The ${what} stopped loading: the network failed.`;
    case 3:
      return `The ${what}'s file is damaged or can't be decoded.`;
    default:
      return `The ${what} can't be played: its file wasn't found, or its format isn't supported.`;
  }
}

/** What a loaded image's `on_load` gives: its own size, before any styling. */
export function imageSize(event) {
  return { width: event.currentTarget.naturalWidth, height: event.currentTarget.naturalHeight };
}

/**
 * Where a picked file's contents are kept in its dict: under a symbol, so
 * Python code sees only `name`, `size` and `type`, and `str()`, `len()`,
 * `keys()` and JSON leave it out, while `{**file}` keeps it.
 */
const FILE = Symbol("file");

/**
 * What a file input's `on_change` gives: the files picked, each as Python
 * code sees it, `{"name", "size", "type"}`. From now on, a body holding one
 * can be sent (`fileBody`).
 */
export function files(event) {
  return picked(event.target.files);
}

/** What `on_drop` gives: the files dropped, as `files()` gives them. */
export function dropped(event) {
  return picked(event.dataTransfer ? event.dataTransfer.files : []);
}

function picked(list) {
  FILE_BODY = fileBody;
  return [...list].map((file) => ({ name: file.name, size: file.size, type: file.type, [FILE]: file }));
}

/** How many drop zones are on the page (see `dropZone`). */
let DROP_ZONES = 0;

/**
 * Make an element with `on_drop` a place files can be dropped: a browser
 * only lets a drop happen where `dragenter` and `dragover` are cancelled,
 * and would otherwise open the file in place of the app. While any zone is
 * on the page, files dropped beside it are refused rather than opened, so a
 * near miss doesn't throw the app away.
 */
export function dropZone(element) {
  const allow = (event) => {
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = "copy";
  };
  element.addEventListener("dragenter", allow);
  element.addEventListener("dragover", allow);
  element.addEventListener("drop", () => { element.dragDepth = 0; });
  if (DROP_ZONES++ === 0) {
    window.addEventListener("dragover", refuseDrop);
    window.addEventListener("drop", refuseDrop);
  }
  if (OWNER) OWNER.push(() => {
    if (--DROP_ZONES === 0) {
      window.removeEventListener("dragover", refuseDrop);
      window.removeEventListener("drop", refuseDrop);
    }
  });
}

/** Files dragged anywhere but a drop zone (which cancels first) do nothing. */
function refuseDrop(event) {
  if (event.defaultPrevented || !event.dataTransfer || ![...event.dataTransfer.types].includes("Files")) return;
  event.preventDefault();
  event.dataTransfer.dropEffect = "none";
}

/**
 * Whether a `dragenter` or `dragleave` crosses the element's edge. Both
 * also fire as a drag moves between the element's own children, which
 * would switch a highlight off while the drag is still inside; counting
 * them leaves only the first enter and the last leave.
 */
export function dragEdge(event) {
  const element = event.currentTarget;
  const depth = Math.max(0, (element.dragDepth || 0) + (event.type === "dragenter" ? 1 : -1));
  element.dragDepth = depth;
  return event.type === "dragenter" ? depth === 1 : depth === 0;
}

/**
 * `preview(file)`: an address an `img` can show the picked file from, or
 * None for None. Each place that shows one keeps one address: it is kept
 * while the file stays the same, and freed when the file changes or the
 * place leaves the page, so a long session doesn't hold every image ever
 * picked.
 */
export function preview(file) {
  const node = CURRENT;
  const blob = file ? file[FILE] : null;
  if (file && !blob) throw new TypeError("preview() takes a picked file, from a file input's on_change");
  if (!node) return blob ? URL.createObjectURL(blob) : null;
  if (!node.preview) {
    node.preview = { blob: null, url: null };
    const slot = node.preview;
    if (OWNER) OWNER.push(() => slot.url && URL.revokeObjectURL(slot.url));
  }
  const slot = node.preview;
  if (slot.blob !== blob) {
    if (slot.url) URL.revokeObjectURL(slot.url);
    slot.blob = blob;
    slot.url = blob ? URL.createObjectURL(blob) : null;
  }
  return slot.url;
}

/**
 * `text, reading, error = read_text(file)`: read the picked file `file()`
 * as text, into `data`, with `loading` True while it reads and `error` a
 * message if it cannot be read. `file()` is read in an effect, so picking
 * another file reads that one, and an answer for a file no longer picked
 * is dropped. The text is None while a file is read, when it cannot be,
 * and for a file of None. The bytes are decoded as Python
 * does, with `encoding`: text that is not valid in it is an error, and
 * `utf-8` keeps a byte-order mark, which `utf-8-sig` drops.
 */
export function readText(file, data, loading, error, encoding) {
  let latest = 0;
  const label = encoding.toLowerCase().replace(/_/g, "-");
  const sig = label === "utf-8-sig" || label === "utf8-sig";
  effect(() => {
    const picked = file();
    const request = ++latest;
    untrack(() => {
      const blob = picked ? picked[FILE] : null;
      if (picked && !blob) throw new TypeError("read_text() takes a picked file, from a file input's on_change or an on_drop");
      error.set(null);
      if (!blob) {
        data.set(null);
        loading.set(false);
        return;
      }
      // The text is the picked file's, or None: never an earlier file's.
      data.set(null);
      loading.set(true);
      blob.arrayBuffer().then(
        (bytes) => {
          if (request !== latest) return;
          let text;
          try {
            const name = sig ? "utf-8" : TEXT_ENCODINGS[label] || label;
            // Python's utf-8 keeps a byte-order mark; utf-16 drops it.
            const decoder = new TextDecoder(name, { fatal: true, ignoreBOM: !sig && name === "utf-8" });
            text = decoder.decode(bytes);
          } catch (failure) {
            error.set(failure instanceof RangeError ? `unknown encoding: ${encoding}` : `${picked.name} is not ${encoding} text`);
            loading.set(false);
            return;
          }
          data.set(text);
          loading.set(false);
        },
        (failure) => {
          if (request !== latest) return;
          error.set(String(failure.message || failure));
          loading.set(false);
        },
      );
    });
  });
  lifetime(() => latest++);
}

/** Python's names for encodings the browser names otherwise. */
const TEXT_ENCODINGS = { "latin-1": "latin1", "latin": "latin1", "utf8": "utf-8", "utf-16-le": "utf-16le", "utf-16-be": "utf-16be" };

/**
 * Mark the positions forming a longest strictly increasing subsequence of
 * `values`, ignoring negative entries (new rows). O(n log n).
 */
function longestIncreasing(values) {
  const tails = []; // tails[k]: position ending the best run of length k+1
  const previous = new Int32Array(values.length).fill(-1);
  for (let i = 0; i < values.length; i++) {
    const value = values[i];
    if (value < 0) continue;
    let low = 0;
    let high = tails.length;
    while (low < high) {
      const mid = (low + high) >> 1;
      if (values[tails[mid]] < value) low = mid + 1;
      else high = mid;
    }
    if (low > 0) previous[i] = tails[low - 1];
    tails[low] = i;
  }
  const marks = new Uint8Array(values.length);
  for (let k = tails.length ? tails[tails.length - 1] : -1; k >= 0; k = previous[k]) {
    marks[k] = 1;
  }
  return marks;
}

// --- Python semantics ---------------------------------------------------

/**
 * On the prototype of each object spidder makes that is not a dict: "set",
 * "record" or "iterator". A dict is checked often, so one lookup tells.
 */
const NOT_DICT = Symbol("not a dict");

const isDict = (value) =>
  value !== null && typeof value === "object" && !Array.isArray(value) && value[NOT_DICT] === undefined;

/** A generator, or what `iter()` gives: walked once, item by item. */
const isIterator = (value) => value != null && value[NOT_DICT] === "iterator";

/** Mark a compiled generator function: what it makes is an iterator, never a dict. */
export function generating(fn) {
  fn.prototype[NOT_DICT] = "iterator";
  return fn;
}

// --- @dataclass records -------------------------------------------------------
//
// A `@dataclass` compiles to a class from `record`, which knows its fields.
// An instance prints as Python's (`Todo(id=1, text='milk')`), equals another
// of its class with equal fields, is always true, cannot go in a set, and
// is never changed in place: `replace` makes a new one.
//
// A record of the standard library, such as a `datetime.date`, may have
// hooks beside its fields, which the functions below call where Python
// would call its methods: `text` for `str()` and `repr()`, `bool`, `eq`,
// `compare`, `hash`, `operate` for `+ - * / // %` and `-x`, `format` for
// a format spec, and `methods`, by name.

const RECORD = Symbol("record");
const isRecord = (value) => value !== null && typeof value === "object" && value[RECORD] !== undefined;

/** The class for `@dataclass class name`: its `fields`, and `defaults()` for those that have one. */
export function record(name, fields, defaults) {
  const made = { [name]: class {} }[name];
  made.prototype[RECORD] = { fields, defaults };
  made.prototype[NOT_DICT] = "record";
  return made;
}

/** `Todo(...)`: an instance from `values`, its fields by name, checked as Python's `__init__` checks them. */
export function make(cls, values) {
  const { fields, defaults } = cls.prototype[RECORD];
  const given = defaults ? defaults() : {};
  for (const key of Object.keys(values)) {
    if (!fields.includes(key)) {
      throw pyError("TypeError", `${cls.name}.__init__() got an unexpected keyword argument '${key}'`);
    }
    given[key] = values[key];
  }
  const instance = new cls();
  for (const field of fields) {
    if (!Object.hasOwn(given, field)) {
      throw pyError("TypeError", `${cls.name}.__init__() missing 1 required positional argument: '${field}'`);
    }
    instance[field] = given[field];
  }
  if (cls.prototype[RECORD].post) instance.__post_init__(); // class hook
  return instance;
}

/** `value.name`: a field of a record; Python's AttributeError for anything else. */
export function pyAttr(value, name) {
  if (isRecord(value) && value[RECORD].fields.includes(name)) return value[name];
  if (value instanceof PyDeque && name === "maxlen") return value.maxlen; // hook for pyColDeque
  if (isRecord(value) && value[RECORD].object && name in value && !(name in Object.prototype)) return attrOf(value, name); // class hook
  if (typeof value === "function" && name === "__name__") return value.name; // class hook
  throw pyError("AttributeError", `'${typeOf(value)}' object has no attribute '${name}'`);
}

/** `dataclasses.replace(record, **changes)`: a new record, with these fields changed. */
export function pyDataclassReplace(value, changes) {
  if (!isRecord(value) || value[RECORD].short) throw pyError("TypeError", "replace() should be called on dataclass instances");
  if (value[RECORD].plain) throw pyError("TypeError", "replace() should be called on dataclass instances"); // class hook
  const fields = Object.fromEntries(value[RECORD].fields.map((field) => [field, value[field]]));
  return make(Object.getPrototypeOf(value).constructor, { ...fields, ...changes });
}

/** `dataclasses.asdict(record)`: its fields as a dict, records inside it too. */
export function pyAsdict(value) {
  if (!isRecord(value) || value[RECORD].short) throw pyError("TypeError", "asdict() should be called on dataclass instances");
  if (value[RECORD].plain) throw pyError("TypeError", "asdict() should be called on dataclass instances"); // class hook
  const plain = (item) => {
    if (isDict(item) && item[KEYS]) return mapDict(item, plain); // hook for putItem
    return isRecord(item)
      ? Object.fromEntries(item[RECORD].fields.map((field) => [field, plain(item[field])]))
      : isTuple(item)
        ? tuple(item.map(plain))
        : Array.isArray(item)
          ? item.map(plain)
          : isDict(item)
            ? Object.fromEntries(Object.entries(item).map(([key, inner]) => [key, plain(inner)]))
            : item;
  };
  return plain(value);
}

// --- classes ------------------------------------------------------------------
//
// A class of the app's compiles to a JavaScript class that extends
// `PyObject`, Python's `object`, and is handed to `pyClass` with what Python
// knows beside its methods: a record's fields, class attributes, an Enum's
// members. `pyClass` gives it the hooks a library record has, from its
// dunder methods: `__str__` and `__repr__` for `text`, `__eq__`, `__hash__`,
// `__lt__`, `__add__` and the rest for `operate`, `__len__`, `__contains__`,
// `__iter__`, `__getitem__`. A plain object prints as `<Stack object>`, is
// equal only to itself, and is hashable by identity, as in Python.

/** Python's `object`: what every class of the app's extends. */
export class PyObject {
  constructor(...args) {
    this.__init__(...args);
  }
  __init__() {
    return null;
  }
  /** `obj[0]`, which compiles to `.at(0)`: the object's `__getitem__`. */
  at(index) {
    return pyAt(this, index);
  }
}
PyObject.prototype[NOT_DICT] = "record";

/** An Enum's members, in order, on the class. */
const MEMBERS = Symbol("members");

// Each object's identity, for the hash of one with no `__eq__` of its own.
const objectIds = new WeakMap();
let lastObjectId = 0;
const objectId = (value) => {
  let id = objectIds.get(value);
  if (id === undefined) objectIds.set(value, (id = ++lastObjectId));
  return id;
};

/**
 * A named tuple's class: a frozen record (`Point(x=1, y=2)`) that is a tuple
 * of its fields too. It has a tuple's length, indexing, unpacking, `in`,
 * order, and `==` with a tuple of the same items; and `_replace(**changes)`,
 * `_asdict()`, `_make(iterable)` and `_fields`, as Python's has.
 */
export function pyNamedTuple(cls) {
  const hooks = cls.prototype[RECORD];
  const fields = hooks.fields;
  const items = (value) => tuple(fields.map((field) => value[field]));
  // Another named tuple, or a tuple: its items.
  const other = (value) => (value?.[RECORD]?.named ? items(value) : isTuple(value) ? value : null);
  Object.assign(hooks, {
    named: true,
    len: () => fields.length,
    bool: () => fields.length > 0,
    iter: items,
    item: (value, index) => pyItem(items(value), index),
    contains: (value, item) => items(value).some((x) => eq(x, item)),
    eq: (a, b) => other(b) !== null && eq(items(a), other(b)),
    hash: (value) => hashKey(items(value)),
    compare: (a, b) => (other(b) === null ? undefined : compare(items(a), other(b))),
  });
  cls.prototype._replace = function (...changes) {
    const values = Object.fromEntries(fields.map((field, i) => [field, changes[i] === undefined ? this[field] : changes[i]]));
    return make(cls, values);
  };
  cls.prototype._asdict = function () {
    return Object.fromEntries(fields.map((field) => [field, this[field]]));
  };
  cls._make = (iterable) => {
    const values = [...toList(iterable)];
    if (values.length !== fields.length) throw pyError("TypeError", `Expected ${fields.length} arguments, got ${values.length}`);
    return make(cls, Object.fromEntries(fields.map((field, i) => [field, values[i]])));
  };
  cls._fields = tuple([...fields]);
  return cls;
}

/** The dunder method for each operator `operate` is asked for. */
const DUNDERS = {
  "+": "add", "-": "sub", "*": "mul", "/": "truediv", "//": "floordiv", "%": "mod", "|": "or", "&": "and",
  neg: "neg", pos: "pos", abs: "abs",
};

/** A class of the app's, given what Python's class knows beside its methods: see above. */
export function pyClass(cls, info) {
  const proto = cls.prototype;
  const has = (name) => typeof proto[name] === "function";
  const kind = info.kind;
  const base = Object.getPrototypeOf(proto)[RECORD];
  const own = info.defaults;
  const inherited = base?.defaults;
  const fields = info.fields ?? [];
  const hooks = {
    fields,
    defaults: own && inherited ? () => ({ ...inherited(), ...own() }) : own ?? inherited,
    object: true,
    plain: kind !== "record",
    post: has("__post_init__"),
  };
  const [str, repr] = [has("__str__"), has("__repr__")];
  if (str || repr || kind !== "record") {
    hooks.text = (value, isStr) =>
      isStr && str ? value.__str__() : repr ? value.__repr__() : objectText(value, kind, isStr);
  }
  if (has("__eq__")) hooks.eq = (a, b) => truthy(a.__eq__(b));
  else if (kind !== "record") hooks.eq = (a, b) => a === b;
  if (has("__hash__")) hooks.hash = (value) => "h" + pyHash(value.__hash__());
  else if (kind === "record" ? info.frozen : !has("__eq__")) {
    hooks.hash = kind === "record" ? (value) => "f" + JSON.stringify(fields.map((field) => hashKey(value[field]))) : (value) => "#" + objectId(value);
  }
  if (has("__bool__")) hooks.bool = (value) => truthy(value.__bool__());
  else if (has("__len__")) hooks.bool = (value) => value.__len__() != 0;
  if (info.order) {
    hooks.compare = (a, b) => {
      if (Object.getPrototypeOf(a) !== Object.getPrototypeOf(b)) return undefined;
      for (const field of fields) if (!eq(a[field], b[field])) return compare(a[field], b[field]);
      return 0;
    };
  } else if (has("__lt__")) {
    hooks.compare = (a, b) => (truthy(a.__lt__(b)) ? -1 : typeof b?.__lt__ === "function" && truthy(b.__lt__(a)) ? 1 : 0);
  } else if (has("__gt__")) {
    hooks.compare = (a, b) => (truthy(a.__gt__(b)) ? 1 : typeof b?.__gt__ === "function" && truthy(b.__gt__(a)) ? -1 : 0);
  }
  if (Object.values(DUNDERS).some((name) => has(`__${name}__`) || has(`__r${name}__`))) {
    hooks.operate = (symbol, a, b, reflected) => {
      const name = DUNDERS[symbol];
      const method = name && a[reflected ? `__r${name}__` : `__${name}__`];
      return typeof method === "function" ? method.call(a, b) : undefined;
    };
  }
  if (has("__getitem__")) hooks.item = (value, index) => value.__getitem__(index);
  if (has("__len__")) hooks.len = (value) => value.__len__();
  if (has("__contains__")) hooks.contains = (value, item) => truthy(value.__contains__(item));
  if (has("__iter__")) {
    hooks.iter = (value) => {
      const iterator = value.__iter__();
      return isRecord(iterator) && typeof iterator.__next__ === "function" ? objectSteps(iterator) : iterator;
    };
  }
  if (has("__next__")) hooks.next = true;
  proto[RECORD] = hooks;
  for (const name of info.generators ?? []) generating(Object.hasOwn(proto, name) ? proto[name] : cls[name]);
  // A static or class method, called on an object too.
  for (const name of info.statics ?? []) {
    proto[name] = function (...args) {
      return this.constructor[name](...args);
    };
  }
  for (const [name, value] of Object.entries(info.attrs ?? {})) cls[name] = proto[name] = value;
  if (info.members) {
    const members = [];
    for (const [name, value] of info.members) {
      // A second name for a value is the first member's alias, as in Python.
      const alias = members.find((member) => eq(member.value, value));
      if (alias) {
        cls[name] = alias;
        continue;
      }
      const member = Object.create(proto);
      member.name = name;
      member.value = value;
      members.push((cls[name] = Object.freeze(member)));
    }
    cls[MEMBERS] = members;
  }
  return cls;
}

/** How an object prints when its class says nothing: a record's fields, an Enum's member, or `<Stack object>`. */
function objectText(value, kind, isStr) {
  const name = typeOf(value);
  if (kind === "enum") return isStr ? `${name}.${value.name}` : `<${name}.${value.name}: ${repr(value.value)}>`;
  if (kind === "record") return `${name}(${value[RECORD].fields.map((field) => `${field}=${repr(value[field])}`).join(", ")})`;
  return `<${name} object>`;
}

/** `obj.name`: an attribute, a property's value, or a method bound to the object. */
function attrOf(value, name) {
  const found = value[name];
  return typeof found === "function" && !Object.hasOwn(value, name) ? found.bind(value) : found;
}

/** What `__iter__` gives when it is an object with `__next__`: its items, until StopIteration. */
const objectSteps = generating(function* objectSteps(iterator) {
  for (;;) {
    let item;
    try {
      item = iterator.__next__();
    } catch (error) {
      if (error?.name === "StopIteration") return;
      throw error;
    }
    yield item;
  }
});

/** `next(obj)` on an object with `__next__`, or the default once it raises StopIteration. */
function objectNext(iterator, fallback) {
  try {
    return iterator.__next__();
  } catch (error) {
    if (error?.name === "StopIteration" && fallback.length) return fallback[0];
    throw error;
  }
}

/** Whether `value` is an object of the app's with a method `name`, which a call by that name reaches. */
export function hasMethod(value, name) {
  return isRecord(value) && typeof value[name] === "function";
}

/** `Color("red")`: the member with that value. */
export function pyEnumValue(cls, value) {
  const found = cls[MEMBERS].find((member) => eq(member.value, value));
  if (found === undefined) throw pyError("ValueError", `${repr(value)} is not a valid ${cls.name}`);
  return found;
}

/** `Color["RED"]`: the member with that name. */
export function pyEnumName(cls, name) {
  const found = typeof name === "string" && Object.hasOwn(cls, name) ? cls[name] : undefined;
  if (!cls[MEMBERS].includes(found)) throw pyError("KeyError", repr(name));
  return found;
}

/** `class NotFound(LookupError): pass`: an error `except LookupError` catches too. */
export function pyErrorClass(name, parent) {
  PARENT_ERRORS[name] = parent;
  return name;
}

/** For `__exit__`: the name of the error a `with` block raised. */
export function pyErrorName(error) {
  return error instanceof Error ? error.name : "Exception";
}

/** A builtin type, as `type()` gives it: `type(1).__name__` is `"int"`. */
class PyType {
  constructor(name) {
    this.__name__ = name;
  }
}
PyType.prototype[NOT_DICT] = "record";
PyType.prototype[RECORD] = { fields: ["__name__"], text: (type) => `<class '${type.__name__}'>`, eq: (a, b) => a === b, hash: (type) => "t" + type.__name__ };
const builtinTypes = {};

/** A plain `@dataclass` read as a value: itself. Its name keeps the class
 * hooks in a release, which `str()` of a class needs. */
export function pyClassValue(cls) {
  return cls;
}

/** Python `type(x)`: the class of an object of the app's; a builtin type, by its name, for anything else. */
export function pyType(value) {
  if (isRecord(value)) return Object.getPrototypeOf(value).constructor;
  const name = typeOf(value);
  return (builtinTypes[name] ??= new PyType(name));
}

/** Python `getattr(obj, name)`, or `getattr(obj, name, default)`. */
export function pyGetattr(value, name, ...fallback) {
  if (typeof name !== "string") throw pyError("TypeError", `attribute name must be string, not '${typeOf(name)}'`);
  if (!fallback.length) return pyAttr(value, name);
  try {
    return pyAttr(value, name);
  } catch (error) {
    if (error?.name === "AttributeError") return fallback[0];
    throw error;
  }
}

/** Python `hasattr(obj, name)`. */
export function pyHasattr(value, name) {
  return pyGetattr(value, name, pyHasattr) !== pyHasattr;
}

/** `setattr(obj, name, value)`, on an object the function may change. */
export function pySetattr(value, name, item) {
  if (typeof name !== "string") throw pyError("TypeError", `attribute name must be string, not '${typeOf(name)}'`);
  value[name] = item;
  return null;
}

/** Python `issubclass(cls, classes)`. */
export function pyIssubclass(cls, classes) {
  if (typeof cls !== "function") throw pyError("TypeError", "issubclass() arg 1 must be a class");
  return (Array.isArray(classes) ? classes : [classes]).some((other) => cls === other || cls.prototype instanceof other);
}

/** Python `hash(x)`: an int's own value; for anything else, a number from what a set keys it by. */
export function pyHash(value) {
  if (isInt(value)) return Number(value);
  const key = hashKey(value);
  let hash = 0;
  for (let i = 0; i < key.length; i++) hash = (Math.imul(hash, 31) + key.charCodeAt(i)) | 0;
  return hash;
}

/**
 * A Python set. Items are kept under a key made from their value, so `1`
 * and `True`, or two equal tuples, are one item, as in Python; a list,
 * dict or set cannot be an item. It keeps the order items were added in:
 * Python's order depends on hashing, and is not something to rely on.
 */
class PySet {
  constructor(items = []) {
    this.items = new Map();
    for (const item of items) this.add(item);
  }
  add(item) {
    const key = hashKey(item);
    if (!this.items.has(key)) this.items.set(key, item);
  }
  has(item) {
    return this.items.has(hashKey(item));
  }
  delete(item) {
    return this.items.delete(hashKey(item));
  }
  get size() {
    return this.items.size;
  }
  values() {
    return [...this.items.values()];
  }
}
PySet.prototype[NOT_DICT] = "set";

/** The key a set keeps `value` under; what Python would hash. */
function hashKey(value) {
  if (value === null || value === undefined) return "N";
  if (typeof value === "boolean" || typeof value === "number") return "n:" + Number(value);
  if (typeof value === "string") return "s:" + value;
  if (isTuple(value)) return "t:" + JSON.stringify(value.map(hashKey));
  if (isRecord(value) && value[RECORD].hash) return "r:" + value[RECORD].hash(value); // record hook
  throw pyError("TypeError", `unhashable type: '${typeOf(value)}'`);
}

// --- Dict keys ---------------------------------------------------------------
//
// A dict is a plain object, so JSON, props and `@js` functions take it as it
// is. A str key is its property name. Any other key (an int, a float, a bool,
// None, a tuple, a frozen record) is kept under "\0" and what Python would
// hash, so `1`, `1.0` and `True` are one key and `1` and `"1"` are two; such a
// name is never an integer-like one, so it keeps its place in the order too.
// The key itself is kept in the dict's `KEYS` table, name to key, which only
// a dict with such a key has. `{**d}` copies the table with the names, so two
// dicts may share one: a table is copied before an entry another dict may
// read changes. Only `putItem` makes a table, so a release without it keeps
// none of the lines that read one, marked as hooks for it.

/** A dict's table of its keys that are not strs: property name to key. */
const KEYS = Symbol("keys");

/** The property a dict keeps `key` under. */
function keyName(key) {
  if (typeof key === "string") return key;
  return "\0" + hashKey(key); // hook for putItem
  return "\0"; // With no `putItem`, no dict has a key that is not a str.
}

/** The key a dict keeps under the property `name`. */
function keyUnder(dict, name) {
  if (name.charCodeAt(0) !== 0) return name;
  const table = dict[KEYS];
  return table?.has(name) ? table.get(name) : unhash(name.slice(1));
}

/** A key from what `hashKey` made of it: for a name whose table is lost (JSON). */
function unhash(code) {
  if (code === "N") return null;
  if (code.startsWith("n:")) return Number(code.slice(2));
  if (code.startsWith("s:")) return code.slice(2);
  if (code.startsWith("t:")) return tuple(JSON.parse(code.slice(2)).map(unhash));
  return code;
}

/** Set the property `name` of `dict`, whose key is `key`, to `value`. */
function putItem(dict, name, key, value) {
  if (name.charCodeAt(0) === 0 && !Object.hasOwn(dict, name)) {
    let table = dict[KEYS];
    if (!table) dict[KEYS] = table = new Map();
    else if (table.has(name) && table.get(name) !== key) dict[KEYS] = table = new Map(table);
    table.set(name, key);
  }
  dict[name] = value;
}

/** Python `dict[key] = value`. */
function setItem(dict, key, value) {
  if (typeof key === "string") dict[key] = value;
  else putItem(dict, "\0" + hashKey(key), key, value);
}

/** A dict's keys, in the order they were added. */
function dictKeys(dict) {
  if (dict[KEYS]) return Object.keys(dict).map((name) => keyUnder(dict, name)); // hook for putItem
  return Object.keys(dict);
}

/** A dict's `[key, value]` pairs, in order. */
function dictEntries(dict) {
  if (dict[KEYS]) return Object.keys(dict).map((name) => [keyUnder(dict, name), dict[name]]); // hook for putItem
  return Object.entries(dict);
}

/** Every item of `source` set in `target`, as `target.update(source)` does. */
function mergeDict(target, source) {
  if (source[KEYS]) return Object.keys(source).reduce((dict, name) => (putItem(dict, name, keyUnder(source, name), source[name]), dict), target); // hook for putItem
  return Object.assign(target, source);
}

/** A new dict of `dict`'s keys, each with its value given to `fn`. */
function mapDict(dict, fn) {
  const out = {};
  for (const name of Object.keys(dict)) putItem(out, name, keyUnder(dict, name), fn(dict[name]));
  return out;
}

const isSet = (value) => value instanceof PySet;

/** Python's `{a, b}`: a new set of `items`. */
export function set(items) {
  return new PySet(items);
}

/** Python `set(x)`: the items of an iterable, as a new set. */
export function pySetOf(value = []) {
  return new PySet(toList(value));
}

// A Python tuple is an array marked with this, and frozen: it cannot change.
const TUPLE = Symbol("tuple");

/** Python's `(a, b)`: `items`, marked as a tuple and frozen. */
export function tuple(items) {
  items[TUPLE] = true;
  return Object.freeze(items);
}

const isTuple = (value) => Array.isArray(value) && value[TUPLE] === true;

/** Python `tuple(x)`: the items of an iterable, as a tuple. */
export function pyTuple(value = []) {
  return tuple([...toList(value)]);
}

const typeName = (value) =>
  value === null || value === undefined
    ? "NoneType"
    : value instanceof PyDeque ? "collections.deque" // hook for pyColDeque
    : Array.isArray(value)
      ? isTuple(value) ? "tuple" : "list"
      : value instanceof PySet
      ? "set"
      : isRecord(value)
      ? Object.getPrototypeOf(value).constructor.name
      : isIterator(value)
      ? "generator"
      : value[COLLECTION] ? value[COLLECTION].name // record hook
      : isDict(value)
        ? "dict"
        : { string: "str", number: "int", boolean: "bool" }[typeof value] ?? typeof value;

/** Python truthiness: empty strings, lists and dicts are falsy. */
export function truthy(value) {
  if (Array.isArray(value) || typeof value === "string") return value.length > 0;
  if (isSet(value)) return value.size > 0;
  if (isRecord(value) && value[RECORD].bool) return value[RECORD].bool(value); // record hook
  if (isRecord(value)) return true;
  if (isDict(value)) return Object.keys(value).length > 0;
  return Boolean(value);
}

/** Python `a and b`, short-circuiting: `rest` runs only if `a` is truthy. */
export function and(value, rest) {
  return truthy(value) ? rest() : value;
}

/** Python `a or b`, short-circuiting. */
export function or(value, rest) {
  return truthy(value) ? value : rest();
}

/** Python `==`: lists, tuples and dicts compare by value, not by reference. A tuple never equals a list. */
export function eq(a, b) {
  if (a === b) return true;
  if (Array.isArray(a)) {
    if (a instanceof PyDeque !== b instanceof PyDeque) return false; // hook for pyColDeque
    return Array.isArray(b) && isTuple(a) === isTuple(b) && a.length === b.length && a.every((x, i) => eq(x, b[i]));
  }
  // Records are equal when they are of one class with equal fields.
  if (isRecord(a)) {
    if (a[RECORD].eq) return a[RECORD].eq(a, b); // record hook
    return isRecord(b) && Object.getPrototypeOf(a) === Object.getPrototypeOf(b) &&
      a[RECORD].fields.every((field) => eq(a[field], b[field]));
  }
  // Sets are equal with the same items, whatever their order.
  if (isSet(a)) return isSet(b) && a.size === b.size && a.values().every((item) => b.has(item));
  if (isDict(a)) {
    if (a[COLLECTION]?.eq?.(a, b) !== undefined) return a[COLLECTION].eq(a, b); // record hook
    if (!isDict(b) || a[FILE] !== b[FILE]) return false;
    const keys = Object.keys(a);
    return keys.length === Object.keys(b).length &&
      keys.every((key) => Object.hasOwn(b, key) && eq(a[key], b[key]));
  }
  return false;
}

/** Python `len()`. */
export function len(value) {
  if (Array.isArray(value) || typeof value === "string") return value.length;
  if (isSet(value)) return value.size;
  if (isDict(value)) return Object.keys(value).length;
  if (isRecord(value) && value[RECORD].len) return value[RECORD].len(value); // class hook
  if (value?.[MEMBERS]) return value[MEMBERS].length; // class hook
  throw new TypeError(`object of type '${typeName(value)}' has no len()`);
}

/** Python `item in container`. */
export function contains(container, item) {
  if (typeof container === "string") return container.includes(item);
  if (Array.isArray(container)) return container.some((x) => eq(x, item));
  if (isSet(container)) return container.has(item);
  if (isDict(container)) return Object.hasOwn(container, keyName(item));
  if (isIterator(container)) return seek(container, (x) => eq(x, item));
  if (isRecord(container) && container[RECORD].contains) return container[RECORD].contains(container, item); // class hook
  if (isRecord(container) && container[RECORD].iter) return toList(container).some((x) => eq(x, item)); // class hook
  if (container?.[MEMBERS]) return container[MEMBERS].includes(item); // class hook
  throw new TypeError(`argument of type '${typeName(container)}' is not iterable`);
}

/** Python `list(x)`: a shallow copy, iterating strings and dicts like Python. */
export function list(value) {
  return [...toList(value)];
}

/**
 * What a `for` loop walks when the compiler cannot tell the kind: a list as
 * it is; a generator item by item, as it makes them, and left open when the
 * loop breaks, so a later loop or `next()` goes on from there, as in
 * Python; anything else as `list()` reads it.
 */
export function iterate(value) {
  if (Array.isArray(value)) return value;
  return isIterator(value) ? { [Symbol.iterator]: () => ({ next: () => value.next() }) } : toList(value);
}

/** Read an iterator until `test` passes on an item: whether one did. */
function seek(iterator, test) {
  for (let step = iterator.next(); !step.done; step = iterator.next()) {
    if (test(step.value)) return true;
  }
  return false;
}

/** Python `iter(x)`: an iterator over it, or the iterator itself. */
export function pyIter(value) {
  return isIterator(value) ? value : walk(toList(value));
}

/** An iterator over `items`, marked as one. */
const walk = generating(function* walk(items) {
  yield* items;
});

/** Python `next(it)`, or `next(it, default)` when it is used up. */
export function pyNext(iterator, ...fallback) {
  if (!isIterator(iterator)) {
    if (isRecord(iterator) && iterator[RECORD].next) return objectNext(iterator, fallback); // class hook
    throw pyError("TypeError", `'${typeName(iterator)}' object is not an iterator`);
  }
  const step = iterator.next();
  if (!step.done) return step.value;
  if (fallback.length) return fallback[0];
  throw pyError("StopIteration", "");
}

/** Python `reversed(x)`, as a list. */
export function reversed(value) {
  return list(value).reverse();
}

/**
 * Python `sorted(x)`. JavaScript's default sort compares as strings, so
 * `[10, 9]` would stay `[10, 9]`; this orders numbers numerically.
 */
export function sorted(value, key = null, reverse = false) {
  const items = list(value);
  const keys = key ? items.map(key) : items;
  const flip = truthy(reverse) ? -1 : 1;
  // Sort positions, so equal keys keep their order (Python's sort is stable,
  // with or without `reverse`).
  const order = items.map((_, i) => i);
  order.sort((i, j) => flip * Math.sign(compare(keys[i], keys[j])) || i - j);
  return order.map((i) => items[i]);
}

/** The items of an iterable, without copying a list that already is one. */
function toList(value) {
  if (Array.isArray(value)) return value;
  if (isSet(value)) return value.values();
  if (typeof value === "string") return [...value];
  if (isDict(value) && value[KEYS]) return dictKeys(value); // hook for putItem
  if (isDict(value)) return Object.keys(value);
  if (isIterator(value)) return [...value];
  if (isRecord(value) && value[RECORD].iter) return toList(value[RECORD].iter(value)); // class hook
  if (value?.[MEMBERS]) return value[MEMBERS]; // class hook
  throw new TypeError(`'${typeName(value)}' object is not iterable`);
}

/**
 * Format a value for display the way Python's `str()` would.
 * JavaScript would print `true`, `null`, and `a,b` for a list.
 */
export function str(value) {
  if (value === true) return "True";
  if (value === false) return "False";
  if (value === null || value === undefined) return "None";
  if (isRecord(value) && value[RECORD].text) return value[RECORD].text(value, true); // record hook
  if (typeof value === "function" && value.prototype?.[RECORD]) return `<class '${value.name}'>`; // class hook
  if (Array.isArray(value) || isDict(value) || isSet(value) || isRecord(value)) return repr(value);
  if (typeof value === "number") {
    // `inf` and `nan`, as Python writes them, not `Infinity` and `NaN`.
    if (!Number.isFinite(value)) return value > 0 ? "inf" : value < 0 ? "-inf" : "nan";
    // Below 1e-4, an exponent of two digits or more: `1e-05`, not `0.00001`.
    if (value % 1 && Math.abs(value) < 1e-4) return value.toExponential().replace(/e-(\d)$/, "e-0$1");
  }
  return String(value);
}

/**
 * `str()` of a value the compiler knows is a float: a whole one keeps its
 * `.0` (`2.0`, `-0.0`, `1e+16`), as Python writes it. Anything else, `str`.
 */
export function floatStr(value) {
  if (typeof value !== "number" || !Number.isInteger(value)) return str(value);
  // From 1e16 Python writes an exponent, always two digits or more here.
  if (Math.abs(value) >= 1e16) return value.toExponential();
  return Object.is(value, -0) ? "-0.0" : value + ".0";
}

/** Python `repr()`, used for the contents of lists and dicts. */
function repr(value) {
  if (typeof value === "string") {
    // Python's rule: single quotes, unless the text contains ' but no ",
    // in which case double quotes avoid escaping.
    const quote = value.includes("'") && !value.includes('"') ? '"' : "'";
    let body = value
      .replace(/\\/g, "\\\\")
      .replace(/\n/g, "\\n")
      .replace(/\r/g, "\\r")
      .replace(/\t/g, "\\t");
    if (quote === "'") body = body.replace(/'/g, "\\'");
    return quote + body + quote;
  }
  // `(1, 2)`, and `(1,)` for one item, as Python writes them.
  if (isTuple(value)) return "(" + value.map(repr).join(", ") + (value.length === 1 ? ",)" : ")");
  // `Todo(id=1, text='milk')`.
  if (isRecord(value)) {
    if (value[RECORD].text) return value[RECORD].text(value, false); // record hook
    const fields = value[RECORD].fields.map((field) => `${field}=${repr(value[field])}`);
    return `${typeOf(value)}(${fields.join(", ")})`;
  }
  // `{1, 2}`, and `set()` when empty: `{}` is a dict.
  if (isSet(value)) return value.size === 0 ? "set()" : "{" + value.values().map(repr).join(", ") + "}";
  if (value instanceof PyDeque) return dequeText(value); // hook for pyColDeque
  if (Array.isArray(value)) return "[" + value.map(repr).join(", ") + "]";
  if (isDict(value)) {
    if (value[COLLECTION]) return value[COLLECTION].text(value); // record hook
    if (value[KEYS]) return "{" + dictEntries(value).map(([k, v]) => `${repr(k)}: ${repr(v)}`).join(", ") + "}"; // hook for putItem
    return "{" + Object.entries(value).map(([k, v]) => `${repr(k)}: ${repr(v)}`).join(", ") + "}";
  }
  return str(value);
}

// --- Python arithmetic, builtins and methods --------------------------------
//
// Each helper behaves like the Python it stands for, including its errors:
// a failure throws an Error whose `name` is the Python exception's name.
// JavaScript has one number type, so a whole-valued float shows as `2`, not
// `2.0`; format it (`f"{x:.1f}"`) when the decimal point matters.

function pyError(name, message) {
  const error = new Error(message);
  error.name = name;
  return error;
}

/** Python ints and floats; `True` and `False` count as 1 and 0. */
const isNum = (value) => typeof value === "number" || typeof value === "boolean";
const isInt = (value) => typeof value === "boolean" || Number.isInteger(value);
const typeOf = (value) =>
  typeof value === "number" && !Number.isInteger(value) ? "float" : typeName(value);

function operands(symbol, a, b) {
  if (!isNum(a) || !isNum(b)) {
    throw pyError(
      "TypeError",
      `unsupported operand type(s) for ${symbol}: '${typeOf(a)}' and '${typeOf(b)}'`,
    );
  }
  return [Number(a), Number(b)];
}

/**
 * Python `a + b`, where the compiler cannot tell the kinds: numbers add,
 * strings join, lists join into a new list, and anything else raises.
 */
export function pyAdd(a, b) {
  if (isNum(a) && isNum(b)) return Number(a) + Number(b);
  if (typeof a === "string" && typeof b === "string") return a + b;
  if (a instanceof PyDeque || b instanceof PyDeque) return dequeAdd(a, b); // hook for pyColDeque
  if (Array.isArray(a) && Array.isArray(b) && isTuple(a) === isTuple(b)) {
    return isTuple(a) ? tuple([...a, ...b]) : [...a, ...b];
  }
  if (typeof a === "string" || Array.isArray(a)) {
    const kind = typeOf(a);
    throw pyError("TypeError", `can only concatenate ${kind} (not "${typeOf(b)}") to ${kind}`);
  }
  if (hooked(a) || hooked(b)) return operate("+", a, b); // record hook
  throw pyError("TypeError", `unsupported operand type(s) for +: '${typeOf(a)}' and '${typeOf(b)}'`);
}

/**
 * Python's `a op b` where a library record takes part, as Python tries
 * `a.__add__(b)`, then `b.__radd__(a)`; and `-a` and `abs(a)`. Else
 * Python's TypeError.
 */
function operate(symbol, a, b) {
  const result = libraryHooks(a)?.operate?.(symbol, a, b, false) ?? libraryHooks(b)?.operate?.(symbol, b, a, true);
  if (result !== undefined) return result;
  // A Counter and a dict that isn't one: a plain dict, as CPython gives.
  if (symbol === "|" && isDict(a) && isDict(b)) return mergeDict(mergeDict({}, a), b); // hook for pyBitOr
  if (symbol === "neg" || symbol === "pos" || symbol === "abs") {
    throw pyError("TypeError", `bad operand type for ${symbol === "abs" ? "abs()" : symbol === "neg" ? "unary -" : "unary +"}: '${typeOf(a)}'`);
  }
  throw pyError("TypeError", `unsupported operand type(s) for ${symbol}: '${typeOf(a)}' and '${typeOf(b)}'`);
}

/** Python `a | b`: the union of two sets, a new dict of two dicts' keys where `b`'s values win, or two integers' bits. */
export function pyBitOr(a, b) {
  if (isSet(a) && isSet(b)) return new PySet([...a.values(), ...b.values()]);
  if (hooked(a) || hooked(b)) return operate("|", a, b); // record hook
  if (isDict(a) && isDict(b)) return mergeDict(mergeDict({}, a), b);
  return bits("|", a, b, (x, y) => x | y);
}

/** Python `a & b`: the items in both sets, or two integers' bits. */
export function pyBitAnd(a, b) {
  if (isSet(a) && isSet(b)) return new PySet(a.values().filter((item) => b.has(item)));
  if (hooked(a) || hooked(b)) return operate("&", a, b); // record hook
  return bits("&", a, b, (x, y) => x & y);
}

/** Python `a ^ b`: the items in one set but not both, or two integers' bits. */
export function pyBitXor(a, b) {
  if (isSet(a) && isSet(b)) {
    return new PySet([...a.values().filter((item) => !b.has(item)), ...b.values().filter((item) => !a.has(item))]);
  }
  return bits("^", a, b, (x, y) => x ^ y);
}

/** Integers' bits, with BigInt so values past 32 bits are exact. */
function bits(symbol, a, b, op) {
  if (!isInt(a) || !isInt(b)) {
    throw pyError("TypeError", `unsupported operand type(s) for ${symbol}: '${typeOf(a)}' and '${typeOf(b)}'`);
  }
  return Number(op(BigInt(Number(a)), BigInt(Number(b))));
}

/** Python `a - b`. */
export function pySub(a, b) {
  // The items of one set not in the other.
  if (isSet(a) && isSet(b)) return new PySet(a.values().filter((item) => !b.has(item)));
  if (hooked(a) || hooked(b)) return operate("-", a, b); // record hook
  const [x, y] = operands("-", a, b);
  return x - y;
}

/** Python `a * b`: numbers multiply, and a string or list repeats. */
export function pyMul(a, b) {
  if (isNum(a) && isNum(b)) return Number(a) * Number(b);
  if (hooked(a) || hooked(b)) return operate("*", a, b); // record hook
  const [sequence, times] = isNum(a) ? [b, a] : [a, b];
  if (typeof sequence === "string" || Array.isArray(sequence)) {
    if (!isInt(times)) {
      throw pyError("TypeError", `can't multiply sequence by non-int of type '${typeOf(times)}'`);
    }
    const count = Math.max(0, Number(times));
    if (typeof sequence === "string") return sequence.repeat(count);
    const out = [];
    for (let i = 0; i < count; i++) out.push(...sequence);
    return isTuple(sequence) ? tuple(out) : out;
  }
  throw pyError(
    "TypeError",
    `unsupported operand type(s) for *: '${typeOf(a)}' and '${typeOf(b)}'`,
  );
}

/** Python `a / b`: always true division, and dividing by zero raises. */
export function pyDiv(a, b) {
  if (hooked(a) || hooked(b)) return operate("/", a, b); // record hook
  const [x, y] = operands("/", a, b);
  if (y === 0) throw pyError("ZeroDivisionError", "division by zero");
  return x / y;
}

/** Python `a // b`: rounds toward negative infinity, so `-7 // 2` is `-4`. */
export function pyFloordiv(a, b) {
  if (hooked(a) || hooked(b)) return operate("//", a, b); // record hook
  const [x, y] = operands("//", a, b);
  if (y === 0) {
    const message = isInt(a) && isInt(b)
      ? "integer division or modulo by zero"
      : "float floor division by zero";
    throw pyError("ZeroDivisionError", message);
  }
  return Math.floor(x / y);
}

/** Python `a % b`: the result takes the divisor's sign, so `-7 % 3` is `2`. */
export function pyMod(a, b) {
  if (typeof a === "string") {
    throw pyError("TypeError", "`%` formatting of strings is not supported: use an f-string");
  }
  if (hooked(a) || hooked(b)) return operate("%", a, b); // record hook
  const [x, y] = operands("%", a, b);
  if (y === 0) {
    const message = isInt(a) && isInt(b) ? "integer modulo by zero" : "float modulo";
    throw pyError("ZeroDivisionError", message);
  }
  let r = x % y;
  if (r !== 0 && r < 0 !== y < 0) r += y;
  return r;
}

/** Python `a ** b`. */
export function pyPow(a, b) {
  const [x, y] = operands("**", a, b);
  if (x === 0 && y < 0) {
    throw pyError("ZeroDivisionError", "zero to a negative power");
  }
  return x ** y;
}

function unary(symbol, value) {
  if (!isNum(value)) {
    throw pyError("TypeError", `bad operand type for unary ${symbol}: '${typeOf(value)}'`);
  }
  return Number(value);
}

/** Python `-x`. */
export function pyNeg(value) {
  if (hooked(value)) return operate("neg", value); // record hook
  return -unary("-", value);
}

/** Python `+x`. */
export function pyPos(value) {
  if (hooked(value)) return operate("pos", value); // record hook
  return unary("+", value);
}

function integer(value) {
  if (!isInt(value)) {
    throw pyError("TypeError", `'${typeOf(value)}' object cannot be interpreted as an integer`);
  }
  return Number(value);
}

/** Python `range()`, as a list. */
export function pyRange(start, stop, step = 1) {
  if (stop === undefined) [start, stop] = [0, start];
  start = integer(start);
  stop = integer(stop);
  step = integer(step);
  if (step === 0) throw pyError("ValueError", "range() arg 3 must not be zero");
  const out = [];
  for (let i = start; step > 0 ? i < stop : i > stop; i += step) out.push(i);
  return out;
}

/** Python `enumerate()`, as a list of `[index, item]` pairs. */
export function pyEnumerate(iterable, start = 0) {
  start = integer(start);
  return toList(iterable).map((item, i) => tuple([start + i, item]));
}

/** Python `zip()`, as a list; it stops at the shortest input. */
export function pyZip(...iterables) {
  const lists = iterables.map(toList);
  const length = Math.min(...lists.map((items) => items.length));
  return Array.from({ length }, (_, i) => tuple(lists.map((items) => items[i])));
}

/** Python ordering for `<`: numbers, strings, and lists item by item. */
function compare(a, b) {
  if (isNum(a) && isNum(b)) return Number(a) - Number(b);
  if (typeof a === "string" && typeof b === "string") return a < b ? -1 : a > b ? 1 : 0;
  if (Array.isArray(a) && Array.isArray(b) && isTuple(a) === isTuple(b)) {
    for (let i = 0; i < Math.min(a.length, b.length); i++) {
      if (!eq(a[i], b[i])) return compare(a[i], b[i]);
    }
    return a.length - b.length;
  }
  if (isRecord(a) && a[RECORD].compare?.(a, b) !== undefined) return a[RECORD].compare(a, b); // record hook
  throw pyError(
    "TypeError",
    `'<' not supported between instances of '${typeOf(a)}' and '${typeOf(b)}'`,
  );
}

/**
 * Python `a < b` and the rest, for values the compiler cannot type. For two
 * sets they ask whether one is a subset of the other, as in Python.
 */
export function pyLt(a, b) {
  if (isSet(a) && isSet(b)) return a.size < b.size && subset(a, b);
  return compare(a, b) < 0;
}
export function pyLe(a, b) {
  if (isSet(a) && isSet(b)) return subset(a, b);
  return compare(a, b) <= 0;
}
export function pyGt(a, b) {
  if (isSet(a) && isSet(b)) return pyLt(b, a);
  return compare(a, b) > 0;
}
export function pyGe(a, b) {
  if (isSet(a) && isSet(b)) return subset(b, a);
  return compare(a, b) >= 0;
}

const subset = (a, b) => a.values().every((item) => b.has(item));

/** `s.union(x)`, `s.intersection(x)`, `s.difference(x)` and the rest: `x` may be any iterable. */
const asSet = (value) => (isSet(value) ? value : new PySet(toList(value)));
export function pyUnion(s, other) {
  return pyBitOr(receiver(s, "set", "union"), asSet(other));
}
export function pyIntersection(s, other) {
  return pyBitAnd(receiver(s, "set", "intersection"), asSet(other));
}
export function pyDifference(s, other) {
  return pySub(receiver(s, "set", "difference"), asSet(other));
}
export function pySymmetricDifference(s, other) {
  return pyBitXor(receiver(s, "set", "symmetric_difference"), asSet(other));
}
export function pyIssubset(s, other) {
  return subset(receiver(s, "set", "issubset"), asSet(other));
}
export function pyIssuperset(s, other) {
  return subset(asSet(other), receiver(s, "set", "issuperset"));
}
export function pyIsdisjoint(s, other) {
  const other_ = asSet(other);
  return receiver(s, "set", "isdisjoint").values().every((item) => !other_.has(item));
}

/** `s.add(x)`, on a set the helper made. */
export function pySetAdd(s, item) {
  s.add(item);
}

/** `s.discard(x)`: gone if it was there. */
export function pySetDiscard(s, item) {
  s.delete(item);
}

/** `s.remove(x)`: a KeyError if it was not there. */
export function pySetRemove(s, item) {
  if (!s.delete(item)) throw pyError("KeyError", repr(item));
}

/** `s.update(x)`: every item of an iterable. */
export function pySetUpdate(s, items) {
  for (const item of toList(items)) s.add(item);
}

function extreme(name, args, better) {
  const items = args.length === 1 ? toList(args[0]) : args;
  if (items.length === 0) throw pyError("ValueError", `${name}() arg is an empty sequence`);
  // The first of several equal items wins, as in Python.
  return items.reduce((best, item) => (better(compare(item, best)) ? item : best));
}

/**
 * `min()` and `max()` with `key=` or `default=`: `args` are the positional
 * arguments, and `fallback` the default, when `hasDefault`.
 */
function pyExtremeBy(name, args, key, hasDefault, fallback, better) {
  if (hasDefault && args.length !== 1) {
    throw pyError("TypeError", `Cannot specify a default for ${name}() with multiple positional arguments`);
  }
  const items = args.length === 1 ? toList(args[0]) : args;
  if (items.length === 0) {
    if (hasDefault) return fallback;
    throw pyError("ValueError", `${name}() iterable argument is empty`);
  }
  if (key === null || key === undefined) return items.reduce((best, item) => (better(compare(item, best)) ? item : best));
  let best = items[0];
  let bestKey = key(best);
  for (const item of items.slice(1)) {
    const itemKey = key(item);
    if (better(compare(itemKey, bestKey))) [best, bestKey] = [item, itemKey];
  }
  return best;
}

export function pyMinBy(args, key, hasDefault, fallback) {
  return pyExtremeBy("min", args, key, hasDefault, fallback, (order) => order < 0);
}

export function pyMaxBy(args, key, hasDefault, fallback) {
  return pyExtremeBy("max", args, key, hasDefault, fallback, (order) => order > 0);
}

/** Python `min()`: of one iterable, or of several arguments. */
export function pyMin(...args) {
  return extreme("min", args, (order) => order < 0);
}

/** Python `max()`: of one iterable, or of several arguments. */
export function pyMax(...args) {
  return extreme("max", args, (order) => order > 0);
}

/** Python `divmod()`: `(a // b, a % b)`. */
export function pyDivmod(a, b) {
  return tuple([pyFloordiv(a, b), pyMod(a, b)]);
}

/** Python `chr()`: the character with this code point. */
export function pyChr(code) {
  code = integer(code);
  if (code < 0 || code > 0x10ffff) throw pyError("ValueError", "chr() arg not in range(0x110000)");
  return String.fromCodePoint(code);
}

/** Python `ord()`: the code point of one character. */
export function pyOrd(text) {
  if (typeof text !== "string") {
    throw pyError("TypeError", `ord() expected string of length 1, but ${typeOf(text)} found`);
  }
  const units = [...text];
  if (units.length !== 1) {
    throw pyError("TypeError", `ord() expected a character, but string of length ${units.length} found`);
  }
  return units[0].codePointAt(0);
}

function intRadix(value, base, prefix) {
  const n = BigInt(typeof value === "bigint" ? value : integer(value));
  return (n < 0n ? "-" : "") + prefix + (n < 0n ? -n : n).toString(base);
}

/** Python `hex()`, `oct()` and `bin()`. */
export const pyHex = (value) => intRadix(value, 16, "0x");
export const pyOct = (value) => intRadix(value, 8, "0o");
export const pyBin = (value) => intRadix(value, 2, "0b");

/** Python `pow(base, exp)`, and `pow(base, exp, mod)` of integers. */
export function pyPowMod(base, exp, mod) {
  if (mod === undefined || mod === null) return pyPow(base, exp);
  if (![base, exp, mod].every(isInt)) {
    throw pyError("TypeError", "pow() 3rd argument not allowed unless all arguments are integers");
  }
  let [b, e, m] = [base, exp, mod].map((n) => BigInt(n));
  if (m === 0n) throw pyError("ValueError", "pow() 3rd argument cannot be 0");
  // Worked out modulo |mod|; the result then takes the modulus's sign.
  const size = m < 0n ? -m : m;
  const wrap = (n) => ((n % size) + size) % size;
  if (e < 0n) {
    // The inverse of `base`, raised to `-exp`: Python's modular inverse.
    let [r0, r1, s0, s1] = [wrap(b), size, 1n, 0n];
    while (r1 !== 0n) {
      const q = r0 / r1;
      [r0, r1, s0, s1] = [r1, r0 - q * r1, s1, s0 - q * s1];
    }
    if (r0 !== 1n) throw pyError("ValueError", "base is not invertible for the given modulus");
    [b, e] = [s0, -e];
  }
  let result = 1n;
  b = wrap(b);
  while (e > 0n) {
    if (e & 1n) result = (result * b) % size;
    b = (b * b) % size;
    e >>= 1n;
  }
  result = wrap(result);
  if (m < 0n && result !== 0n) result -= size;
  return Number(result);
}

/** Python `repr()`. */
export function pyRepr(value) {
  return repr(value);
}

/** Python `format(value, spec)`. */
export function pyFormatBuiltin(value, spec = "") {
  if (typeof spec !== "string") throw pyError("TypeError", `format() argument 2 must be str, not ${typeOf(spec)}`);
  return pyFormat(value, spec, false);
}

/** Python `dict()`: of another dict, or of key and value pairs, then the keywords. */
export function pyDict(source, keywords = {}) {
  const dict = {};
  if (source !== undefined) {
    if (isDict(source)) {
      mergeDict(dict, source);
    } else {
      if (!(Array.isArray(source) || typeof source === "string" || isSet(source) || isIterator(source))) {
        throw pyError("TypeError", `'${typeOf(source)}' object is not iterable`);
      }
      toList(source).forEach((pair, i) => {
        if (!(Array.isArray(pair) || typeof pair === "string")) {
          throw pyError("TypeError", `cannot convert dictionary update sequence element #${i} to a sequence`);
        }
        const parts = [...pair];
        if (parts.length !== 2) {
          throw pyError("ValueError", `dictionary update sequence element #${i} has length ${parts.length}; 2 is required`);
        }
        setItem(dict, parts[0], parts[1]);
      });
    }
  }
  return Object.assign(dict, keywords);
}

/** Python `print()`, to the browser's console. */
export function pyPrint(args, sep = " ", end = "\n") {
  const text = args.map(str).join(sep === null ? " " : sep);
  console.log(end === "\n" || end === null ? text : text + end);
  return null;
}

/** Python `sum()`: numbers, or lists when `start` is a list. */
export function pySum(iterable, start = 0) {
  if (typeof start === "string") {
    throw pyError("TypeError", "sum() can't sum strings [use ''.join(seq) instead]");
  }
  return toList(iterable).reduce((total, item) => {
    if (Array.isArray(total) && Array.isArray(item)) return [...total, ...item];
    if (hooked(total) || hooked(item)) return operate("+", total, item); // record hook
    const [x, y] = operands("+", total, item);
    return x + y;
  }, start);
}

/** Python `abs()`. */
export function pyAbs(value) {
  if (isRecord(value)) return operate("abs", value); // record hook
  if (!isNum(value)) throw pyError("TypeError", `bad operand type for abs(): '${typeOf(value)}'`);
  return Math.abs(Number(value));
}

/**
 * `value` with `digits` decimals, rounded the way Python does: by the exact
 * binary value, and to the even digit on an exact tie (`0.125` → `0.12`).
 * JavaScript's `toFixed` rounds ties up instead.
 */
function fixed(value, digits) {
  if (!Number.isFinite(value)) return String(value);
  if (Math.abs(value) >= 1e21) {
    // `toFixed` switches to exponent form here; every such value is whole.
    return BigInt(value).toString() + (digits > 0 ? "." + "0".repeat(digits) : "");
  }
  // A tie needs at most `digits + 1` decimals, so this spelling is exact.
  const exact = value.toFixed(Math.min(100, digits + 30));
  const point = exact.indexOf(".");
  const rest = exact.slice(point + 1 + digits);
  if (/^50*$/.test(rest)) {
    const kept = exact.slice(0, point + 1 + digits).replace(/\.$/, "");
    const last = kept[kept.length - 1];
    if (Number(last) % 2 === 0) return kept;
    // Round away from zero: let `toFixed` add the one.
  }
  return value.toFixed(digits);
}

/** Python `round()`: ties go to the even neighbour, so `round(2.5)` is `2`. */
export function pyRound(value, digits) {
  if (!isNum(value)) {
    throw pyError("TypeError", `type ${typeOf(value)} doesn't define __round__ method`);
  }
  value = Number(value);
  const places = digits === undefined || digits === null ? 0 : integer(digits);
  if (!Number.isFinite(value)) {
    if (digits === undefined || digits === null) {
      throw pyError(
        Number.isNaN(value) ? "ValueError" : "OverflowError",
        Number.isNaN(value)
          ? "cannot convert float NaN to integer"
          : "cannot convert float infinity to integer",
      );
    }
    return value;
  }
  if (places < 0) {
    const unit = 10 ** -places;
    return Number(fixed(value / unit, 0)) * unit;
  }
  const rounded = Number(fixed(value, places));
  return Object.is(rounded, -0) ? 0 : rounded;
}

/** Python `int()`: truncates numbers and parses whole-number text. */
export function pyInt(value = 0) {
  if (typeof value === "boolean") return Number(value);
  if (typeof value === "number") {
    if (Number.isNaN(value)) throw pyError("ValueError", "cannot convert float NaN to integer");
    if (!Number.isFinite(value)) {
      throw pyError("OverflowError", "cannot convert float infinity to integer");
    }
    return Math.trunc(value) || 0;
  }
  if (typeof value === "string") {
    const text = value.trim();
    if (/^[+-]?\d+(_\d+)*$/.test(text)) return Number(text.replace(/_/g, "")) || 0;
    throw pyError("ValueError", `invalid literal for int() with base 10: ${repr(value)}`);
  }
  throw pyError(
    "TypeError",
    `int() argument must be a string, a bytes-like object or a real number, not '${typeOf(value)}'`,
  );
}

/** Python `float()`. */
export function pyFloat(value = 0) {
  if (isNum(value)) return Number(value);
  if (typeof value === "string") {
    const text = value.trim().toLowerCase().replace(/^([+-]?)infinity$/, "$1inf");
    if (/^[+-]?inf$/.test(text)) return text.startsWith("-") ? -Infinity : Infinity;
    if (/^[+-]?nan$/.test(text)) return NaN;
    const digits = "\\d+(_\\d+)*";
    const number = new RegExp(
      `^[+-]?((${digits})(\\.(${digits})?)?|\\.(${digits}))(e[+-]?${digits})?$`,
    );
    if (number.test(text)) return Number(text.replace(/_/g, ""));
    throw pyError("ValueError", `could not convert string to float: ${repr(value)}`);
  }
  throw pyError(
    "TypeError",
    `float() argument must be a string or a real number, not '${typeOf(value)}'`,
  );
}

/** Python `any()`. A generator is read only until the answer is known. */
export function pyAny(iterable) {
  if (isIterator(iterable)) return seek(iterable, truthy);
  return toList(iterable).some(truthy);
}

/** Python `all()`. */
export function pyAll(iterable) {
  if (isIterator(iterable)) return !seek(iterable, (item) => !truthy(item));
  return toList(iterable).every(truthy);
}

// Methods. The receiver comes first: `text.upper()` is `pyUpper(text)`.

function receiver(value, kind, method) {
  const ok = kind === "str" ? typeof value === "string" : kind === "set" ? isSet(value) : isDict(value);
  if (!ok) {
    throw pyError("AttributeError", `'${typeOf(value)}' object has no attribute '${method}'`);
  }
  return value;
}

function strArg(value, method) {
  if (typeof value !== "string") {
    throw pyError("TypeError", `${method} arg must be None or str`);
  }
  return value;
}

/** `str.upper()`. */
export function pyUpper(text) {
  return receiver(text, "str", "upper").toUpperCase();
}

/** `str.lower()`. */
export function pyLower(text) {
  return receiver(text, "str", "lower").toLowerCase();
}

const WHITESPACE = " \t\n\r\x0b\x0c\x1c\x1d\x1e\x1f\x85\xa0              　";

function stripChars(text, chars, method, start, end) {
  receiver(text, "str", method);
  const set = chars === undefined || chars === null ? WHITESPACE : strArg(chars, method);
  let i = 0;
  let j = text.length;
  if (start) while (i < j && set.includes(text[i])) i++;
  if (end) while (j > i && set.includes(text[j - 1])) j--;
  return text.slice(i, j);
}

/** `str.strip()`. */
export function pyStrip(text, chars) {
  return stripChars(text, chars, "strip", true, true);
}

/** `str.lstrip()`. */
export function pyLstrip(text, chars) {
  return stripChars(text, chars, "lstrip", true, false);
}

/** `str.rstrip()`. */
export function pyRstrip(text, chars) {
  return stripChars(text, chars, "rstrip", false, true);
}

/** `str.capitalize()`: the first letter upper case, the rest lower. */
export function pyCapitalize(text) {
  receiver(text, "str", "capitalize");
  return text.slice(0, 1).toUpperCase() + text.slice(1).toLowerCase();
}

/** `str.title()`: each run of letters starts upper case, as in Python. */
export function pyTitle(text) {
  return receiver(text, "str", "title").replace(
    /\p{L}+/gu,
    (word) => word[0].toUpperCase() + word.slice(1).toLowerCase(),
  );
}

/** `str.split()`: on whitespace by default, dropping empty parts. */
export function pySplit(text, separator = null, limit = -1) {
  // `pattern.split(text)`: a compiled pattern's split.
  if (isRecord(text)) return pyMethod(text, "split", [...arguments].slice(1), {}); // record hook
  receiver(text, "str", "split");
  limit = integer(limit);
  if (separator === null || separator === undefined) {
    const parts = [];
    let rest = text.replace(/^\s+/, "");
    while (rest !== "") {
      if (limit >= 0 && parts.length === limit) {
        parts.push(rest);
        break;
      }
      const match = /\s+/.exec(rest);
      if (!match) {
        parts.push(rest);
        break;
      }
      parts.push(rest.slice(0, match.index));
      rest = rest.slice(match.index + match[0].length);
    }
    return parts;
  }
  separator = strArg(separator, "split");
  if (separator === "") throw pyError("ValueError", "empty separator");
  const parts = text.split(separator);
  if (limit < 0 || parts.length <= limit + 1) return parts;
  return [...parts.slice(0, limit), parts.slice(limit).join(separator)];
}

/** `str.join()`: every item must already be a string. */
export function pyJoin(separator, iterable) {
  receiver(separator, "str", "join");
  const items = toList(iterable);
  items.forEach((item, i) => {
    if (typeof item !== "string") {
      throw pyError(
        "TypeError",
        `sequence item ${i}: expected str instance, ${typeOf(item)} found`,
      );
    }
  });
  return items.join(separator);
}

/** `str.replace()`, optionally only the first `count` times. */
export function pyReplace(text, old, replacement, count = -1) {
  // `day.replace(2025, 6)`: a date's replace, given by position.
  if (isRecord(text)) return pyMethod(text, "replace", [...arguments].slice(1), {}); // record hook
  receiver(text, "str", "replace");
  strArg(old, "replace");
  strArg(replacement, "replace");
  count = integer(count);
  const parts = text.split(old);
  if (old === "") {
    // Python inserts between every character, and at both ends.
    const chars = [...text];
    const slots = count < 0 ? chars.length + 1 : Math.min(count, chars.length + 1);
    let out = "";
    for (let i = 0; i <= chars.length; i++) {
      if (i < slots) out += replacement;
      if (i < chars.length) out += chars[i];
    }
    return out;
  }
  if (count < 0 || parts.length - 1 <= count) return parts.join(replacement);
  return parts.slice(0, count + 1).join(replacement) + old + parts.slice(count + 1).join(old);
}

function affixes(value, method) {
  // Not called `list`: the release bundler would take that for the runtime's `list`.
  const wanted = Array.isArray(value) ? value : [value];
  return wanted.map((item) => {
    if (typeof item !== "string") {
      throw pyError(
        "TypeError",
        `${method} first arg must be str or a tuple of str, not ${typeOf(item)}`,
      );
    }
    return item;
  });
}

/** `str.startswith()`, with one prefix or a list of them. */
export function pyStartswith(text, prefix) {
  receiver(text, "str", "startswith");
  return affixes(prefix, "startswith").some((item) => text.startsWith(item));
}

/** `str.endswith()`, with one suffix or a list of them. */
export function pyEndswith(text, suffix) {
  receiver(text, "str", "endswith");
  return affixes(suffix, "endswith").some((item) => text.endsWith(item));
}

/** `str.find()`: the position, or -1. */
export function pyFind(text, part, start, end) {
  receiver(text, "str", "find");
  strArg(part, "find");
  if (start === undefined && end === undefined) return text.indexOf(part);
  const area = strArea(text, start, end, part);
  const at = area ? area.part.indexOf(part) : -1;
  return at < 0 ? -1 : area.from + at;
}

/** `str.zfill()`: pads with zeros after any sign. */
export function pyZfill(text, width) {
  receiver(text, "str", "zfill");
  width = integer(width);
  if (text.length >= width) return text;
  const sign = text[0] === "+" || text[0] === "-" ? text[0] : "";
  return sign + "0".repeat(width - text.length) + text.slice(sign.length);
}

/** `str.isdigit()`. */
export function pyIsdigit(text) {
  return /^\p{Nd}+$/u.test(receiver(text, "str", "isdigit"));
}

// More of str's methods. Positions count UTF-16 units, as `len()` and
// slicing do, so `text[:text.find(x)]` holds for any text; widths count
// characters, as `format()`'s do.

/** Python's bounds for `start` and `end`: negative counts from the end. */
function strBounds(length, start, end) {
  const at = (value, fallback) => {
    if (value === undefined || value === null) return fallback;
    const n = integer(value);
    return n < 0 ? Math.max(0, length + n) : n;
  };
  return [at(start, 0), Math.min(at(end, length), length)];
}

/** `text[start:end]` and where it begins, to look for `sub` in; null when `sub` can't fit, as in CPython. */
function strArea(text, start, end, sub) {
  const [from, to] = strBounds(text.length, start, end);
  return to - from < sub.length ? null : { from, part: text.slice(from, to) };
}

/** `str.rfind()`: the last position, or -1. */
export function pyRfind(text, sub, start, end) {
  receiver(text, "str", "rfind");
  const area = strArea(text, start, end, strArg(sub, "rfind"));
  const at = area ? area.part.lastIndexOf(sub) : -1;
  return at < 0 ? -1 : area.from + at;
}

/** `str.index()` and `list.index()`: the first position, or ValueError. */
export function pyIndex(value, item, start, end) {
  if (Array.isArray(value)) {
    const [from, to] = strBounds(value.length, start, end);
    for (let i = from; i < to; i++) if (eq(value[i], item)) return i;
    const kind = isTuple(value) ? "tuple" : "list";
    throw pyError("ValueError", `${kind}.index(x): x not in ${kind}`);
  }
  receiver(value, "str", "index");
  const area = strArea(value, start, end, strArg(item, "index"));
  const at = area ? area.part.indexOf(item) : -1;
  if (at < 0) throw pyError("ValueError", "substring not found");
  return area.from + at;
}

/** `str.rindex()`: the last position, or ValueError. */
export function pyRindex(text, sub, start, end) {
  const at = pyRfind(text, sub, start, end);
  if (at < 0) throw pyError("ValueError", "substring not found");
  return at;
}

/** `str.count()` of a part, not overlapping, and `list.count()` of an item. */
export function pyCount(value, item, start, end) {
  if (Array.isArray(value)) return value.filter((x) => eq(x, item)).length;
  receiver(value, "str", "count");
  const area = strArea(value, start, end, strArg(item, "count"));
  if (!area) return 0;
  if (item === "") return [...area.part].length + 1;
  return area.part.split(item).length - 1;
}

/** `str.partition()`: before, the separator, after; or the text and two empties. */
export function pyPartition(text, sep) {
  receiver(text, "str", "partition");
  if (typeof sep !== "string") throw pyError("TypeError", `must be str, not ${typeOf(sep)}`);
  if (sep === "") throw pyError("ValueError", "empty separator");
  const at = text.indexOf(sep);
  return at < 0 ? tuple([text, "", ""]) : tuple([text.slice(0, at), sep, text.slice(at + sep.length)]);
}

/** `str.rpartition()`: at the last separator; or two empties and the text. */
export function pyRpartition(text, sep) {
  receiver(text, "str", "rpartition");
  if (typeof sep !== "string") throw pyError("TypeError", `must be str, not ${typeOf(sep)}`);
  if (sep === "") throw pyError("ValueError", "empty separator");
  const at = text.lastIndexOf(sep);
  return at < 0 ? tuple(["", "", text]) : tuple([text.slice(0, at), sep, text.slice(at + sep.length)]);
}

/** `str.rsplit()`: as `split()`, with the most splits taken from the right. */
export function pyRsplit(text, separator = null, limit = -1) {
  receiver(text, "str", "rsplit");
  limit = integer(limit);
  if (separator === null || separator === undefined) {
    const parts = [];
    let rest = text.replace(/\s+$/, "");
    while (rest !== "") {
      // Past the limit, the rest is one part, its leading space kept.
      if (limit >= 0 && parts.length === limit) {
        parts.push(rest);
        break;
      }
      const gap = /\s+(?=\S*$)/.exec(rest);
      if (!gap) {
        parts.push(rest);
        break;
      }
      parts.push(rest.slice(gap.index + gap[0].length));
      rest = rest.slice(0, gap.index);
    }
    return parts.reverse();
  }
  separator = strArg(separator, "rsplit");
  if (separator === "") throw pyError("ValueError", "empty separator");
  const parts = text.split(separator);
  if (limit < 0 || parts.length <= limit + 1) return parts;
  const kept = parts.length - limit;
  return [parts.slice(0, kept).join(separator), ...parts.slice(kept)];
}

/** `str.splitlines()`, at every line boundary Python knows. */
export function pySplitlines(text, keepends = false) {
  receiver(text, "str", "splitlines");
  const keep = truthy(keepends);
  const lines = [];
  let last = 0;
  for (const end of text.matchAll(/\r\n|[\n\r\x0b\x0c\x1c\x1d\x1e\x85\u2028\u2029]/g)) {
    lines.push(text.slice(last, end.index + (keep ? end[0].length : 0)));
    last = end.index + end[0].length;
  }
  if (last < text.length) lines.push(text.slice(last));
  return lines;
}

/** `str.removeprefix()`. */
export function pyRemoveprefix(text, prefix) {
  receiver(text, "str", "removeprefix");
  if (typeof prefix !== "string") {
    throw pyError("TypeError", `removeprefix() argument must be str, not ${typeOf(prefix)}`);
  }
  return prefix !== "" && text.startsWith(prefix) ? text.slice(prefix.length) : text;
}

/** `str.removesuffix()`. */
export function pyRemovesuffix(text, suffix) {
  receiver(text, "str", "removesuffix");
  if (typeof suffix !== "string") {
    throw pyError("TypeError", `removesuffix() argument must be str, not ${typeOf(suffix)}`);
  }
  return suffix !== "" && text.endsWith(suffix) ? text.slice(0, -suffix.length) : text;
}

const strCharacters = (pattern) => (text, method) => pattern.test(receiver(text, "str", method));

/** `str.isalpha()`, `isalnum()`, `isdecimal()`, `isspace()`. `isnumeric()`
 * takes Unicode's numbers; Python also counts some CJK ideographs, as `一`. */
const strIsAlpha = strCharacters(/^\p{L}+$/u);
const strIsAlnum = strCharacters(/^[\p{L}\p{N}]+$/u);
const strIsDecimal = strCharacters(/^\p{Nd}+$/u);
const strIsNumeric = strCharacters(/^\p{N}+$/u);
export const pyIsalpha = (text) => strIsAlpha(text, "isalpha");
export const pyIsalnum = (text) => strIsAlnum(text, "isalnum");
export const pyIsdecimal = (text) => strIsDecimal(text, "isdecimal");
export const pyIsnumeric = (text) => strIsNumeric(text, "isnumeric");
export function pyIsspace(text) {
  receiver(text, "str", "isspace");
  return text !== "" && [...text].every((c) => WHITESPACE.includes(c));
}

const CASED_UPPER = /\p{Uppercase}/u;
const CASED_LOWER = /\p{Lowercase}/u;
const CASED_TITLE = /\p{Lt}/u;

/** `str.isupper()`: a cased character, and none lower case. */
export function pyIsupper(text) {
  receiver(text, "str", "isupper");
  return CASED_UPPER.test(text) && !CASED_LOWER.test(text) && !CASED_TITLE.test(text);
}

/** `str.islower()`: a cased character, and none upper case. */
export function pyIslower(text) {
  receiver(text, "str", "islower");
  return CASED_LOWER.test(text) && !CASED_UPPER.test(text) && !CASED_TITLE.test(text);
}

/** `str.istitle()`: each word starts upper case, and goes on lower case. */
export function pyIstitle(text) {
  receiver(text, "str", "istitle");
  let cased = false;
  let previous = false;
  for (const c of text) {
    if (CASED_UPPER.test(c) || CASED_TITLE.test(c)) {
      if (previous) return false;
      previous = cased = true;
    } else if (CASED_LOWER.test(c)) {
      if (!previous) return false;
      previous = cased = true;
    } else {
      previous = false;
    }
  }
  return cased;
}

/** `str.swapcase()`: upper case to lower, lower to upper. */
export function pySwapcase(text) {
  receiver(text, "str", "swapcase");
  let out = "";
  for (const c of text) out += CASED_UPPER.test(c) ? c.toLowerCase() : CASED_LOWER.test(c) ? c.toUpperCase() : c;
  return out;
}

/** `str.casefold()`: lower case for comparing, `ß` as `ss`. */
export function pyCasefold(text) {
  receiver(text, "str", "casefold");
  let out = "";
  for (const c of text) out += c.toUpperCase().toLowerCase();
  return out;
}

function strPadded(text, width, fill, method, side) {
  receiver(text, "str", method);
  if (typeof fill !== "string") {
    throw pyError("TypeError", `The fill character must be a unicode character, not ${typeOf(fill)}`);
  }
  if ([...fill].length !== 1) throw pyError("TypeError", "The fill character must be exactly one character long");
  width = integer(width);
  const room = width - [...text].length;
  if (room <= 0) return text;
  // Python's centring: the odd space goes left when the width is odd.
  const left = side === "left" ? 0 : side === "right" ? room : Math.floor(room / 2) + (room & width & 1);
  return fill.repeat(left) + text + fill.repeat(room - left);
}

/** `str.center()`, `ljust()` and `rjust()`, with an optional fill character. */
export const pyCenter = (text, width, fill = " ") => strPadded(text, width, fill, "center", "center");
export const pyLjust = (text, width, fill = " ") => strPadded(text, width, fill, "ljust", "left");
export const pyRjust = (text, width, fill = " ") => strPadded(text, width, fill, "rjust", "right");

/** `str.format()`: `{}`, `{0}`, `{name}`, `{0[key]}`, `{x.field}`, `!r`, `:spec`. */
export function pyStrFormat(template, args, kwargs) {
  receiver(template, "str", "format");
  let next = 0;
  let numbering = null;
  const field = (name) => {
    const [, first, rest] = /^([^.[]*)(.*)$/s.exec(name);
    let value;
    if (first === "" || /^\d+$/.test(first)) {
      const mode = first === "" ? "automatic" : "manual";
      if (numbering && numbering !== mode) {
        throw pyError(
          "ValueError",
          mode === "automatic"
            ? "cannot switch from manual field specification to automatic field numbering"
            : "cannot switch from automatic field numbering to manual field specification",
        );
      }
      numbering = mode;
      const at = first === "" ? next++ : Number(first);
      if (at >= args.length) {
        throw pyError("IndexError", `Replacement index ${at} out of range for positional args tuple`);
      }
      value = args[at];
    } else {
      if (!Object.hasOwn(kwargs, first)) throw pyError("KeyError", repr(first));
      value = kwargs[first];
    }
    for (const [, member, key] of rest.matchAll(/\.([^.[]+)|\[([^\]]*)\]/g)) {
      value = member !== undefined ? pyAttr(value, member) : pyAt(value, /^\d+$/.test(key) ? Number(key) : key);
    }
    return value;
  };
  return template.replace(/\{\{|\}\}|\{((?:[^{}]|\{[^{}]*\})*)\}|[{}]/g, (whole, inside) => {
    if (whole === "{{") return "{";
    if (whole === "}}") return "}";
    if (inside === undefined) throw pyError("ValueError", `Single '${whole}' encountered in format string`);
    const [, name, conversion, spec = ""] = /^([^!:]*)(?:!(.))?(?::(.*))?$/s.exec(inside);
    if (conversion !== undefined && !"rsa".includes(conversion)) {
      throw pyError("ValueError", `Unknown conversion specifier ${conversion}`);
    }
    const value = field(name);
    // `{:{width}}`: a spec may take its parts from the arguments too.
    const fullSpec = spec.replace(/\{([^{}]*)\}/g, (_, inner) => str(field(inner)));
    return pyFormat(conversion === "s" ? str(value) : value, fullSpec, conversion === "r" || conversion === "a");
  });
}

/** `list.copy()` and `dict.copy()`: a new one, holding the same items. */
export function pyCopy(value) {
  if (value instanceof PyDeque) return dequeOf(value, value.maxlen); // hook for pyColDeque
  if (Array.isArray(value) && !isTuple(value)) return [...value];
  if (isDict(value)) return { ...value };
  if (isSet(value)) return pySetOf(value.values());
  throw pyError("AttributeError", `'${typeOf(value)}' object has no attribute 'copy'`);
}

/** `dict.get()`: the value, or `default` (None) when the key is missing. */
export function pyGet(dict, key, fallback = null) {
  receiver(dict, "dict", "get");
  const name = keyName(key);
  return Object.hasOwn(dict, name) ? dict[name] : fallback;
}

/** `dict.keys()`, as a list. */
export function pyKeys(dict) {
  return dictKeys(receiver(dict, "dict", "keys"));
}

/** `dict.values()`, as a list. */
export function pyValues(dict) {
  return Object.values(receiver(dict, "dict", "values"));
}

/** `dict.items()`, as a list of `[key, value]` pairs. */
export function pyItems(dict) {
  return dictEntries(receiver(dict, "dict", "items")).map(tuple);
}

// --- urllib.parse ------------------------------------------------------------
//
// `from urllib.parse import quote, quote_plus, urlencode`, as CPython's
// urllib/parse.py does them. JavaScript's encodeURIComponent is not used: it
// leaves ! ' ( ) * as they are, and Python encodes them.

/** The characters `quote()` never encodes. */
const URL_SAFE = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.-~";

/** `urllib.parse.quote()`: the text's UTF-8 bytes, each one percent-encoded unless it is safe. */
export function pyQuote(text, safe = "/") {
  if (typeof text !== "string") throw pyError("TypeError", "quote_from_bytes() expected bytes");
  if (text === "") return text;
  // A lone surrogate has no UTF-8 bytes: Python refuses it, where TextEncoder would write U+FFFD.
  const lone = text.match(/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/);
  if (lone) {
    throw pyError(
      "UnicodeEncodeError",
      `'utf-8' codec can't encode character '\\u${lone[0].charCodeAt(0).toString(16)}' in position ${lone.index}: surrogates not allowed`,
    );
  }
  if (typeof safe !== "string") throw pyError("TypeError", `'${typeOf(safe)}' object is not iterable`);
  // Python drops the characters of `safe` that aren't ASCII.
  const keep = URL_SAFE + [...safe].filter((c) => c < "\x80").join("");
  let out = "";
  for (const byte of new TextEncoder().encode(text)) {
    const c = String.fromCharCode(byte);
    out += byte < 0x80 && keep.includes(c) ? c : "%" + byte.toString(16).toUpperCase().padStart(2, "0");
  }
  return out;
}

/** `urllib.parse.quote_plus()`: `quote()`, with spaces as `+`, for a query string. */
export function pyQuotePlus(text, safe = "") {
  if (typeof text === "string" && !text.includes(" ")) return pyQuote(text, safe);
  if (typeof safe !== "string") {
    throw pyError("TypeError", `unsupported operand type(s) for +: '${typeOf(safe)}' and 'bytes'`);
  }
  return pyQuote(text, safe + " ").replaceAll(" ", "+");
}

/**
 * `urllib.parse.urlencode()`: a dict, or a list of pairs, as `key=value&...`, each side
 * `str()`-ed and encoded with `quote_plus()`. With `doseq`, a list value gives one pair per item.
 */
export function pyUrlencode(query, doseq = false, safe = "") {
  let pairs;
  if (isDict(query)) {
    pairs = dictEntries(query);
  } else {
    // Python takes any sequence whose first item is a tuple; a tuple arrives here as a list.
    let valid;
    try {
      valid = len(query) === 0 || Array.isArray(pyAt(query, 0));
    } catch {
      valid = false;
    }
    if (!valid) throw pyError("TypeError", "not a valid non-string sequence or mapping object");
    pairs = toList(query).map((pair) => {
      const items = toList(pair);
      if (items.length !== 2) {
        throw pyError(
          "ValueError",
          items.length < 2
            ? `not enough values to unpack (expected 2, got ${items.length})`
            : `too many values to unpack (expected 2, got ${items.length})`,
        );
      }
      return items;
    });
  }
  const encode = (value) => pyQuotePlus(str(value), safe);
  const out = [];
  for (const [key, value] of pairs) {
    const k = encode(key);
    if (!truthy(doseq) || typeof value === "string") {
      out.push(k + "=" + encode(value));
      continue;
    }
    // With doseq, anything with a len() is a sequence of values; anything else is one.
    let items;
    try {
      len(value);
      items = toList(value);
    } catch {
      items = [value];
    }
    for (const item of items) out.push(k + "=" + encode(item));
  }
  return out.join("&");
}

// --- math --------------------------------------------------------------------
//
// `import math`, as CPython's mathmodule.c does it: the same answers, and the
// same errors with the same messages. Numbers are JavaScript's: whole floats
// are indistinguishable from ints, and ints past 2**53 are not exact.

/** A float as Python's `repr()` writes it, for messages: `-1.0`, `1e-05`, `inf`. */
function mathFloatText(x) {
  if (Number.isNaN(x)) return "nan";
  if (!Number.isFinite(x)) return x > 0 ? "inf" : "-inf";
  if (x === 0) return Object.is(x, -0) ? "-0.0" : "0.0";
  const [mantissa, power] = x.toExponential().split("e");
  const exponent = Number(power);
  if (exponent < -4 || exponent >= 16) {
    return `${mantissa}e${exponent < 0 ? "-" : "+"}${String(Math.abs(exponent)).padStart(2, "0")}`;
  }
  const text = String(x);
  return text.includes(".") ? text : text + ".0";
}

/** A math function's number: an int, float or bool, else Python's TypeError. */
function mathReal(value) {
  if (!isNum(value)) throw pyError("TypeError", `must be real number, not ${typeOf(value)}`);
  return Number(value);
}

/** A whole number from a float, as `floor()` and friends give one. */
function mathWhole(x) {
  if (Number.isNaN(x)) throw pyError("ValueError", "cannot convert float NaN to integer");
  if (!Number.isFinite(x)) throw pyError("OverflowError", "cannot convert float infinity to integer");
  return x || 0;
}

/** A result that overflowed from finite arguments: Python's OverflowError. */
function mathRanged(result, ...args) {
  if (!Number.isFinite(result) && !Number.isNaN(result) && args.every(Number.isFinite)) {
    throw pyError("OverflowError", "math range error");
  }
  return result;
}

const mathDomain = () => pyError("ValueError", "math domain error");

/** `math.ceil()`. */
export function pyMathCeil(x) {
  return mathWhole(Math.ceil(mathReal(x)));
}

/** `math.floor()`. */
export function pyMathFloor(x) {
  return mathWhole(Math.floor(mathReal(x)));
}

/** `math.trunc()`. */
export function pyMathTrunc(x) {
  if (!isNum(x)) throw pyError("TypeError", `type ${typeOf(x)} doesn't define __trunc__ method`);
  return mathWhole(Math.trunc(Number(x)));
}

/** `math.fabs()`. */
export function pyMathFabs(x) {
  return Math.abs(mathReal(x));
}

/** `math.copysign()`. */
export function pyMathCopysign(x, y) {
  const [magnitude, sign] = [Math.abs(mathReal(x)), mathReal(y)];
  return sign < 0 || Object.is(sign, -0) ? -magnitude : magnitude;
}

/** `math.fmod()`: C's remainder, with the sign of `x`, unlike `%`. */
export function pyMathFmod(x, y) {
  [x, y] = [mathReal(x), mathReal(y)];
  if ((!Number.isFinite(x) && !Number.isNaN(x) && Number.isFinite(y)) || (y === 0 && !Number.isNaN(x))) {
    throw mathDomain();
  }
  return x % y;
}

/** `math.isfinite()`, `math.isinf()`, `math.isnan()`. */
export function pyMathIsfinite(x) {
  return Number.isFinite(mathReal(x));
}
export function pyMathIsinf(x) {
  x = mathReal(x);
  return !Number.isFinite(x) && !Number.isNaN(x);
}
export function pyMathIsnan(x) {
  return Number.isNaN(mathReal(x));
}

/** `math.isclose(a, b, *, rel_tol=1e-09, abs_tol=0.0)`. */
export function pyMathIsclose(a, b, relTol = 1e-9, absTol = 0) {
  [a, b, relTol, absTol] = [mathReal(a), mathReal(b), mathReal(relTol), mathReal(absTol)];
  if (relTol < 0 || absTol < 0) throw pyError("ValueError", "tolerances must be non-negative");
  if (a === b) return true;
  if (!Number.isFinite(a) || !Number.isFinite(b)) return false;
  const diff = Math.abs(b - a);
  return diff <= Math.abs(relTol * b) || diff <= Math.abs(relTol * a) || diff <= absTol;
}

/** `math.gcd(*integers)`. */
export function pyMathGcd(...numbers) {
  let result = 0;
  for (const number of numbers) {
    let [a, b] = [Math.abs(result), Math.abs(integer(number))];
    while (b) [a, b] = [b, a % b];
    result = a;
  }
  return result;
}

/** `math.lcm(*integers)`. */
export function pyMathLcm(...numbers) {
  let result = 1;
  for (const number of numbers) {
    const n = Math.abs(integer(number));
    result = result === 0 || n === 0 ? 0 : (result / pyMathGcd(result, n)) * n;
  }
  return result;
}

/** `math.factorial()`. */
export function pyMathFactorial(n) {
  n = integer(n);
  if (n < 0) throw pyError("ValueError", "factorial() not defined for negative values");
  let result = 1;
  for (let i = 2; i <= n; i++) result *= i;
  return result;
}

/** `math.comb()`. */
export function pyMathComb(n, k) {
  [n, k] = [integer(n), integer(k)];
  if (n < 0) throw pyError("ValueError", "n must be a non-negative integer");
  if (k < 0) throw pyError("ValueError", "k must be a non-negative integer");
  if (k > n) return 0;
  k = Math.min(k, n - k);
  let result = 1;
  // Each step's result is itself a binomial coefficient, so the division is exact.
  for (let i = 1; i <= k; i++) result = (result * (n - k + i)) / i;
  return result;
}

/** `math.perm(n, k=None)`. */
export function pyMathPerm(n, k = null) {
  if (k === null) return pyMathFactorial(n);
  [n, k] = [integer(n), integer(k)];
  if (n < 0) throw pyError("ValueError", "n must be a non-negative integer");
  if (k < 0) throw pyError("ValueError", "k must be a non-negative integer");
  if (k > n) return 0;
  let result = 1;
  for (let i = n - k + 1; i <= n; i++) result *= i;
  return result;
}

/** `math.isqrt()`: the largest whole number whose square is at most `n`. */
export function pyMathIsqrt(n) {
  n = integer(n);
  if (n < 0) throw pyError("ValueError", "isqrt() argument must be nonnegative");
  let root = Math.floor(Math.sqrt(n));
  while (root * root > n) root--;
  while ((root + 1) * (root + 1) <= n) root++;
  return root;
}

/** `math.prod(iterable, *, start=1)`: Python's `*` along it. */
export function pyMathProd(iterable, start = 1) {
  let result = start;
  for (const item of toList(iterable)) result = pyMul(result, item);
  return result;
}

/** `math.hypot(*coordinates)`. */
export function pyMathHypot(...coordinates) {
  const values = coordinates.map(mathReal);
  if (values.some((x) => !Number.isFinite(x) && !Number.isNaN(x))) return Infinity;
  return Math.hypot(...values);
}

/** `math.dist(p, q)`: the distance between two points. */
export function pyMathDist(p, q) {
  const [a, b] = [[...toList(p)], [...toList(q)]];
  if (a.length !== b.length) {
    throw pyError("ValueError", "both points must have the same number of dimensions");
  }
  return pyMathHypot(...a.map((x, i) => mathReal(x) - mathReal(b[i])));
}

/** `math.sqrt()`. */
export function pyMathSqrt(x) {
  x = mathReal(x);
  if (x < 0) throw pyError("ValueError", `expected a nonnegative input, got ${mathFloatText(x)}`);
  return Math.sqrt(x);
}

/** `math.cbrt()`. */
export function pyMathCbrt(x) {
  return Math.cbrt(mathReal(x));
}

/** `math.exp()`, `math.exp2()`, `math.expm1()`. */
export function pyMathExp(x) {
  x = mathReal(x);
  return mathRanged(Math.exp(x), x);
}
export function pyMathExp2(x) {
  x = mathReal(x);
  return mathRanged(2 ** x, x);
}
export function pyMathExpm1(x) {
  x = mathReal(x);
  return mathRanged(Math.expm1(x), x);
}

/** A logarithm's argument: positive, else Python's ValueError. */
function mathPositive(x) {
  x = mathReal(x);
  if (x <= 0) throw pyError("ValueError", "expected a positive input");
  return x;
}

/** `math.log(x, base=e)`. */
export function pyMathLog(x, base = null) {
  const number = Math.log(mathPositive(x));
  if (base === null) return number;
  const divisor = Math.log(mathPositive(base));
  if (divisor === 0) throw pyError("ZeroDivisionError", "division by zero");
  return number / divisor;
}

/** `math.log2()`, `math.log10()`, `math.log1p()`. */
export function pyMathLog2(x) {
  return Math.log2(mathPositive(x));
}
export function pyMathLog10(x) {
  return Math.log10(mathPositive(x));
}
export function pyMathLog1p(x) {
  x = mathReal(x);
  if (x <= -1) throw pyError("ValueError", `expected argument value > -1, got ${mathFloatText(x)}`);
  return Math.log1p(x);
}

/** `math.pow()`: always a float, with C's special cases, unlike `**`. */
export function pyMathPow(x, y) {
  [x, y] = [mathReal(x), mathReal(y)];
  if (y === 0 || x === 1 || (x === -1 && !Number.isFinite(y) && !Number.isNaN(y))) return 1;
  if (Number.isFinite(x) && Number.isFinite(y)) {
    if ((x === 0 && y < 0) || (x < 0 && !Number.isInteger(y))) throw mathDomain();
  }
  return mathRanged(x ** y, x, y);
}

/** A trigonometric function's argument: finite, else Python's ValueError. */
function mathFinite(x) {
  x = mathReal(x);
  if (!Number.isFinite(x) && !Number.isNaN(x)) {
    throw pyError("ValueError", `expected a finite input, got ${mathFloatText(x)}`);
  }
  return x;
}

/** An inverse sine or cosine's argument: from -1 to 1. */
function mathUnit(x) {
  x = mathReal(x);
  if (Math.abs(x) > 1) {
    throw pyError("ValueError", `expected a number in range from -1 up to 1, got ${mathFloatText(x)}`);
  }
  return x;
}

/** `math.sin()` and the rest of the trigonometric and hyperbolic functions. */
export function pyMathSin(x) {
  return Math.sin(mathFinite(x));
}
export function pyMathCos(x) {
  return Math.cos(mathFinite(x));
}
export function pyMathTan(x) {
  return Math.tan(mathFinite(x));
}
export function pyMathAsin(x) {
  return Math.asin(mathUnit(x));
}
export function pyMathAcos(x) {
  return Math.acos(mathUnit(x));
}
export function pyMathAtan(x) {
  return Math.atan(mathReal(x));
}
export function pyMathAtan2(y, x) {
  return Math.atan2(mathReal(y), mathReal(x));
}
export function pyMathSinh(x) {
  x = mathReal(x);
  return mathRanged(Math.sinh(x), x);
}
export function pyMathCosh(x) {
  x = mathReal(x);
  return mathRanged(Math.cosh(x), x);
}
export function pyMathTanh(x) {
  return Math.tanh(mathReal(x));
}
export function pyMathAsinh(x) {
  return Math.asinh(mathReal(x));
}
export function pyMathAcosh(x) {
  x = mathReal(x);
  if (x < 1) throw pyError("ValueError", `expected argument value not less than 1, got ${mathFloatText(x)}`);
  return Math.acosh(x);
}
export function pyMathAtanh(x) {
  x = mathReal(x);
  if (Math.abs(x) >= 1) throw pyError("ValueError", `expected a number between -1 and 1, got ${mathFloatText(x)}`);
  return Math.atanh(x);
}

/** `math.degrees()` and `math.radians()`, with CPython's constants. */
export function pyMathDegrees(x) {
  return mathReal(x) * (180 / Math.PI);
}
export function pyMathRadians(x) {
  return mathReal(x) * (Math.PI / 180);
}

// --- random ------------------------------------------------------------------
//
// `import random`, as CPython does it: the same Mersenne Twister, seeded the
// same way, and the same algorithms on top of it, so `random.seed(42)` then
// `random.randint(1, 6)` gives what CPython gives. Unseeded, it starts from
// the browser's crypto randomness, as CPython starts from the system's.

/** The generator's 624 words, and the next one to use; made on first use. */
let randomState = null;
let randomNext = 624;

/** CPython's `init_genrand` and `init_by_array`: the state from a key of 32-bit words. */
function randomInit(key) {
  const mt = new Uint32Array(624);
  mt[0] = 19650218;
  for (let i = 1; i < 624; i++) mt[i] = Math.imul(1812433253, mt[i - 1] ^ (mt[i - 1] >>> 30)) + i;
  let [i, j] = [1, 0];
  for (let k = Math.max(624, key.length); k; k--) {
    mt[i] = (mt[i] ^ Math.imul(mt[i - 1] ^ (mt[i - 1] >>> 30), 1664525)) + key[j] + j;
    i++;
    j++;
    if (i >= 624) [mt[0], i] = [mt[623], 1];
    if (j >= key.length) j = 0;
  }
  for (let k = 623; k; k--) {
    mt[i] = (mt[i] ^ Math.imul(mt[i - 1] ^ (mt[i - 1] >>> 30), 1566083941)) - i;
    i++;
    if (i >= 624) [mt[0], i] = [mt[623], 1];
  }
  mt[0] = 0x80000000;
  randomState = mt;
  randomNext = 624;
}

/** The next 32 random bits: CPython's `genrand_uint32`. */
function randomWord() {
  if (!randomState) randomInit(crypto.getRandomValues(new Uint32Array(624)));
  const mt = randomState;
  if (randomNext >= 624) {
    for (let k = 0; k < 624; k++) {
      const y = (mt[k] & 0x80000000) | (mt[(k + 1) % 624] & 0x7fffffff);
      mt[k] = mt[(k + 397) % 624] ^ (y >>> 1) ^ (y & 1 ? 0x9908b0df : 0);
    }
    randomNext = 0;
  }
  let y = mt[randomNext++];
  y ^= y >>> 11;
  y ^= (y << 7) & 0x9d2c5680;
  y ^= (y << 15) & 0xefc60000;
  y ^= y >>> 18;
  return y >>> 0;
}

/** `random.seed(a=None)`: an int, all of its bits, or the browser's randomness. */
export function pyRandomSeed(a = null) {
  if (a === null || a === undefined) {
    randomInit(crypto.getRandomValues(new Uint32Array(624)));
    return null;
  }
  if (!isInt(a)) {
    throw pyError("TypeError", `spidder's random.seed() takes an int or None, not ${typeOf(a)}`);
  }
  const n = Math.abs(Number(a));
  const high = Math.floor(n / 4294967296);
  randomInit(high ? [n % 4294967296, high] : [n]);
  return null;
}

/** `random.getrandbits(k)`: a whole number of `k` random bits, low word first. */
export function pyRandomGetrandbits(k) {
  k = integer(k);
  if (k < 0) throw pyError("ValueError", "Cannot convert negative int");
  let [result, scale] = [0, 1];
  for (; k > 0; k -= 32) {
    result += (k < 32 ? randomWord() >>> (32 - k) : randomWord()) * scale;
    scale *= 4294967296;
  }
  return result;
}

/** CPython's `_randbelow`: a random whole number from 0 up to `n`. */
function randomBelow(n) {
  const k = n.toString(2).length;
  let r = pyRandomGetrandbits(k);
  while (r >= n) r = pyRandomGetrandbits(k);
  return r;
}

/** `random.random()`: a float from 0 up to 1, from 53 random bits. */
export function pyRandomRandom() {
  const a = randomWord() >>> 5;
  const b = randomWord() >>> 6;
  return (a * 67108864 + b) / 9007199254740992;
}

/** `random.uniform(a, b)`. */
export function pyRandomUniform(a, b) {
  return pyAdd(a, pyMul(pySub(b, a), pyRandomRandom()));
}

/** `random.randint(a, b)`: both ends included. */
export function pyRandomRandint(a, b) {
  [a, b] = [integer(a), integer(b)];
  if (b < a) throw pyError("ValueError", `empty range in randint(${a}, ${b})`);
  return a + randomBelow(b - a + 1);
}

/** `random.randrange(start, stop=None, step=1)`, as `range()` takes them. */
export function pyRandomRandrange(start, stop = null, step = null) {
  const first = integer(start);
  if (stop === null) {
    if (step !== null) throw pyError("TypeError", "Missing a non-None stop argument");
    if (first > 0) return randomBelow(first);
    throw pyError("ValueError", "empty range for randrange()");
  }
  const width = integer(stop) - first;
  const by = step === null ? 1 : integer(step);
  if (by === 1) {
    if (width > 0) return first + randomBelow(width);
    throw pyError("ValueError", `empty range in randrange(${str(start)}, ${str(stop)})`);
  }
  if (by === 0) throw pyError("ValueError", "zero step for randrange()");
  const n = Math.floor((by > 0 ? width + by - 1 : width + by + 1) / by);
  if (n <= 0) throw pyError("ValueError", `empty range in randrange(${str(start)}, ${str(stop)}, ${str(step)})`);
  return first + by * randomBelow(n);
}

/** `random.choice(seq)`. */
export function pyRandomChoice(seq) {
  const n = len(seq);
  if (!n) throw pyError("IndexError", "Cannot choose from an empty sequence");
  return pyAt(seq, randomBelow(n));
}

/** `random.shuffle(x)`: the list itself, in place. */
export function pyRandomShuffle(x) {
  for (let i = len(x) - 1; i > 0; i--) {
    const j = randomBelow(i + 1);
    [x[i], x[j]] = [x[j], x[i]];
  }
  return null;
}

/** `random.sample(population, k, *, counts=None)`: `k` different picks, in order picked. */
export function pyRandomSample(population, k, counts = null) {
  if (!(Array.isArray(population) || typeof population === "string")) {
    throw pyError("TypeError", "Population must be a sequence.  For dicts or sets, use sorted(d).");
  }
  const n = len(population);
  if (counts === null) return randomSampleOf(n, k, (j) => pyAt(population, j));
  const totals = [];
  let total = 0;
  for (const count of toList(counts)) totals.push((total = pyAdd(total, count)));
  if (totals.length !== n) throw pyError("ValueError", "The number of counts does not match the population");
  totals.pop();
  if (!isInt(total)) throw pyError("TypeError", "Counts must be integers");
  if (total < 0) throw pyError("ValueError", "Counts must be non-negative");
  // CPython samples `range(total)`; positions stand in for it, without making the list.
  return randomSampleOf(total, k, (pick) => pyAt(population, randomBisect(totals, pick, 0, totals.length)));
}

/** CPython's sampling of `k` of positions `0..n`, each turned into an item by `item`. */
function randomSampleOf(n, k, item) {
  if (!isNum(k)) {
    throw pyError("TypeError", `'<=' not supported between instances of 'int' and '${typeOf(k)}'`);
  }
  if (!(0 <= k && k <= n)) throw pyError("ValueError", "Sample larger than population or is negative");
  // CPython goes on to make `[None] * k`.
  if (!isInt(k)) throw pyError("TypeError", `can't multiply sequence by non-int of type '${typeOf(k)}'`);
  k = Number(k);
  const result = [];
  let setsize = 21;
  if (k > 5) setsize += 4 ** Math.ceil(Math.log(k * 3) / Math.log(4));
  if (n <= setsize) {
    const pool = Array.from({ length: n }, (_, i) => i);
    for (let i = 0; i < k; i++) {
      const j = randomBelow(n - i);
      result.push(item(pool[j]));
      pool[j] = pool[n - i - 1];
    }
  } else {
    const selected = new Set();
    for (let i = 0; i < k; i++) {
      let j = randomBelow(n);
      while (selected.has(j)) j = randomBelow(n);
      selected.add(j);
      result.push(item(j));
    }
  }
  return result;
}

/** Python's `bisect.bisect_right` on numbers. */
function randomBisect(sorted, x, low, high) {
  while (low < high) {
    const middle = Math.floor((low + high) / 2);
    if (x < sorted[middle]) high = middle;
    else low = middle + 1;
  }
  return low;
}

/** `random.choices(population, weights=None, *, cum_weights=None, k=1)`: `k` picks, with repeats. */
export function pyRandomChoices(population, weights = null, cumWeights = null, k = 1) {
  const n = len(population);
  if (cumWeights === null) {
    if (weights === null) {
      return Array.from({ length: integer(k) }, () => pyAt(population, Math.floor(pyRandomRandom() * n)));
    }
    if (isInt(weights) && typeof weights !== "boolean") {
      throw pyError("TypeError", `The number of choices must be a keyword argument: k=${weights}`);
    }
    let total = 0;
    cumWeights = toList(weights).map((weight) => (total = pyAdd(total, weight)));
  } else if (weights !== null) {
    throw pyError("TypeError", "Cannot specify both weights and cumulative weights");
  } else {
    cumWeights = [...toList(cumWeights)];
  }
  if (cumWeights.length !== n) throw pyError("ValueError", "The number of weights does not match the population");
  if (!n) throw pyError("IndexError", "list index out of range");
  const total = mathReal(cumWeights[n - 1]);
  if (total <= 0) throw pyError("ValueError", "Total of weights must be greater than zero");
  if (!Number.isFinite(total)) throw pyError("ValueError", "Total of weights must be finite");
  return Array.from({ length: integer(k) }, () =>
    pyAt(population, randomBisect(cumWeights, pyRandomRandom() * total, 0, n - 1)),
  );
}

// --- json --------------------------------------------------------------------
//
// `import json`, as CPython's json package does it: `dumps` writes what
// CPython writes, to the space, escape and digit, and `loads` reads what
// CPython reads, with CPython's errors, line, column and character included.
// JavaScript's JSON is not used: its spacing, escapes and errors differ.

/** A JSON string, escaped as CPython escapes it: with `ensure_ascii`, all but printable ASCII. */
function jsonString(text, ascii) {
  let out = '"';
  for (let i = 0; i < text.length; i++) {
    const char = text[i];
    const code = text.charCodeAt(i);
    if (char === '"' || char === "\\") out += "\\" + char;
    else if (code === 10) out += "\\n";
    else if (code === 13) out += "\\r";
    else if (code === 9) out += "\\t";
    else if (code === 8) out += "\\b";
    else if (code === 12) out += "\\f";
    // A character past U+FFFF is two UTF-16 units, each written as CPython writes the pair.
    else if (code < 0x20 || (ascii && code > 0x7e)) out += "\\u" + code.toString(16).padStart(4, "0");
    else out += char;
  }
  return out + '"';
}

/** A number as CPython's json writes it: an int's digits, or a float's `repr()`. */
/** A dict key as JSON has it: a str; an int, float, bool or None as JSON writes it. Else undefined. */
function jsonKey(key, allowNan) {
  if (typeof key === "string") return key;
  if (key === true || key === false || key === null) return String(key);
  if (typeof key === "number") return jsonNumber(key, allowNan);
  return undefined;
}

function jsonNumber(x, allowNan) {
  if (!Number.isFinite(x)) {
    if (!allowNan) {
      throw pyError("ValueError", `Out of range float values are not JSON compliant: ${mathFloatText(x)}`);
    }
    return Number.isNaN(x) ? "NaN" : x > 0 ? "Infinity" : "-Infinity";
  }
  // Past 1e16, a whole number is a float approximation here; CPython writes floats so from there.
  if (Number.isInteger(x) && Math.abs(x) < 1e16) return String(x);
  return mathFloatText(x);
}

/** `json.dumps(obj, *, skipkeys=False, ensure_ascii=True, allow_nan=True, indent=None, separators=None, sort_keys=False)`. */
export function pyJsonDumps(obj, skipkeys = false, ensureAscii = true, allowNan = true, indent = null, separators = null, sortKeys = false) {
  if (indent !== null && !isNum(indent) && typeof indent !== "string") {
    throw pyError("TypeError", `can't multiply sequence by non-int of type '${typeOf(indent)}'`);
  }
  if (isNum(indent) && !isInt(indent)) {
    throw pyError("TypeError", `can't multiply sequence by non-int of type '${typeOf(indent)}'`);
  }
  const step = indent === null ? null : typeof indent === "string" ? indent : " ".repeat(Math.max(0, Number(indent)));
  let [itemSeparator, keySeparator] = step === null ? [", ", ": "] : [",", ": "];
  if (separators !== null) [itemSeparator, keySeparator] = [...toList(separators)];
  const ascii = truthy(ensureAscii);
  const nan = truthy(allowNan);
  const open = new Set();
  const write = (value, level) => {
    if (typeof value === "string") return jsonString(value, ascii);
    if (value === null || value === undefined) return "null";
    if (value === true) return "true";
    if (value === false) return "false";
    if (typeof value === "number") return jsonNumber(value, nan);
    const list = Array.isArray(value);
    if (!list && !isDict(value)) {
      throw pyError("TypeError", `Object of type ${isRecord(value) ? value[RECORD].short ?? typeOf(value) : typeOf(value)} is not JSON serializable`);
    }
    let entries = list ? value : dictEntries(value);
    if (!entries.length) return list ? "[]" : "{}";
    if (open.has(value)) throw pyError("ValueError", "Circular reference detected");
    open.add(value);
    if (!list && truthy(sortKeys)) entries = sorted(entries, (entry) => entry[0]);
    if (!list) {
      // An int, float, bool or None key is written as JSON writes it, as a str.
      entries = entries.flatMap(([key, item]) => {
        const text = jsonKey(key, nan);
        if (text !== undefined) return [[text, item]];
        if (truthy(skipkeys)) return [];
        throw pyError("TypeError", `keys must be str, int, float, bool or None, not ${typeOf(key)}`);
      });
      if (!entries.length) return "{}";
    }
    const inner = step === null ? "" : "\n" + step.repeat(level + 1);
    const parts = entries.map((entry) =>
      list ? write(entry, level + 1) : jsonString(entry[0], ascii) + keySeparator + write(entry[1], level + 1),
    );
    open.delete(value);
    const close = step === null ? "" : "\n" + step.repeat(level);
    return (list ? "[" : "{") + inner + parts.join(itemSeparator + inner) + close + (list ? "]" : "}");
  };
  return write(obj, 0);
}

/** CPython's `JSONDecodeError`: a `ValueError` that says where, in characters, not UTF-16 units. */
function jsonError(message, doc, at) {
  const before = [...doc.slice(0, at)];
  const pos = before.length;
  const line = before.filter((char) => char === "\n").length + 1;
  const column = pos - before.lastIndexOf("\n");
  return pyError("JSONDecodeError", `${message}: line ${line} column ${column} (char ${pos})`);
}

const JSON_SPACE = " \t\n\r";
const JSON_ESCAPES = { '"': '"', "\\": "\\", "/": "/", b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" };
const JSON_NUMBER = /(-?(?:0|[1-9][0-9]*))(\.[0-9]+)?([eE][-+]?[0-9]+)?/y;

/** `json.loads(s)`: a JSON document as dicts, lists, strs, ints, floats, bools and None. */
export function pyJsonLoads(doc) {
  if (typeof doc !== "string") {
    throw pyError("TypeError", `the JSON object must be str, bytes or bytearray, not ${typeOf(doc)}`);
  }
  if (doc.startsWith("﻿")) throw jsonError("Unexpected UTF-8 BOM (decode using utf-8-sig)", doc, 0);
  const space = (at) => {
    while (at < doc.length && JSON_SPACE.includes(doc[at])) at++;
    return at;
  };
  const hex = (at) => {
    const digits = doc.slice(at + 1, at + 5);
    if (!/^[0-9A-Fa-f]{4}$/.test(digits)) throw jsonError("Invalid \\uXXXX escape", doc, at);
    return parseInt(digits, 16);
  };
  const string = (end) => {
    const begin = end - 1;
    let out = "";
    for (;;) {
      let at = end;
      while (at < doc.length && doc[at] !== '"' && doc[at] !== "\\" && doc.charCodeAt(at) >= 0x20) at++;
      if (at >= doc.length) throw jsonError("Unterminated string starting at", doc, begin);
      out += doc.slice(end, at);
      const terminator = doc[at];
      end = at + 1;
      if (terminator === '"') return [out, end];
      // CPython's C scanner, which it runs, words these two without the character.
      if (terminator !== "\\") throw jsonError("Invalid control character at", doc, at);
      if (end >= doc.length) throw jsonError("Unterminated string starting at", doc, begin);
      const escape = doc[end];
      if (escape !== "u") {
        if (!Object.hasOwn(JSON_ESCAPES, escape)) throw jsonError("Invalid \\escape", doc, end - 1);
        out += JSON_ESCAPES[escape];
        end += 1;
        continue;
      }
      let code = hex(end);
      end += 5;
      if (code >= 0xd800 && code <= 0xdbff && doc.slice(end, end + 2) === "\\u") {
        const low = hex(end + 1);
        if (low >= 0xdc00 && low <= 0xdfff) {
          code = 0x10000 + (((code - 0xd800) << 10) | (low - 0xdc00));
          end += 6;
        }
      }
      out += String.fromCodePoint(code);
    }
  };
  const expected = (at) => jsonError("Expecting value", doc, at);
  const value = (at) => {
    const char = doc[at];
    if (char === undefined) throw expected(at);
    if (char === '"') return string(at + 1);
    if (char === "{") return object(at + 1);
    if (char === "[") return array(at + 1);
    if (doc.startsWith("null", at)) return [null, at + 4];
    if (doc.startsWith("true", at)) return [true, at + 4];
    if (doc.startsWith("false", at)) return [false, at + 5];
    JSON_NUMBER.lastIndex = at;
    const number = JSON_NUMBER.exec(doc);
    if (number) return [Number(number[0]), JSON_NUMBER.lastIndex];
    if (doc.startsWith("NaN", at)) return [NaN, at + 3];
    if (doc.startsWith("Infinity", at)) return [Infinity, at + 8];
    if (doc.startsWith("-Infinity", at)) return [-Infinity, at + 9];
    throw expected(at);
  };
  const object = (end) => {
    const dict = {};
    let next = doc[end];
    if (next !== '"') {
      end = space(end);
      next = doc[end];
      if (next === "}") return [dict, end + 1];
      if (next !== '"') throw jsonError("Expecting property name enclosed in double quotes", doc, end);
    }
    end += 1;
    for (;;) {
      let key;
      [key, end] = string(end);
      if (doc[end] !== ":") {
        end = space(end);
        if (doc[end] !== ":") throw jsonError("Expecting ':' delimiter", doc, end);
      }
      end = space(end + 1);
      let item;
      [item, end] = value(end);
      // A key of `__proto__` is a key like any other, as in Python.
      Object.defineProperty(dict, key, { value: item, writable: true, enumerable: true, configurable: true });
      end = space(end);
      next = doc[end] ?? "";
      end += 1;
      if (next === "}") return [dict, end];
      if (next !== ",") throw jsonError("Expecting ',' delimiter", doc, end - 1);
      const comma = end - 1;
      end = space(end);
      next = doc[end] ?? "";
      end += 1;
      if (next !== '"') {
        if (next === "}") throw jsonError("Illegal trailing comma before end of object", doc, comma);
        throw jsonError("Expecting property name enclosed in double quotes", doc, end - 1);
      }
    }
  };
  const array = (end) => {
    const list = [];
    end = space(end);
    if (doc[end] === "]") return [list, end + 1];
    for (;;) {
      let item;
      [item, end] = value(end);
      list.push(item);
      end = space(end);
      const next = doc[end] ?? "";
      end += 1;
      if (next === "]") return [list, end];
      if (next !== ",") throw jsonError("Expecting ',' delimiter", doc, end - 1);
      const comma = end - 1;
      end = space(end);
      if (doc[end] === "]") throw jsonError("Illegal trailing comma before end of array", doc, comma);
    }
  };
  const [result, end] = value(space(0));
  const rest = space(end);
  if (rest !== doc.length) throw jsonError("Extra data", doc, rest);
  return result;
}

// --- datetime ----------------------------------------------------------------
//
// `import datetime`, as CPython's datetime module does it: `date`,
// `datetime`, `time`, `timedelta` and `timezone`, with the same calendar
// (proleptic Gregorian, years 1 to 9999), the same arithmetic and rounding,
// the same `str()`, `repr()`, `isoformat()` and `strftime()`, and the same
// errors. Each is a record of its fields, so `.year` and `==` work as for a
// `@dataclass`; the record's hooks give it Python's operators, ordering,
// hashing and format specs. A time of day is kept as whole microseconds, a
// moment as its day and its microsecond of the day, so both stay exact.
// Local time is the browser's.

const DT_DAY = 86400000000; // microseconds
const DT_MONTH_DAYS = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const DT_DAYS_BEFORE = [-1, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
const DT_DAY_NAMES = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DT_MONTH_NAMES = ["", "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

const dtLeap = (year) => year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
const dtMonthDays = (year, month) => (month === 2 && dtLeap(year) ? 29 : DT_MONTH_DAYS[month]);
const dtPad = (n, width = 2) => String(n).padStart(width, "0");

/** CPython's `_ymd2ord`: days since 0001-01-01, which is day 1. */
function dtOrdinal(year, month, day) {
  const y = year - 1;
  return y * 365 + Math.floor(y / 4) - Math.floor(y / 100) + Math.floor(y / 400) +
    DT_DAYS_BEFORE[month] + (month > 2 && dtLeap(year) ? 1 : 0) + day;
}

/** CPython's `_ord2ymd`. */
function dtFromOrdinal(n) {
  n -= 1;
  const n400 = Math.floor(n / 146097);
  n %= 146097;
  const n100 = Math.floor(n / 36524);
  n %= 36524;
  const n4 = Math.floor(n / 1461);
  n %= 1461;
  const n1 = Math.floor(n / 365);
  n %= 365;
  const year = n400 * 400 + 1 + n100 * 100 + n4 * 4 + n1;
  if (n1 === 4 || n100 === 4) return [year - 1, 12, 31];
  const leap = n1 === 3 && (n4 !== 24 || n100 === 3);
  let month = (n + 50) >> 5;
  let before = DT_DAYS_BEFORE[month] + (month > 2 && leap ? 1 : 0);
  if (before > n) {
    month -= 1;
    before -= DT_MONTH_DAYS[month] + (month === 2 && leap ? 1 : 0);
  }
  return [year, month, n - before + 1];
}

/** A whole number argument, as CPython's datetime takes one. */
const dtInt = (value) => integer(value);

function dtCheckDate(year, month, day) {
  [year, month, day] = [dtInt(year), dtInt(month), dtInt(day)];
  if (year < 1 || year > 9999) throw pyError("ValueError", `year must be in 1..9999, not ${year}`);
  if (month < 1 || month > 12) throw pyError("ValueError", `month must be in 1..12, not ${month}`);
  const last = dtMonthDays(year, month);
  if (day < 1 || day > last) {
    throw pyError("ValueError", `day ${day} must be in range 1..${last} for month ${month} in year ${year}`);
  }
  return [year, month, day];
}

function dtCheckTime(hour, minute, second, microsecond, tzinfo) {
  const parts = [["hour", hour, 23], ["minute", minute, 59], ["second", second, 59], ["microsecond", microsecond, 999999]];
  const values = parts.map(([name, value, most]) => {
    value = dtInt(value);
    if (value < 0 || value > most) throw pyError("ValueError", `${name} must be in 0..${most}, not ${value}`);
    return value;
  });
  if (tzinfo !== null && !isTzinfo(tzinfo)) {
    throw pyError("TypeError", `tzinfo argument must be None or of a tzinfo subclass, not type '${typeOf(tzinfo)}'`);
  }
  return values;
}

/** A class of records with Python's name, `datetime.date`, and its hooks. */
function dtClass(name, fields, hooks) {
  const made = class {};
  Object.defineProperty(made, "name", { value: `datetime.${name}` });
  made.prototype[RECORD] = { fields, short: name, ...hooks };
  made.prototype[NOT_DICT] = "record";
  return made;
}

const dtNew = (cls, values) => Object.freeze(Object.assign(new cls(), values));

// --- timedelta: whole microseconds, kept as days, seconds and microseconds.

/** A float or int as an exact fraction of BigInts, for CPython's exact rounding. */
function dtRatio(x) {
  if (Number.isInteger(x)) return [BigInt(x), 1n];
  if (!Number.isFinite(x)) throw pyError("ValueError", "cannot convert float NaN to integer");
  let [mantissa, scale] = [x, 1n];
  while (!Number.isInteger(mantissa)) {
    mantissa *= 2;
    scale *= 2n;
  }
  return [BigInt(mantissa), scale];
}

/** `num / den`, rounded half to even, as CPython rounds microseconds. */
function dtRound(num, den) {
  if (den < 0n) [num, den] = [-num, -den];
  let q = num / den;
  let r = num % den;
  if (r < 0n) [q, r] = [q - 1n, r + den];
  if (2n * r > den || (2n * r === den && q % 2n !== 0n)) q += 1n;
  return q;
}

function dtDelta(micros) {
  const days = micros >= 0n ? micros / 86400000000n : -((-micros + 86399999999n) / 86400000000n);
  const rest = Number(micros - days * 86400000000n);
  if (days > 999999999n || days < -999999999n) {
    throw pyError("OverflowError", `days=${days}; must have magnitude <= 999999999`);
  }
  return dtNew(DtTimedelta, { days: Number(days), seconds: Math.floor(rest / 1000000), microseconds: rest % 1000000 });
}

const dtMicros = (delta) => BigInt(delta.days) * 86400000000n + BigInt(delta.seconds * 1000000 + delta.microseconds);

/** `a / b` of two BigInts, as close as a float gets: its whole part, then the rest. */
const dtQuotient = (a, b) => Number(a / b) + Number(a % b) / Number(b);
const isDtDelta = (value) => value instanceof DtTimedelta;

/** `timedelta(days=0, seconds=0, microseconds=0, milliseconds=0, minutes=0, hours=0, weeks=0)`. */
export function pyDtTimedelta(days = 0, seconds = 0, microseconds = 0, milliseconds = 0, minutes = 0, hours = 0, weeks = 0) {
  const parts = [[days, 86400000000n, "days"], [seconds, 1000000n, "seconds"], [microseconds, 1n, "microseconds"],
    [milliseconds, 1000n, "milliseconds"], [minutes, 60000000n, "minutes"], [hours, 3600000000n, "hours"], [weeks, 604800000000n, "weeks"]];
  let [num, den] = [0n, 1n];
  for (const [value, unit, name] of parts) {
    if (!isNum(value)) throw pyError("TypeError", `unsupported type for timedelta ${name} component: ${typeOf(value)}`);
    const [n, d] = dtRatio(Number(value));
    [num, den] = [num * d + n * unit * den, den * d];
  }
  return dtDelta(dtRound(num, den));
}

function dtDeltaText(delta, forStr) {
  if (!forStr) {
    const shown = [["days", delta.days], ["seconds", delta.seconds], ["microseconds", delta.microseconds]]
      .filter(([, value]) => value).map(([name, value]) => `${name}=${value}`);
    return `datetime.timedelta(${shown.join(", ") || "0"})`;
  }
  const clock = `${Math.floor(delta.seconds / 3600)}:${dtPad(Math.floor(delta.seconds / 60) % 60)}:${dtPad(delta.seconds % 60)}`;
  const fraction = delta.microseconds ? "." + dtPad(delta.microseconds, 6) : "";
  const days = delta.days ? `${delta.days} day${Math.abs(delta.days) === 1 ? "" : "s"}, ` : "";
  return days + clock + fraction;
}

/** Python's operators on two timedeltas, or a timedelta and a number. */
function dtDeltaOperate(symbol, delta, other, reflected) {
  const micros = dtMicros(delta);
  const zero = () => pyError("ZeroDivisionError", "division by zero");
  if (symbol === "neg") return dtDelta(-micros);
  if (symbol === "abs") return micros < 0n ? dtDelta(-micros) : delta;
  if (isDtDelta(other)) {
    const theirs = dtMicros(other);
    const [a, b] = reflected ? [theirs, micros] : [micros, theirs];
    if (symbol === "+") return dtDelta(a + b);
    if (symbol === "-") return dtDelta(a - b);
    if (b === 0n && (symbol === "/" || symbol === "//" || symbol === "%")) throw zero();
    if (symbol === "/") return dtQuotient(a, b);
    if (symbol === "//") return Number(a / b - (a % b !== 0n && (a < 0n) !== (b < 0n) ? 1n : 0n));
    if (symbol === "%") return dtDelta(((a % b) + b) % b);
    return undefined;
  }
  if (symbol === "*" && (typeof other === "string" || Array.isArray(other))) {
    throw pyError("TypeError", `can't multiply sequence by non-int of type 'datetime.timedelta'`);
  }
  if (!isNum(other)) return undefined;
  if (symbol === "*") {
    const [n, d] = dtRatio(Number(other));
    return dtDelta(dtRound(micros * n, d));
  }
  if (reflected) return undefined;
  if (symbol === "/" || (symbol === "//" && isInt(other))) {
    if (Number(other) === 0) throw zero();
    const [n, d] = dtRatio(Number(other));
    if (symbol === "/") return dtDelta(dtRound(micros * d, n));
    const q = micros / n;
    return dtDelta(q - (micros % n !== 0n && (micros < 0n) !== (n < 0n) ? 1n : 0n));
  }
  return undefined;
}

const DtTimedelta = dtClass("timedelta", ["days", "seconds", "microseconds"], {
  text: dtDeltaText,
  bool: (delta) => Boolean(delta.days || delta.seconds || delta.microseconds),
  compare: (a, b) => (isDtDelta(b) ? Number(dtMicros(a) - dtMicros(b)) : undefined), // hook for compare
  hash: (delta) => String(dtMicros(delta)),
  operate: dtDeltaOperate, // hook for operate
  format: (delta, spec) => (spec === "" ? dtDeltaText(delta, true) : undefined), // hook for pyFormat
  methods: {
    total_seconds: (delta) => dtQuotient(dtMicros(delta), 1000000n), // method
  },
});

// --- timezone: a fixed offset from UTC, in microseconds.
//
// A tzinfo is a record whose hooks say its offset: `fixed` for a timezone,
// whose `offset` is its own; else `zoneOffset(zone, wall, fold)` for a wall
// time (microseconds since 1970, as if it were UTC), `zoneAt(zone, instant)`
// for the [offset, fold] at a moment, and `zoneName(zone, instant)`.

const isTzinfo = (value) => isRecord(value) && Boolean(value[RECORD].zoneOffset);

function dtZone(offset, name) {
  return dtNew(DtTimezone, { offset, name });
}

/** `UTC+05:30`, as CPython names a timezone without a name. */
function dtOffsetText(micros, colon = ":", utcName = false) {
  if (utcName && micros === 0) return "UTC";
  const sign = micros < 0 ? "-" : "+";
  let rest = Math.abs(micros);
  const hours = Math.floor(rest / 3600e6);
  rest -= hours * 3600e6;
  const minutes = Math.floor(rest / 60e6);
  rest -= minutes * 60e6;
  const seconds = Math.floor(rest / 1e6);
  const fraction = rest - seconds * 1e6;
  let text = sign + dtPad(hours) + colon + dtPad(minutes);
  if (seconds || fraction) text += colon + dtPad(seconds);
  if (fraction) text += "." + dtPad(fraction, 6);
  return (utcName ? "UTC" : "") + text;
}

const DtTimezone = dtClass("timezone", [], {
  text: (zone, forStr) => {
    if (forStr) return zone.name ?? dtOffsetText(zone.offset, ":", true);
    if (zone.offset === 0 && zone.name === null) return "datetime.timezone.utc";
    const delta = dtDeltaText(dtDelta(BigInt(zone.offset)), false);
    return `datetime.timezone(${delta}${zone.name === null ? "" : ", " + repr(zone.name)})`;
  },
  eq: (a, b) => b instanceof DtTimezone && a.offset === b.offset, // hook for eq
  hash: (zone) => String(zone.offset),
  fixed: true,
  zoneOffset: (zone) => zone.offset,
  methods: {
    utcoffset: (zone) => dtDelta(BigInt(zone.offset)), // method
    tzname: (zone) => zone.name ?? dtOffsetText(zone.offset, ":", true), // method
    dst: () => null, // method
  },
});

const DT_UTC = dtZone(0, null);

/** `timezone.utc`. */
export function pyDtUtc() {
  return DT_UTC;
}

/** `timezone(offset, name=None)`. */
export function pyDtTimezone(offset, name = null) {
  if (!isDtDelta(offset)) {
    throw pyError("TypeError", `timezone() argument 1 must be datetime.timedelta, not ${typeOf(offset)}`);
  }
  if (name !== null && typeof name !== "string") {
    throw pyError("TypeError", `timezone() argument 2 must be str, not ${typeOf(name)}`);
  }
  const micros = Number(dtMicros(offset));
  if (Math.abs(micros) >= DT_DAY) {
    throw pyError(
      "ValueError",
      `offset must be a timedelta strictly between -timedelta(hours=24) and timedelta(hours=24), not ${dtDeltaText(offset, false)}`,
    );
  }
  return micros === 0 && name === null ? DT_UTC : dtZone(micros, name);
}

// --- zoneinfo: a zone of the IANA database, as the browser has its offsets.
//
// `ZoneInfo(key)` is one record per key, as CPython's cache makes it. Its
// offset at a moment is the browser's (`Intl.DateTimeFormat`); a wall time
// in an hour the clocks skip or repeat takes the offset `fold` picks, as
// PEP 495 says. Its names are tzdata's, from the table below.

/** The offset of `zone` at `instant` (microseconds since 1970 in UTC), to the second. */
function zoneOffsetAt(zone, instant) {
  const seconds = Math.floor(instant / 1e6);
  const parts = {};
  for (const { type, value } of zone.format.formatToParts(new Date(seconds * 1000))) parts[type] = value;
  const wall = new Date(0);
  wall.setUTCFullYear(Number(parts.year), Number(parts.month) - 1, Number(parts.day));
  wall.setUTCHours(Number(parts.hour) % 24, Number(parts.minute), Number(parts.second));
  return (wall.getTime() / 1000 - seconds) * 1e6;
}

/** The offset of `zone` at a wall time: of the two a skipped or repeated hour has, `fold` picks. */
function zoneOffsetFor(zone, wall, fold) {
  const before = zoneOffsetAt(zone, wall - DT_DAY);
  const after = zoneOffsetAt(zone, wall + DT_DAY);
  if (before === after) return before;
  const fits = (offset) => zoneOffsetAt(zone, wall - offset) === offset;
  const [early, late] = [fits(before), fits(after)];
  if (early !== late) return early ? before : after;
  return fold ? after : before;
}

// zone names: begin (tools/zone-names.py writes these lines)
const ZONE_NAMES = {
  "ACDT 630 ACST 570": "Australia/Adelaide Broken_Hill Yancowinna",
  "ACST 570": "Australia/Darwin",
  "AEDT 660 AEST 600": "Antarctica/Macquarie Australia/Canberra Currie Hobart Melbourne Sydney",
  "AEST 600": "Australia/Brisbane Lindeman",
  "AKST -540 AKDT -480": "America/Anchorage Juneau Metlakatla Nome Sitka Yakutat",
  "AST -240": "America/Anguilla Antigua Aruba Barbados Blanc-Sablon Curacao Dominica Grenada Guadeloupe Kralendijk Lower_Princes Marigot Martinique Montserrat Port_of_Spain Puerto_Rico Santo_Domingo St_Barthelemy St_Kitts St_Lucia St_Thomas St_Vincent Tortola Virgin",
  "AST -240 ADT -180": "America/Glace_Bay Goose_Bay Halifax Moncton Thule Atlantic/Bermuda",
  "AWST 480": "Australia/Perth",
  "CAT 120": "Africa/Blantyre Bujumbura Gaborone Harare Juba Khartoum Kigali Lubumbashi Lusaka Maputo Windhoek",
  "CET 60": "Africa/Algiers Tunis",
  "CET 60 CEST 120": "Africa/Ceuta Arctic/Longyearbyen Atlantic/Jan_Mayen Europe/Amsterdam Andorra Belgrade Berlin Bratislava Brussels Budapest Busingen Copenhagen Gibraltar Ljubljana Luxembourg Madrid Malta Monaco Oslo Paris Podgorica Prague Rome San_Marino Sarajevo Skopje Stockholm Tirane Vaduz Vatican Vienna Warsaw Zagreb Zurich",
  "CST -300 CDT -240": "America/Havana",
  "CST -360": "America/Bahia_Banderas Belize Chihuahua Costa_Rica El_Salvador Guatemala Managua Merida Mexico_City Monterrey Regina Swift_Current Tegucigalpa",
  "CST -360 CDT -300": "America/Chicago America/Indiana/Knox Tell_City America/Matamoros Menominee America/North_Dakota/Beulah Center New_Salem America/Ojinaga Rainy_River Rankin_Inlet Resolute Winnipeg",
  "CST 480": "Asia/Chongqing Harbin Macau Shanghai Taipei",
  "ChST 600": "Pacific/Guam Saipan",
  "EAT 180": "Africa/Addis_Ababa Asmara Dar_es_Salaam Djibouti Kampala Mogadishu Nairobi Indian/Antananarivo Comoro Mayotte",
  "EET 120": "Africa/Tripoli Europe/Kaliningrad",
  "EET 120 EEST 180": "Africa/Cairo Asia/Beirut Famagusta Gaza Hebron Nicosia Europe/Athens Bucharest Chisinau Helsinki Kyiv Mariehamn Nicosia Riga Sofia Tallinn Tiraspol Vilnius",
  "EST -300": "America/Atikokan Cancun Cayman Coral_Harbour Jamaica Panama",
  "EST -300 EDT -240": "America/Detroit Grand_Turk America/Indiana/Indianapolis Marengo Petersburg Vevay Vincennes Winamac America/Iqaluit America/Kentucky/Louisville Monticello America/Montreal Nassau New_York Nipigon Pangnirtung Port-au-Prince Thunder_Bay Toronto",
  "GMT 0": "Africa/Abidjan Accra Bamako Banjul Bissau Conakry Dakar Freetown Lome Monrovia Nouakchott Ouagadougou Sao_Tome Timbuktu America/Danmarkshavn Atlantic/Reykjavik St_Helena Etc/GMT GMT+0 GMT-0 GMT0 Greenwich /GMT",
  "GMT 0 BST 60": "Europe/Belfast Guernsey Isle_of_Man Jersey London",
  "GMT 0 IST 60": "Europe/Dublin",
  "HKT 480": "Asia/Hong_Kong",
  "HST -600": "Pacific/Honolulu Johnston",
  "HST -600 HDT -540": "America/Adak Atka",
  "IST 120 IDT 180": "Asia/Jerusalem Tel_Aviv",
  "IST 330": "Asia/Kolkata /localtime",
  "JST 540": "Asia/Tokyo",
  "KST 540": "Asia/Pyongyang Seoul",
  "MSK 180": "Europe/Kirov Moscow Simferopol Volgograd",
  "MST -420": "America/Creston Dawson Dawson_Creek Fort_Nelson Hermosillo Mazatlan Phoenix Whitehorse",
  "MST -420 MDT -360": "America/Boise Cambridge_Bay Ciudad_Juarez Denver Edmonton Inuvik Shiprock Yellowknife",
  "NST -210 NDT -150": "America/St_Johns",
  "NZDT 780 NZST 720": "Antarctica/McMurdo Pacific/Auckland",
  "PKT 300": "Asia/Karachi",
  "PST -480 PDT -420": "America/Ensenada Los_Angeles Santa_Isabel Tijuana Vancouver",
  "PST 480": "Asia/Manila",
  "SAST 120": "Africa/Johannesburg Maseru Mbabane",
  "SST -660": "Pacific/Midway Pago_Pago Samoa",
  "UTC 0": "Etc/UCT UTC Universal Zulu /UTC",
  "WAT 60": "Africa/Bangui Brazzaville Douala Kinshasa Lagos Libreville Luanda Malabo Ndjamena Niamey Porto-Novo",
  "WET 0 WEST 60": "Atlantic/Canary Faroe Madeira Europe/Lisbon",
  "WIB 420": "Asia/Jakarta Pontianak",
  "WIT 540": "Asia/Jayapura",
  "WITA 480": "Asia/Makassar",
};
// zone names: end

let zoneNames = null;

/** tzdata's name for `zone` at `instant`, with `offset`: `EST`, or `+0530` for an offset with no name. */
function zoneName(zone, instant, offset = zoneOffsetAt(zone, instant)) {
  if (zoneNames === null) {
    zoneNames = new Map();
    for (const [names, keys] of Object.entries(ZONE_NAMES)) {
      const pairs = names.split(" ");
      const byOffset = new Map();
      for (let i = 0; i < pairs.length; i += 2) byOffset.set(Number(pairs[i + 1]) * 60e6, pairs[i]);
      // `Europe/Paris Berlin` is Europe/Paris and Europe/Berlin; `/UTC` is UTC.
      let region = "";
      for (const key of keys.split(" ")) {
        if (key.includes("/")) region = key.slice(0, key.lastIndexOf("/") + 1);
        zoneNames.set(key.startsWith("/") ? key.slice(1) : key.includes("/") ? key : region + key, byOffset);
      }
    }
  }
  const named = (zoneNames.get(zone.key) ?? zoneNames.get(zone.format.resolvedOptions().timeZone))?.get(offset);
  if (named) return named;
  // Only local mean time, before a zone's first standard time, is to the second.
  if (offset % 60e6 !== 0) return "LMT";
  const text = dtOffsetText(offset, "");
  return text.endsWith("00") && text.length === 5 ? text.slice(0, 3) : text;
}

/** The smaller of a zone's offsets in the year of `instant`: its standard time, for `dst()`. */
function zoneStandard(zone, instant) {
  const year = new Date(Math.floor(instant / 1000)).getUTCFullYear();
  const at = (month) => {
    const date = new Date(0);
    date.setUTCFullYear(year, month, 1);
    return zoneOffsetAt(zone, date.getTime() * 1000);
  };
  return Math.min(at(0), at(6));
}

/** A datetime's wall time, as microseconds since 1970 as if it were UTC. */
const dtWall = (value) => (dtDayOf(value) - 719163) * DT_DAY + dtClockOf(value);

/** A zone with one offset, ever: UTC, or `Etc/GMT+5`. */
const ZONE_FIXED = /^(Etc\/)?(UTC|UCT|Universal|Zulu|Greenwich|GMT(0|[+-]\d{1,2})?)$/;

/**
 * `ZoneInfo.utcoffset(dt)` and the like: what `get` gives for `dt`'s wall
 * time. For None, a zone with one offset gives it, and any other None.
 */
function zoneMethod(name, zone, args, named, get) {
  const [value] = dtArgs(name, args, named, [["dt"]]);
  if (value === null) return ZONE_FIXED.test(zone.key) ? get(zoneOffsetAt(zone, 0), 0) : null;
  if (!isDtDatetime(value)) throw pyError("TypeError", `${name}() argument 1 must be datetime.datetime or None, not ${typeOf(value)}`);
  const offset = zoneOffsetFor(zone, dtWall(value), value.fold);
  return get(offset, dtWall(value) - offset);
}

const DtZoneInfo = class {};
Object.defineProperty(DtZoneInfo, "name", { value: "ZoneInfo" });

DtZoneInfo.prototype[RECORD] = {
  fields: ["key"],
  short: "ZoneInfo",
  text: (zone, forStr) => (forStr ? zone.key : `zoneinfo.ZoneInfo(key=${repr(zone.key)})`),
  eq: (a, b) => a === b, // hook for eq
  hash: (zone) => "z" + zone.key,
  zoneOffset: zoneOffsetFor,
  zoneAt: (zone, instant) => {
    const offset = zoneOffsetAt(zone, instant);
    return [offset, zoneOffsetFor(zone, instant + offset, 0) === offset ? 0 : 1];
  },
  zoneName, // hook for dtTzname
  timeName: (zone, offset) => zoneName(zone, 0, offset), // hook for dtTimeTzname
  // A time has no date: only a zone with one offset has an offset for it.
  zoneNone: (zone) => (ZONE_FIXED.test(zone.key) ? zoneOffsetAt(zone, 0) : null),
  methods: {
    utcoffset: (zone, args, named) => zoneMethod("utcoffset", zone, args, named, (offset) => dtDelta(BigInt(offset))), // method
    tzname: (zone, args, named) => zoneMethod("tzname", zone, args, named, (offset, instant) => zoneName(zone, instant, offset)), // method
    dst: (zone, args, named) => zoneMethod("dst", zone, args, named, (offset, instant) => dtDelta(BigInt(offset - zoneStandard(zone, instant)))), // method
  },
};
DtZoneInfo.prototype[NOT_DICT] = "record";

const ZONES = new Map();

/** `ZoneInfo(key)`: the zone of the IANA database named `key`, as `"Europe/Paris"`. */
export function pyZoneInfo(key) {
  if (typeof key !== "string") throw pyError("TypeError", `expected str, bytes or os.PathLike object, not ${typeOf(key)}`);
  const known = ZONES.get(key);
  if (known) return known;
  if (key.startsWith("/")) throw pyError("ValueError", `ZoneInfo keys may not be absolute paths, got: ${key}`);
  const steps = key.split("/");
  if (steps.includes("..")) throw pyError("ValueError", `ZoneInfo keys must refer to subdirectories of TZPATH, got: ${key}`);
  if (steps.some((step) => step === "" || step === ".")) throw pyError("ValueError", `ZoneInfo keys must be normalized relative paths, got: ${key}`);
  let format = null;
  try {
    // An offset such as `+05:30` is a zone to the browser, not to tzdata.
    if (/^[A-Za-z]/.test(key)) {
      format = new Intl.DateTimeFormat("en-US", {
        timeZone: key, hourCycle: "h23", year: "numeric", month: "numeric", day: "numeric", hour: "numeric", minute: "numeric", second: "numeric",
      });
    }
  } catch {
    // Not a zone the browser knows.
  }
  // The browser reads keys whatever their case; tzdata's files do not.
  const resolved = format?.resolvedOptions().timeZone;
  if (format === null || (resolved !== key && resolved.toLowerCase() === key.toLowerCase())) {
    throw pyError("ZoneInfoNotFoundError", repr(`No time zone found with key ${key}`));
  }
  const zone = Object.freeze(Object.assign(new DtZoneInfo(), { key, format }));
  ZONES.set(key, zone);
  return zone;
}

// --- date, datetime and time.

const isDtDate = (value) => value instanceof DtDate;
const isDtDatetime = (value) => value instanceof DtDatetime;
const isDtTime = (value) => value instanceof DtTime;

/** A date's or datetime's day, as an ordinal, and a datetime's microsecond of that day. */
const dtDayOf = (value) => dtOrdinal(value.year, value.month, value.day);
const dtClockOf = (value) => ((value.hour * 60 + value.minute) * 60 + value.second) * 1e6 + value.microsecond;

function dtDateFrom(ordinal) {
  if (ordinal < 1 || ordinal > 3652059) throw pyError("OverflowError", "date value out of range");
  const [year, month, day] = dtFromOrdinal(ordinal);
  return dtNew(DtDate, { year, month, day });
}

/** A datetime `micros` after the start of day `ordinal`, carried into whole days. */
function dtMoment(ordinal, micros, tzinfo, fold = 0) {
  const days = Math.floor(micros / DT_DAY);
  ordinal += days;
  micros -= days * DT_DAY;
  if (ordinal < 1 || ordinal > 3652059) throw pyError("OverflowError", "date value out of range");
  const [year, month, day] = dtFromOrdinal(ordinal);
  const second = Math.floor(micros / 1e6);
  return dtNew(DtDatetime, {
    year, month, day,
    hour: Math.floor(second / 3600), minute: Math.floor(second / 60) % 60, second: second % 60,
    microsecond: micros % 1e6, tzinfo, fold,
  });
}

/** A datetime's offset from UTC, in microseconds, or null for a naive one. */
function dtOffsetOf(value, fold = value.fold ?? 0) {
  const zone = value.tzinfo;
  if (!zone) return null;
  if (zone[RECORD].fixed) return zone.offset;
  return zone[RECORD].zoneOffset(zone, dtWall(value), fold);
}

/** A datetime's `tzname()`. */
function dtTzname(value) {
  const zone = value.tzinfo;
  if (!zone) return null;
  if (zone[RECORD].fixed) return zone.name ?? dtOffsetText(zone.offset, ":", true);
  const offset = dtOffsetOf(value);
  return zone[RECORD].zoneName(zone, dtWall(value) - offset, offset);
}

/**
 * A time's offset: a time has no date, so of the zones whose offset changes
 * none gives it one. Apart from a datetime's, so that an app of dates and
 * times ships none of a datetime's.
 */
function dtTimeOffset(value) {
  const zone = value.tzinfo;
  if (!zone) return null;
  return zone[RECORD].fixed ? zone.offset : zone[RECORD].zoneNone(zone);
}

/** A time's `tzname()`. */
function dtTimeTzname(value) {
  const zone = value.tzinfo;
  if (!zone) return null;
  if (zone[RECORD].fixed) return zone.name ?? dtOffsetText(zone.offset, ":", true);
  const offset = zone[RECORD].zoneNone(zone);
  return offset === null ? null : zone[RECORD].timeName(zone, offset);
}

/** A datetime's or time's `utcoffset()`, through its own hooks. */
const dtOffsetDelta = (value) => {
  const offset = value[RECORD].offsetOf(value);
  return offset === null ? null : dtDelta(BigInt(offset));
};

/** Whether a datetime's offset is one of two, as a skipped or repeated hour's is. */
const dtFoldMatters = (value) => !value.tzinfo[RECORD].fixed && dtOffsetOf(value, 0) !== dtOffsetOf(value, 1);

/** An aware datetime's moment in UTC, as [day, microsecond of day]; a naive one's as written. */
function dtUtc(value, fold = value.fold) {
  const micros = dtClockOf(value) - (dtOffsetOf(value, fold) ?? 0);
  const days = Math.floor(micros / DT_DAY);
  return [dtDayOf(value) + days, micros - days * DT_DAY];
}

function dtDatetimeCompare(a, b) {
  if (!isDtDatetime(b)) return undefined;
  if (!a.tzinfo !== !b.tzinfo) throw pyError("TypeError", "can't compare offset-naive and offset-aware datetimes");
  // In the same zone, by their clocks, as CPython compares them.
  const same = a.tzinfo === b.tzinfo;
  const [x, y] = same ? [[dtDayOf(a), dtClockOf(a)], [dtDayOf(b), dtClockOf(b)]] : [dtUtc(a), dtUtc(b)];
  return x[0] - y[0] || x[1] - y[1];
}

function dtTimeCompare(a, b) {
  if (!isDtTime(b)) return undefined;
  if (a.tzinfo === b.tzinfo) return dtClockOf(a) - dtClockOf(b);
  const [x, y] = [dtTimeOffset(a), dtTimeOffset(b)];
  if ((x === null) !== (y === null)) throw pyError("TypeError", "can't compare offset-naive and offset-aware times");
  return dtClockOf(a) - (x ?? 0) - (dtClockOf(b) - (y ?? 0));
}

/** `HH:MM:SS.ffffff+05:30`, cut to `timespec`, as CPython's isoformat writes a time. */
function dtClockText(value, timespec = "auto") {
  if (typeof timespec !== "string") throw pyError("TypeError", `isoformat() argument 'timespec' must be str, not ${typeOf(timespec)}`);
  const spec = timespec === "auto" ? (value.microsecond ? "microseconds" : "seconds") : timespec;
  const parts = { hours: 1, minutes: 2, seconds: 3, milliseconds: 4, microseconds: 5 }[spec];
  if (!parts) throw pyError("ValueError", "Unknown timespec value");
  let text = dtPad(value.hour);
  if (parts > 1) text += ":" + dtPad(value.minute);
  if (parts > 2) text += ":" + dtPad(value.second);
  if (parts === 4) text += "." + dtPad(Math.floor(value.microsecond / 1000), 3);
  if (parts === 5) text += "." + dtPad(value.microsecond, 6);
  const offset = value[RECORD].offsetOf(value);
  return text + (offset === null ? "" : dtOffsetText(offset));
}

const dtDateText = (value) => `${dtPad(value.year, 4)}-${dtPad(value.month)}-${dtPad(value.day)}`;

/** CPython's repr of a time or datetime: trailing zero microsecond and second left out. */
function dtReprTail(value, head) {
  const parts = [...head, value.hour, value.minute, value.second, value.microsecond];
  if (parts.at(-1) === 0) parts.pop();
  if (parts.at(-1) === 0) parts.pop();
  if (value.fold) parts.push("fold=1");
  return parts.join(", ") + (value.tzinfo ? `, tzinfo=${repr(value.tzinfo)}` : "");
}

/** The ISO calendar: [ISO year, week, weekday], as CPython's isocalendar works it out. */
function dtIso(value) {
  let year = value.year;
  const firstMonday = (y) => {
    const first = dtOrdinal(y, 1, 1);
    const weekday = (first + 6) % 7;
    let monday = first - weekday;
    if (weekday > 3) monday += 7;
    return monday;
  };
  const today = dtDayOf(value);
  let week1 = firstMonday(year);
  let [week, day] = [Math.floor((today - week1) / 7), (today - week1) % 7];
  if (today < week1) {
    year -= 1;
    week1 = firstMonday(year);
    [week, day] = [Math.floor((today - week1) / 7), (today - week1) % 7];
  } else if (week >= 52 && today >= firstMonday(year + 1)) {
    year += 1;
    week = 0;
  }
  return [year, week + 1, ((today + 6) % 7) + 1];
}

/** `strftime(format)`, as glibc's in the C locale, with CPython's %f, %z, %:z and %Z. */
function dtStrftime(value, format) {
  if (typeof format !== "string") throw pyError("TypeError", `strftime() argument 1 must be str, not ${typeOf(format)}`);
  // By the type's name, not `isDtTime`: an app that formats only datetimes ships no `time` type.
  const type = value[RECORD].short;
  const date = type === "time" ? { year: 1900, month: 1, day: 1 } : value;
  const clock = type === "date" ? { hour: 0, minute: 0, second: 0, microsecond: 0, tzinfo: null } : value;
  const ordinal = dtOrdinal(date.year, date.month, date.day);
  const weekday = (ordinal + 6) % 7;
  const yday = ordinal - dtOrdinal(date.year, 1, 1);
  const hour12 = clock.hour % 12 || 12;
  const iso = () => dtIso(date);
  // Through the value's hooks: a date has no zone, and an app of dates ships none of this.
  const offset = clock.tzinfo ? clock[RECORD].offsetOf(clock) : null;
  const codes = {
    a: () => DT_DAY_NAMES[weekday].slice(0, 3),
    A: () => DT_DAY_NAMES[weekday],
    w: () => String((weekday + 1) % 7),
    u: () => String(weekday + 1),
    d: () => dtPad(date.day),
    e: () => String(date.day).padStart(2, " "),
    b: () => DT_MONTH_NAMES[date.month].slice(0, 3),
    h: () => DT_MONTH_NAMES[date.month].slice(0, 3),
    B: () => DT_MONTH_NAMES[date.month],
    m: () => dtPad(date.month),
    y: () => dtPad(date.year % 100),
    Y: () => dtPad(date.year, 4),
    C: () => dtPad(Math.floor(date.year / 100)),
    G: () => dtPad(iso()[0], 4),
    g: () => dtPad(iso()[0] % 100),
    V: () => dtPad(iso()[1]),
    j: () => dtPad(yday + 1, 3),
    U: () => dtPad(Math.floor((yday + 7 - ((weekday + 1) % 7)) / 7)),
    W: () => dtPad(Math.floor((yday + 7 - weekday) / 7)),
    H: () => dtPad(clock.hour),
    k: () => String(clock.hour).padStart(2, " "),
    I: () => dtPad(hour12),
    l: () => String(hour12).padStart(2, " "),
    p: () => (clock.hour < 12 ? "AM" : "PM"),
    M: () => dtPad(clock.minute),
    S: () => dtPad(clock.second),
    f: () => dtPad(clock.microsecond, 6),
    z: () => (offset === null ? "" : dtOffsetText(offset, "")),
    Z: () => (clock.tzinfo ? clock[RECORD].nameOf(clock) ?? "" : ""),
    // glibc writes the year in %c as it is; CPython pads only its own %Y.
    c: () => run("%a %b %e %H:%M:%S ") + date.year,
    x: () => run("%m/%d/%y"),
    D: () => run("%m/%d/%y"),
    X: () => run("%H:%M:%S"),
    T: () => run("%H:%M:%S"),
    F: () => run("%Y-%m-%d"),
    R: () => run("%H:%M"),
    r: () => run("%I:%M:%S %p"),
    n: () => "\n",
    t: () => "\t",
    "%": () => "%",
  };
  const run = (text) =>
    text.replace(/%(:z|.)/gs, (whole, code) =>
      code === ":z" ? (offset === null ? "" : dtOffsetText(offset)) : Object.hasOwn(codes, code) ? codes[code]() : whole,
    );
  return run(format);
}

/** `datetime.strptime(text, format)`, as CPython's _strptime reads it. */
function dtStrptime(text, format) {
  for (const [value, which] of [[text, 1], [format, 2]]) {
    if (typeof value !== "string") throw pyError("TypeError", `strptime() argument ${which} must be str, not ${typeOf(value)}`);
  }
  const names = (list) => list.filter(Boolean).map((name) => name.toLowerCase()).sort((a, b) => b.length - a.length).join("|");
  const patterns = {
    d: "(?<d>3[01]|[12]\\d|0[1-9]|[1-9]| [1-9])",
    f: "(?<f>\\d{1,6})",
    H: "(?<H>2[0-3]|[0-1]\\d|\\d)",
    I: "(?<I>1[0-2]|0[1-9]|[1-9]| [1-9])",
    j: "(?<j>36[0-6]|3[0-5]\\d|[12]\\d\\d|0[1-9]\\d|00[1-9]|[1-9]\\d|0[1-9]|[1-9])",
    m: "(?<m>1[0-2]|0[1-9]|[1-9])",
    M: "(?<M>[0-5]\\d|\\d)",
    S: "(?<S>6[0-1]|[0-5]\\d|\\d)",
    w: "(?<w>[0-6])",
    u: "(?<u>[1-7])",
    y: "(?<y>\\d\\d)",
    Y: "(?<Y>\\d\\d\\d\\d)",
    z: "(?<z>[+-]\\d\\d:?[0-5]\\d(:?[0-5]\\d(\\.\\d{1,6})?)?|(?-i:Z))",
    A: `(?<A>${names(DT_DAY_NAMES)})`,
    a: `(?<a>${names(DT_DAY_NAMES.map((name) => name.slice(0, 3)))})`,
    B: `(?<B>${names(DT_MONTH_NAMES)})`,
    b: `(?<b>${names(DT_MONTH_NAMES.map((name) => name.slice(0, 3)))})`,
    p: "(?<p>am|pm)",
    Z: "(?<Z>utc|gmt)",
    "%": "%",
  };
  const composite = { c: "%a %b %d %H:%M:%S %Y", x: "%m/%d/%y", X: "%H:%M:%S" };
  const seen = new Set();
  const build = (pattern) => {
    let out = "";
    for (let i = 0; i < pattern.length; i++) {
      const char = pattern[i];
      if (char !== "%") {
        out += /\s/.test(char) ? "\\s+" : char.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        if (/\s/.test(char)) while (/\s/.test(pattern[i + 1] ?? "")) i++;
        continue;
      }
      const code = pattern[++i];
      if (code === undefined) throw pyError("ValueError", `stray % in format '${format}'`);
      if (Object.hasOwn(composite, code)) {
        out += build(composite[code]);
        continue;
      }
      if (!Object.hasOwn(patterns, code)) {
        throw pyError("ValueError", `'${code}' is a bad directive in format '${format}'`);
      }
      if (code !== "%" && seen.has(code)) {
        throw pyError("ValueError", `redefinition of group name '${code}' as group ${seen.size + 1}; was group ${[...seen].indexOf(code) + 1}`);
      }
      if (code !== "%") seen.add(code);
      out += patterns[code];
    }
    return out;
  };
  const found = new RegExp(build(format), "iy").exec(text);
  if (!found) throw pyError("ValueError", `time data ${repr(text)} does not match format ${repr(format)}`);
  if (found[0].length !== text.length) {
    throw pyError("ValueError", `unconverted data remains: ${text.slice(found[0].length)}`);
  }
  const g = found.groups ?? {};
  let year = g.Y !== undefined ? Number(g.Y) : g.y !== undefined ? Number(g.y) + (Number(g.y) < 69 ? 2000 : 1900) : 1900;
  let month = 1;
  if (g.m !== undefined) month = Number(g.m);
  else if (g.B !== undefined) month = DT_MONTH_NAMES.findIndex((name) => name.toLowerCase() === g.B.toLowerCase());
  else if (g.b !== undefined) month = DT_MONTH_NAMES.findIndex((name) => name.slice(0, 3).toLowerCase() === g.b.toLowerCase());
  let day = g.d !== undefined ? Number(g.d) : 1;
  let hour = g.H !== undefined ? Number(g.H) : 0;
  if (g.I !== undefined) {
    hour = Number(g.I) % 12;
    if (g.p !== undefined && g.p.toLowerCase() === "pm") hour += 12;
  }
  const minute = g.M !== undefined ? Number(g.M) : 0;
  const second = g.S !== undefined ? Number(g.S) : 0;
  const microsecond = g.f !== undefined ? Number(g.f.padEnd(6, "0")) : 0;
  let tzinfo = null;
  if (g.z !== undefined) {
    if (g.z.toUpperCase() === "Z") tzinfo = DT_UTC;
    else {
      const z = g.z.replace(/:/g, "");
      const sign = z[0] === "-" ? -1 : 1;
      const micros = ((Number(z.slice(1, 3)) * 60 + Number(z.slice(3, 5))) * 60 + Number(z.slice(5, 7) || 0)) * 1e6 +
        Number((z.slice(8) || "").padEnd(6, "0") || 0);
      tzinfo = micros === 0 ? DT_UTC : dtZone(sign * micros, null);
    }
  }
  if (g.j !== undefined && g.m === undefined && g.d === undefined && g.b === undefined && g.B === undefined) {
    [year, month, day] = dtFromOrdinal(dtOrdinal(year, 1, 1) + Number(g.j) - 1);
  }
  return pyDtDatetime(year, month, day, hour, minute, second, microsecond, tzinfo);
}

/** The local time the browser keeps, at `millis` since 1970, as a naive datetime. */
function dtLocal(millis, micros = 0) {
  const at = new Date(millis);
  // A Date's fields are in range, all but its year: so not `pyDtDatetime`,
  // whose checks an app that only asks for `now()` need not ship.
  const year = dtInt(at.getFullYear());
  if (year < 1 || year > 9999) throw pyError("ValueError", `year must be in 1..9999, not ${year}`);
  return dtNew(DtDatetime, {
    year, month: at.getMonth() + 1, day: at.getDate(),
    hour: at.getHours(), minute: at.getMinutes(), second: at.getSeconds(),
    microsecond: at.getMilliseconds() * 1000 + micros, tzinfo: null, fold: 0,
  });
}

/** A moment `micros` after 1970 in UTC, in `zone`, or in local time when there is none. */
function dtAt(micros, zone) {
  if (zone === null) return dtLocal(Math.floor(micros / 1000), ((micros % 1000) + 1000) % 1000);
  if (!isTzinfo(zone)) {
    throw pyError("TypeError", `tzinfo argument must be None or of a tzinfo subclass, not type '${typeOf(zone)}'`);
  }
  if (zone[RECORD].fixed) return dtMoment(719163, micros + zone.offset, zone);
  const [offset, fold] = zone[RECORD].zoneAt(zone, micros);
  return dtMoment(719163, micros + offset, zone, fold);
}

/** Microseconds since 1970 in UTC, for a datetime: a naive one is taken as local time. */
function dtEpoch(value) {
  if (value.tzinfo) {
    const [day, micros] = dtUtc(value);
    return (day - 719163) * DT_DAY + micros;
  }
  const local = new Date(2000, 0, 1);
  local.setFullYear(value.year, value.month - 1, value.day);
  local.setHours(value.hour, value.minute, value.second, Math.floor(value.microsecond / 1000));
  return local.getTime() * 1000 + (value.microsecond % 1000);
}

/** A local timezone at a moment: its offset, as the browser has it then, with no name. */
const dtLocalZone = (millis) => {
  const offset = -new Date(millis).getTimezoneOffset() * 60e6;
  return offset === 0 ? DT_UTC : dtZone(offset, null);
};

/** `replace(**changes)` for a date, datetime or time: a new one, checked as a new one is. */
function dtReplace(value, args, named, fields, make) {
  if (args.length > fields.length) {
    throw pyError("TypeError", `replace() takes at most ${fields.length} arguments (${args.length} given)`);
  }
  for (const key of Object.keys(named)) {
    if (!fields.includes(key)) throw pyError("TypeError", `replace() got an unexpected keyword argument '${key}'`);
  }
  return make(...fields.map((field, i) => (i < args.length ? args[i] : Object.hasOwn(named, field) ? named[field] : value[field])));
}

/** A method's arguments, by position then name, with defaults: `params` is [[name, default], ...]. */
function dtArgs(name, args, named, params) {
  if (args.length > params.length) {
    throw pyError("TypeError", `${name}() takes at most ${params.length} argument${params.length === 1 ? "" : "s"} (${args.length} given)`);
  }
  return params.map(([param, fallback], i) => {
    if (i < args.length) {
      if (Object.hasOwn(named, param)) throw pyError("TypeError", `argument for ${name}() given by name ('${param}') and position (${i + 1})`);
      return args[i];
    }
    if (Object.hasOwn(named, param)) return named[param];
    if (fallback === undefined) throw pyError("TypeError", `${name}() missing required argument '${param}' (pos ${i + 1})`);
    return fallback;
  });
}

const DT_DATE_FIELDS = ["year", "month", "day"];
const DT_TIME_FIELDS = ["hour", "minute", "second", "microsecond", "tzinfo"];
const DT_DATETIME_FIELDS = [...DT_DATE_FIELDS, ...DT_TIME_FIELDS, "fold"];

const DtDate = dtClass("date", DT_DATE_FIELDS, {
  text: (value, forStr) => (forStr ? dtDateText(value) : `datetime.date(${value.year}, ${value.month}, ${value.day})`),
  compare: (a, b) => (isDtDate(b) ? dtDayOf(a) - dtDayOf(b) : undefined), // hook for compare
  hash: (value) => "d" + dtDayOf(value),
  operate: (symbol, value, other, reflected) => { // hook for operate
    if (isDtDelta(other) && (symbol === "+" || (symbol === "-" && !reflected))) {
      return dtDateFrom(dtDayOf(value) + (symbol === "+" ? other.days : -other.days));
    }
    if (symbol === "-" && isDtDate(other) && !reflected) return pyDtTimedelta(dtDayOf(value) - dtDayOf(other));
    return undefined;
  },
  format: (value, spec) => (spec === "" ? dtDateText(value) : dtStrftime(value, spec)), // hook for pyFormat
  methods: {
    isoformat: (value, args, named) => (dtArgs("isoformat", args, named, []), dtDateText(value)), // method
    strftime: (value, args, named) => dtStrftime(value, ...dtArgs("strftime", args, named, [["format"]])), // method
    weekday: (value) => (dtDayOf(value) + 6) % 7, // method
    isoweekday: (value) => ((dtDayOf(value) + 6) % 7) + 1, // method
    toordinal: (value) => dtDayOf(value), // method
    ctime: (value) => dtStrftime(value, "%a %b %e %H:%M:%S %Y"), // method
    replace: (value, args, named) => dtReplace(value, args, named, DT_DATE_FIELDS, pyDtDate), // method
  },
});

const DtDatetime = dtClass("datetime", DT_DATETIME_FIELDS, {
  offsetOf: dtOffsetOf,
  nameOf: dtTzname,
  text: (value, forStr) =>
    forStr
      ? `${dtDateText(value)} ${dtClockText(value)}`
      : `datetime.datetime(${dtReprTail(value, [value.year, value.month, value.day])})`,
  compare: dtDatetimeCompare, // hook for compare
  eq: (a, b) => { // hook for eq
    if (!isDtDatetime(b) || !a.tzinfo !== !b.tzinfo) return false;
    // Across zones, a time whose offset is one of two equals nothing, as PEP 495 says.
    if (a.tzinfo !== b.tzinfo && a.tzinfo && (dtFoldMatters(a) || dtFoldMatters(b))) return false;
    return dtDatetimeCompare(a, b) === 0;
  },
  hash: (value) => "t" + dtUtc(value, 0).join(":"),
  operate: (symbol, value, other, reflected) => { // hook for operate
    if (isDtDelta(other) && (symbol === "+" || (symbol === "-" && !reflected))) {
      const micros = Number(dtMicros(other)) * (symbol === "+" ? 1 : -1);
      return dtMoment(dtDayOf(value), dtClockOf(value) + micros, value.tzinfo);
    }
    if (symbol === "-" && isDtDatetime(other) && !reflected) {
      if (!value.tzinfo !== !other.tzinfo) throw pyError("TypeError", "can't subtract offset-naive and offset-aware datetimes");
      // In the same zone, by their clocks, as CPython subtracts them.
      const same = value.tzinfo === other.tzinfo;
      const [a, b] = same ? [[dtDayOf(value), dtClockOf(value)], [dtDayOf(other), dtClockOf(other)]] : [dtUtc(value), dtUtc(other)];
      return dtDelta(BigInt(a[0] - b[0]) * 86400000000n + BigInt(a[1] - b[1]));
    }
    return undefined;
  },
  format: (value, spec) => (spec === "" ? `${dtDateText(value)} ${dtClockText(value)}` : dtStrftime(value, spec)), // hook for pyFormat
  methods: {
    isoformat: (value, args, named) => { // method
      const [sep, timespec] = dtArgs("isoformat", args, named, [["sep", "T"], ["timespec", "auto"]]);
      if (typeof sep !== "string" || [...sep].length !== 1) {
        throw pyError("TypeError", `isoformat() argument 1 must be a unicode character, not ${typeOf(sep)}`);
      }
      return dtDateText(value) + sep + dtClockText(value, timespec);
    },
    strftime: (value, args, named) => dtStrftime(value, ...dtArgs("strftime", args, named, [["format"]])), // method
    date: (value) => dtNew(DtDate, { year: value.year, month: value.month, day: value.day }), // method
    time: (value) => pyDtTime(value.hour, value.minute, value.second, value.microsecond, null), // method
    timetz: (value) => pyDtTime(value.hour, value.minute, value.second, value.microsecond, value.tzinfo), // method
    weekday: (value) => (dtDayOf(value) + 6) % 7, // method
    isoweekday: (value) => ((dtDayOf(value) + 6) % 7) + 1, // method
    toordinal: (value) => dtDayOf(value), // method
    timestamp: (value) => dtEpoch(value) / 1e6, // method
    utcoffset: dtOffsetDelta, // method
    tzname: dtTzname, // method
    dst: (value) => { // method
      const zone = value.tzinfo;
      if (!zone || zone[RECORD].fixed) return null;
      return zone[RECORD].methods.dst(zone, [value], {});
    },
    ctime: (value) => dtStrftime(value, "%a %b %e %H:%M:%S %Y"), // method
    astimezone: (value, args, named) => { // method
      const [zone] = dtArgs("astimezone", args, named, [["tz", null]]);
      const micros = dtEpoch(value);
      return dtAt(micros, zone ?? dtLocalZone(Math.floor(micros / 1000)));
    },
    replace: (value, args, named) => dtReplace(value, args, named, DT_DATETIME_FIELDS, pyDtDatetime), // method
  },
});

const DtTime = dtClass("time", DT_TIME_FIELDS, {
  offsetOf: dtTimeOffset,
  nameOf: dtTimeTzname,
  text: (value, forStr) => (forStr ? dtClockText(value) : `datetime.time(${dtReprTail(value, [])})`),
  compare: dtTimeCompare, // hook for compare
  eq: (a, b) => isDtTime(b) && !a.tzinfo === !b.tzinfo && dtTimeCompare(a, b) === 0, // hook for eq
  hash: (value) => "c" + (dtClockOf(value) - (dtTimeOffset(value) ?? 0)),
  format: (value, spec) => (spec === "" ? dtClockText(value) : dtStrftime(value, spec)), // hook for pyFormat
  methods: {
    isoformat: (value, args, named) => dtClockText(value, ...dtArgs("isoformat", args, named, [["timespec", "auto"]])), // method
    strftime: (value, args, named) => dtStrftime(value, ...dtArgs("strftime", args, named, [["format"]])), // method
    utcoffset: dtOffsetDelta, // method
    tzname: dtTimeTzname, // method
    replace: (value, args, named) => dtReplace(value, args, named, DT_TIME_FIELDS, pyDtTime), // method
  },
});

/** `date(year, month, day)`. */
export function pyDtDate(year, month, day) {
  [year, month, day] = dtCheckDate(year, month, day);
  return dtNew(DtDate, { year, month, day });
}

/** `datetime(year, month, day, hour=0, minute=0, second=0, microsecond=0, tzinfo=None, *, fold=0)`. */
export function pyDtDatetime(year, month, day, hour = 0, minute = 0, second = 0, microsecond = 0, tzinfo = null, fold = 0) {
  [year, month, day] = dtCheckDate(year, month, day);
  [hour, minute, second, microsecond] = dtCheckTime(hour, minute, second, microsecond, tzinfo);
  fold = dtInt(fold);
  if (fold !== 0 && fold !== 1) throw pyError("ValueError", `fold must be either 0 or 1, not ${fold}`);
  return dtNew(DtDatetime, { year, month, day, hour, minute, second, microsecond, tzinfo, fold });
}

/** `time(hour=0, minute=0, second=0, microsecond=0, tzinfo=None)`. */
export function pyDtTime(hour = 0, minute = 0, second = 0, microsecond = 0, tzinfo = null) {
  [hour, minute, second, microsecond] = dtCheckTime(hour, minute, second, microsecond, tzinfo);
  return dtNew(DtTime, { hour, minute, second, microsecond, tzinfo });
}

/** `date.today()`: the browser's local date. */
export function pyDtToday() {
  // As the date of a local datetime, but without making one: an app that
  // only uses dates then ships no datetime.
  const at = new Date(Date.now());
  return pyDtDate(at.getFullYear(), at.getMonth() + 1, at.getDate());
}

/** `datetime.now(tz=None)`: the browser's local time, or the time in `tz`. */
export function pyDtNow(tz = null) {
  return dtAt(Date.now() * 1000, tz);
}

/** `datetime.today()`: the browser's local time. */
export function pyDtDatetimeToday() {
  return dtAt(Date.now() * 1000, null);
}

const pyDtDateOf = (value) => dtNew(DtDate, { year: value.year, month: value.month, day: value.day });

/** `date.fromtimestamp(ts)` and `datetime.fromtimestamp(ts, tz=None)`. */
export function pyDtDateFromtimestamp(timestamp) {
  return pyDtDateOf(pyDtFromtimestamp(timestamp));
}
export function pyDtFromtimestamp(timestamp, tz = null) {
  if (!isNum(timestamp)) throw pyError("TypeError", `'${typeOf(timestamp)}' object cannot be interpreted as an integer`);
  const [n, d] = dtRatio(Number(timestamp));
  return dtAt(Number(dtRound(n * 1000000n, d)), tz);
}

/** `date.fromordinal(n)`. */
export function pyDtFromordinal(n) {
  n = dtInt(n);
  if (n < 1 || n > 3652059) throw pyError("ValueError", `ordinal must be >= 1`);
  return dtDateFrom(n);
}

/** `date.fromisoformat(text)`: `2024-01-31`, `20240131`, `2024-W05-3`. */
export function pyDtDateFromisoformat(text) {
  if (typeof text !== "string") throw pyError("TypeError", `fromisoformat: argument must be str`);
  return dtIsoDate(text) ?? dtBadIso(text);
}

const dtBadIso = (text) => {
  throw pyError("ValueError", `Invalid isoformat string: ${repr(text)}`);
};

/** A date written as ISO 8601 says: extended or basic, by month and day or by week. */
function dtIsoDate(text) {
  let found = /^(\d{4})-?W(\d\d)(?:-?([1-7]))?$/.exec(text);
  if (found) {
    const [year, week, day] = [Number(found[1]), Number(found[2]), Number(found[3] ?? 1)];
    const first = dtOrdinal(year, 1, 1);
    const weekday = (first + 6) % 7;
    const monday = first - weekday + (weekday > 3 ? 7 : 0);
    const lastWeek = dtIso({ year, month: 12, day: 28 })[1];
    if (week < 1 || week > lastWeek) throw pyError("ValueError", `Invalid week: ${week}`);
    return dtDateFrom(monday + (week - 1) * 7 + day - 1);
  }
  found = /^(\d{4})-(\d\d)-(\d\d)$/.exec(text) ?? /^(\d{4})(\d\d)(\d\d)$/.exec(text);
  return found ? pyDtDate(Number(found[1]), Number(found[2]), Number(found[3])) : null;
}

/** `datetime.fromisoformat(text)`: an ISO date, then any one character, then a time and offset. */
export function pyDtFromisoformat(text) {
  if (typeof text !== "string") throw pyError("TypeError", `fromisoformat: argument must be str`);
  const dateLength = /^\d{4}-/.test(text) ? (text[5] === "W" ? (text[8] === "-" ? 10 : 8) : 10) : text[4] === "W" ? (/^\d{4}W\d\d\d/.test(text) ? 8 : 7) : 8;
  const date = dtIsoDate(text.slice(0, dateLength));
  if (!date) dtBadIso(text);
  if (text.length === dateLength) return pyDtDatetime(date.year, date.month, date.day);
  const rest = text.slice(dateLength + 1);
  const found = /^(\d\d)(?::?(\d\d)(?::?(\d\d)(?:[.,](\d{1,6})\d*)?)?)?(?:(Z)|([+-])(\d\d)(?::?(\d\d)(?::?(\d\d)(?:[.,](\d{1,6}))?)?)?)?$/.exec(rest);
  if (!found || [...text.slice(dateLength, dateLength + 1)].length !== 1) dtBadIso(text);
  const [, hour, minute = "0", second = "0", fraction = "", zulu, sign, zh, zm = "0", zs = "0", zf = ""] = found;
  let tzinfo = null;
  if (zulu) tzinfo = DT_UTC;
  else if (sign) {
    const micros = ((Number(zh) * 60 + Number(zm)) * 60 + Number(zs)) * 1e6 + Number(zf.padEnd(6, "0") || 0);
    tzinfo = micros === 0 ? DT_UTC : pyDtTimezone(pyDtTimedelta(0, 0, (sign === "-" ? -1 : 1) * micros));
  }
  if (hour === "24") {
    if (minute !== "0" && Number(minute) || Number(second) || fraction && Number(fraction)) dtBadIso(text);
    return dtMoment(dtDayOf(date) + 1, 0, tzinfo);
  }
  return pyDtDatetime(date.year, date.month, date.day, Number(hour), Number(minute), Number(second),
    Number(fraction.padEnd(6, "0") || 0), tzinfo);
}

/** `time.fromisoformat(text)`. */
export function pyDtTimeFromisoformat(text) {
  if (typeof text !== "string") throw pyError("TypeError", `fromisoformat: argument must be str`);
  const moment = (() => {
    try {
      return pyDtFromisoformat("2000-01-01T" + text.replace(/^T/, ""));
    } catch (error) {
      // A time that is not ISO says so in its own words; an hour of 25 says what Python says.
      return error.message.startsWith("Invalid isoformat") ? dtBadIso(text) : (() => { throw error; })();
    }
  })();
  return pyDtTime(moment.hour, moment.minute, moment.second, moment.microsecond, moment.tzinfo);
}

/** `datetime.strptime(text, format)`. */
export function pyDtStrptime(text, format) {
  return dtStrptime(text, format);
}

/** `datetime.combine(date, time, tzinfo=time.tzinfo)`. */
export function pyDtCombine(date, time, tzinfo) {
  if (!isDtDate(date) && !isDtDatetime(date)) throw pyError("TypeError", `combine() argument 1 must be datetime.date, not ${typeOf(date)}`);
  if (!isDtTime(time)) throw pyError("TypeError", `combine() argument 2 must be datetime.time, not ${typeOf(time)}`);
  return pyDtDatetime(date.year, date.month, date.day, time.hour, time.minute, time.second, time.microsecond,
    tzinfo === undefined ? time.tzinfo : tzinfo);
}

/** A library record's own format spec, or Python's TypeError when it has none for this one. */
function dtRecordFormat(value, spec) {
  const own = value[RECORD].format(value, spec);
  if (own !== undefined) return own;
  throw pyError("TypeError", `unsupported format string passed to ${typeOf(value)}.__format__`);
}

/** `value.name(...)`: a method of a library value, such as a date's `strftime` or a Counter's `most_common`. */
export function pyMethod(value, name, args, named = {}) {
  const method = libraryHooks(value)?.methods?.[name];
  if (!method) throw pyError("AttributeError", `'${typeOf(value)}' object has no attribute '${name}'`);
  return method(value, args, named);
}

// --- collections -------------------------------------------------------------
//
// `from collections import Counter, defaultdict`, as CPython's are: each is
// a dict, so everything a dict does it does, wrapped so that reading a key
// it lacks gives what Python gives: a Counter's 0, or a defaultdict's new
// value. What else each does (a Counter's `most_common()` and arithmetic,
// both reprs) is in its hooks, which the runtime's core functions reach
// through lines marked `// record hook`, as for a date.

const COLLECTION = Symbol("collection");

/** A dict with `kind`'s hooks, whose missing keys go to `kind.missing`. */
function colDict(kind) {
  const target = {};
  Object.defineProperty(target, COLLECTION, { value: kind });
  return new Proxy(target, {
    get(dict, key, receiver) {
      // Only a key of the dict's own: not a symbol, nor a name every object has, nor what `await` asks.
      if (typeof key !== "string" || Object.hasOwn(dict, key) || key in Object.prototype || key === "then" || key === "toJSON") {
        return Reflect.get(dict, key, receiver);
      }
      return kind.missing(receiver, key);
    },
  });
}

/** A library value's hooks: a record's, such as a date's, or a collection's, such as a Counter's. */
const libraryHooks = (value) => (isRecord(value) ? value[RECORD] : value?.[COLLECTION]);
const hooked = (value) => libraryHooks(value) !== undefined;

/** `counter` plus (or, with `sign` -1, minus) what `from` counts: a dict's counts, or each item of a list or str once. */
function counterAdd(counter, from, sign) {
  if (from === null || from === undefined) return null;
  if (isDict(from)) {
    for (const name of Object.keys(from)) {
      const count = from[name];
      putItem(counter, name, keyUnder(from, name), sign > 0 ? pyAdd(counter[name], count) : pySub(counter[name], count));
    }
  } else {
    for (const item of toList(from)) {
      const name = keyName(item);
      putItem(counter, name, item, pyAdd(counter[name], sign));
    }
  }
  return null;
}

/** `most_common()`'s order: by count, highest first, ties in the order first counted. */
const counterOrder = (counter) => sorted(dictEntries(counter), (entry) => entry[1], true).map(tuple);

/** A Counter's operator, as CPython's Counter keeps only the counts above zero. */
function counterOperate(symbol, counter, other, reflected) {
  const result = pyColCounter();
  if (symbol === "pos" || symbol === "neg") {
    for (const name of Object.keys(counter)) {
      const value = symbol === "pos" ? counter[name] : pySub(0, counter[name]);
      if (pyGt(value, 0)) putItem(result, name, keyUnder(counter, name), value);
    }
    return result;
  }
  if (!other?.[COLLECTION]?.counter) return undefined;
  const [a, b] = reflected ? [other, counter] : [counter, other];
  const keys = [...new Set([...Object.keys(a), ...Object.keys(b)])];
  const pick = { "+": (x, y) => pyAdd(x, y), "-": (x, y) => pySub(x, y), "|": (x, y) => (pyLt(x, y) ? y : x), "&": (x, y) => (pyLt(x, y) ? x : y) }[symbol];
  if (!pick) return undefined;
  for (const name of keys) {
    const value = pick(a[name], b[name]);
    if (pyGt(value, 0)) putItem(result, name, keyUnder(Object.hasOwn(a, name) ? a : b, name), value);
  }
  return result;
}

const COUNTER = {
  name: "Counter",
  counter: true,
  missing: () => 0,
  // Written from the ordered pairs: a JavaScript object would put keys like "3" first.
  text: (counter) => {
    const pairs = counterOrder(counter).map(([key, count]) => `${repr(key)}: ${repr(count)}`);
    return pairs.length ? `Counter({${pairs.join(", ")}})` : "Counter()";
  },
  eq: (a, b) => { // hook for eq
    if (!b?.[COLLECTION]?.counter) return undefined;
    return [...Object.keys(a), ...Object.keys(b)].every((key) => eq(a[key], b[key]));
  },
  update: (counter, other) => counterAdd(counter, other, 1),
  operate: counterOperate, // hook for operate
  methods: {
    most_common: (counter, args) => { // method
      const n = args[0] ?? null;
      const order = counterOrder(counter);
      return n === null ? order : order.slice(0, Math.max(0, integer(n)));
    },
    total: (counter) => Object.values(counter).reduce((sum, count) => pyAdd(sum, count), 0), // method
    elements: (counter) => dictEntries(counter).flatMap(([key, count]) => Array(Math.max(0, integer(count))).fill(key)), // method
    update: (counter, args) => counterAdd(counter, args[0], 1), // method
    subtract: (counter, args) => counterAdd(counter, args[0], -1), // method
  },
};

/** `Counter(iterable)`: how many times each item comes, as a dict. */
export function pyColCounter(iterable = null) {
  const counter = colDict(COUNTER);
  if (
    iterable !== null && !isDict(iterable) && !Array.isArray(iterable) && typeof iterable !== "string" && !isSet(iterable) &&
    !isIterator(iterable)
  ) {
    throw pyError("TypeError", `'${typeOf(iterable)}' object is not iterable`);
  }
  counterAdd(counter, iterable, 1);
  return counter;
}

/** A defaultdict's factories, by the type that names them: `defaultdict(list)`. */
const DEFAULTS = {
  int: () => 0,
  float: () => 0,
  str: () => "",
  bool: () => false,
  list: () => [],
  dict: () => ({}),
  set: () => new PySet(),
  tuple: () => tuple([]),
};

/** `defaultdict(default_factory, mapping)`: a dict whose missing key gets a new value. */
export function pyColDefaultdict(factory = null, initial = null) {
  if (factory !== null && !Object.hasOwn(DEFAULTS, factory)) {
    throw pyError("TypeError", "first argument must be callable or None");
  }
  const dict = colDict({
    name: "collections.defaultdict",
    missing: (self, key) => {
      if (factory === null) throw pyError("KeyError", repr(key));
      const value = DEFAULTS[factory]();
      setItem(self, key, value);
      return value;
    },
    text: (self) => `defaultdict(${factory === null ? "None" : `<class '${factory}'>`}, ${repr({ ...self })})`,
    operate: (symbol, self, other, reflected) => { // hook for pyBitOr
      if (symbol !== "|" || !isDict(other)) return undefined;
      const joined = pyColDefaultdict(factory, reflected ? other : self);
      pyUpdate(joined, reflected ? self : other);
      return joined;
    },
  });
  if (initial !== null) pyUpdate(dict, initial);
  return dict;
}
// --- deque: a list that adds and takes at either end, perhaps at most so long.
//
// A deque is an array, so `len()`, indexing, `in` and loops treat it as
// they treat a list, as fast; it adds Python's own name, repr and `==`, and
// its methods, through `pyMethod`. With a `maxlen`, adding at one end drops
// from the other once it is full.

/** A deque of `items`, at most `maxlen` of them, the last ones. */
function dequeOf(items, maxlen) {
  const made = new PyDeque();
  made.maxlen = maxlen;
  for (const item of items) dequeAdd1(made, item, false);
  return made;
}

/** Add `item` at the right end, or the left; a full deque drops one from the other. */
function dequeAdd1(deque, item, left) {
  if (deque.maxlen === 0) return;
  if (deque.maxlen !== null && deque.length === deque.maxlen) {
    if (left) deque.pop();
    else deque.shift();
  }
  if (left) deque.unshift(item);
  else deque.push(item);
}

function dequeText(deque) {
  const items = "deque([" + deque.map(repr).join(", ") + "]";
  return deque.maxlen === null ? items + ")" : `${items}, maxlen=${deque.maxlen})`;
}

/** `a + b`: two deques, as one, `a`'s `maxlen` kept. */
function dequeAdd(a, b) {
  if (!(a instanceof PyDeque && b instanceof PyDeque)) {
    const kind = typeOf(a) === "collections.deque" ? "deque" : typeOf(a);
    if (a instanceof PyDeque) throw pyError("TypeError", `can only concatenate deque (not "${typeOf(b)}") to deque`);
    throw pyError("TypeError", `can only concatenate ${kind} (not "deque") to ${kind}`);
  }
  return dequeOf([...a, ...b], a.maxlen);
}

/** A deque method's one argument, or Python's TypeError for another count. */
function dequeArg(name, args, fewest = 1) {
  if (args.length < fewest || args.length > 1) {
    const takes = fewest ? "exactly one argument" : "at most 1 argument";
    throw pyError("TypeError", `deque.${name}() takes ${takes} (${args.length} given)`);
  }
  return args[0];
}

const dequeEmpty = (deque) => {
  if (deque.length === 0) throw pyError("IndexError", "pop from an empty deque");
};

class PyDeque extends Array {
  // What `map` and `slice` make of one is a plain list.
  static get [Symbol.species]() {
    return Array;
  }
}

PyDeque.prototype[NOT_DICT] = "deque";
PyDeque.prototype[COLLECTION] = {
  name: "collections.deque",
  methods: {
    append: (deque, args) => (dequeAdd1(deque, dequeArg("append", args), false), null), // method
    appendleft: (deque, args) => (dequeAdd1(deque, dequeArg("appendleft", args), true), null), // method
    extend: (deque, args) => { // method
      for (const item of [...toList(dequeArg("extend", args))]) dequeAdd1(deque, item, false);
      return null;
    },
    extendleft: (deque, args) => { // method
      for (const item of [...toList(dequeArg("extendleft", args))]) dequeAdd1(deque, item, true);
      return null;
    },
    pop: (deque) => (dequeEmpty(deque), deque.pop()), // method
    popleft: (deque) => (dequeEmpty(deque), deque.shift()), // method
    insert: (deque, args) => { // method
      if (args.length !== 2) throw pyError("TypeError", `insert expected 2 arguments, got ${args.length}`);
      if (deque.maxlen !== null && deque.length === deque.maxlen) throw pyError("IndexError", "deque already at its maximum size");
      let at = integer(args[0]);
      if (at < 0) at = Math.max(0, deque.length + at);
      deque.splice(Math.min(at, deque.length), 0, args[1]);
      return null;
    },
    remove: (deque, args) => { // method
      const at = deque.findIndex((item) => eq(item, dequeArg("remove", args)));
      if (at < 0) throw pyError("ValueError", "deque.remove(x): x not in deque");
      deque.splice(at, 1);
      return null;
    },
    rotate: (deque, args) => { // method
      const steps = args.length ? integer(dequeArg("rotate", args, 0)) : 1;
      if (deque.length > 1) {
        const n = ((steps % deque.length) + deque.length) % deque.length;
        deque.unshift(...deque.splice(deque.length - n, n));
      }
      return null;
    },
    reverse: (deque) => (deque.reverse(), null), // method
    clear: (deque) => ((deque.length = 0), null), // method
  },
};

/** `deque(iterable=(), maxlen=None)`. */
export function pyColDeque(iterable = null, maxlen = null) {
  if (maxlen !== null) {
    if (!isInt(maxlen)) throw pyError("TypeError", "an integer is required");
    maxlen = Number(maxlen);
    if (maxlen < 0) throw pyError("ValueError", "maxlen must be non-negative");
  }
  return dequeOf(iterable === null ? [] : [...toList(iterable)], maxlen);
}

// --- itertools and functools.reduce -----------------------------------------
//
// `import itertools`, as CPython's itertools does it, each giving a list
// where CPython gives an iterator, as `map` and `filter` do here: the same
// items, in the same order, with CPython's errors. A function argument
// arrives as a JavaScript function. The endless ones, `count` and `cycle`,
// are not compiled: no list holds them.

const itItems = (iterable) => [...toList(iterable)];

/** `chain(*iterables)`, and `chain.from_iterable(iterable)`. */
export function pyItChain(...iterables) {
  return iterables.flatMap(itItems);
}
export function pyItChainFromIterable(iterables) {
  return itItems(iterables).flatMap(itItems);
}

/** `accumulate(iterable, func=None, *, initial=None)`: running totals, or running `func`. */
export function pyItAccumulate(iterable, func = null, initial = null) {
  const out = initial === null ? [] : [initial];
  let total = initial;
  let first = initial === null;
  for (const item of toList(iterable)) {
    total = first ? item : func === null ? pyAdd(total, item) : func(total, item);
    first = false;
    out.push(total);
  }
  return out;
}

/** `groupby(iterable, key=None)`: each run of items with equal keys, as (key, items). */
export function pyItGroupby(iterable, key = null) {
  const out = [];
  for (const item of toList(iterable)) {
    const value = key === null ? item : key(item);
    const last = out.at(-1);
    if (last && eq(last[0], value)) last[1].push(item);
    else out.push([value, [item]]);
  }
  return out.map(tuple);
}

/** `r`, checked as CPython checks it. */
function itCount(r) {
  r = integer(r);
  if (r < 0) throw pyError("ValueError", "r must be non-negative");
  return r;
}

/** CPython's index walk for combinations: every `r` positions, in order. */
function itPositions(n, r, again) {
  const out = [];
  const at = Array(r).fill(0).map((_, i) => (again ? 0 : i));
  if (r > n && !again) return out;
  if (n === 0 && r > 0) return out;
  for (;;) {
    out.push([...at]);
    let i = r - 1;
    while (i >= 0 && at[i] === (again ? n - 1 : i + n - r)) i--;
    if (i < 0) return out;
    at[i]++;
    for (let j = i + 1; j < r; j++) at[j] = again ? at[i] : at[j - 1] + 1;
  }
}

/** `combinations(iterable, r)` and `combinations_with_replacement(iterable, r)`. */
export function pyItCombinations(iterable, r) {
  const items = itItems(iterable);
  return itPositions(items.length, itCount(r), false).map((at) => tuple(at.map((i) => items[i])));
}
export function pyItCombinationsWithReplacement(iterable, r) {
  const items = itItems(iterable);
  return itPositions(items.length, itCount(r), true).map((at) => tuple(at.map((i) => items[i])));
}

/** `permutations(iterable, r=None)`, in CPython's order. */
export function pyItPermutations(iterable, r = null) {
  const items = itItems(iterable);
  const size = r === null ? items.length : itCount(r);
  const out = [];
  const walk = (chosen, left) => {
    if (chosen.length === size) {
      out.push(tuple(chosen.map((i) => items[i])));
      return;
    }
    for (const i of left) walk([...chosen, i], left.filter((j) => j !== i));
  };
  if (size <= items.length) walk([], items.map((_, i) => i));
  return out;
}

/** `product(*iterables, repeat=1)`: every pick of one from each, the last changing fastest. */
export function pyItProduct(repeat, ...iterables) {
  repeat = integer(repeat);
  if (repeat < 0) throw pyError("ValueError", "repeat argument cannot be negative");
  const pools = Array.from({ length: repeat }, () => iterables.map(itItems)).flat();
  let out = [[]];
  for (const pool of pools) out = out.flatMap((head) => pool.map((item) => [...head, item]));
  return out.map(tuple);
}

/** `islice(iterable, stop)` or `islice(iterable, start, stop[, step])`. */
export function pyItIslice(iterable, start, stop, step = null) {
  if (stop === undefined) [start, stop] = [null, start];
  const index = (value, what) => {
    if (value === null) return null;
    if (!isInt(value) || value < 0) {
      throw pyError("ValueError", `${what} for islice() must be None or an integer: 0 <= x <= sys.maxsize.`);
    }
    return Number(value);
  };
  const [first, last] = [index(start, "Indices") ?? 0, index(stop, "Stop argument")];
  if (step !== null && (!isInt(step) || step < 1)) {
    throw pyError("ValueError", "Step for islice() must be a positive integer or None.");
  }
  const by = step === null ? 1 : Number(step);
  const items = itItems(iterable);
  const out = [];
  for (let i = first; i < items.length && (last === null || i < last); i += by) out.push(items[i]);
  return out;
}

/** `zip_longest(*iterables, fillvalue=None)`. */
export function pyItZipLongest(fillvalue, ...iterables) {
  const lists = iterables.map(itItems);
  const longest = Math.max(0, ...lists.map((list) => list.length));
  return Array.from({ length: longest }, (_, i) => tuple(lists.map((list) => (i < list.length ? list[i] : fillvalue))));
}

/** `pairwise(iterable)`: each item with the next. */
export function pyItPairwise(iterable) {
  const items = itItems(iterable);
  return items.slice(1).map((item, i) => tuple([items[i], item]));
}

/** `batched(iterable, n, *, strict=False)`: tuples of `n`, the last perhaps shorter. */
export function pyItBatched(iterable, n, strict = false) {
  n = integer(n);
  if (n < 1) throw pyError("ValueError", "n must be at least one");
  const items = itItems(iterable);
  const out = [];
  for (let i = 0; i < items.length; i += n) {
    const batch = items.slice(i, i + n);
    if (truthy(strict) && batch.length < n) throw pyError("ValueError", "batched(): incomplete batch");
    out.push(tuple(batch));
  }
  return out;
}

/** `compress(data, selectors)`: the items whose selector is true. */
export function pyItCompress(data, selectors) {
  const keep = itItems(selectors);
  return itItems(data).filter((_, i) => i < keep.length && truthy(keep[i]));
}

/** `takewhile(predicate, iterable)`, `dropwhile(...)` and `filterfalse(...)`. */
export function pyItTakewhile(predicate, iterable) {
  const items = itItems(iterable);
  const stop = items.findIndex((item) => !truthy(predicate(item)));
  return stop < 0 ? items : items.slice(0, stop);
}
export function pyItDropwhile(predicate, iterable) {
  const items = itItems(iterable);
  const start = items.findIndex((item) => !truthy(predicate(item)));
  return start < 0 ? [] : items.slice(start);
}
export function pyItFilterfalse(predicate, iterable) {
  return itItems(iterable).filter((item) => !truthy(predicate === null ? item : predicate(item)));
}

/** `repeat(object, times)`. */
export function pyItRepeat(object, times) {
  return Array(Math.max(0, integer(times))).fill(object);
}

/** `functools.reduce(function, iterable[, initial])`. */
export function pyFtReduce(func, iterable, initial) {
  const items = itItems(iterable);
  if (initial === undefined) {
    if (!items.length) throw pyError("TypeError", "reduce() of empty iterable with no initial value");
    initial = items.shift();
  }
  return items.reduce((total, item) => func(total, item), initial);
}
// --- statistics and string ---------------------------------------------------
//
// `import statistics`, as CPython's: sums, means and variances are worked
// out in exact fractions (BigInts here) and rounded once, so they give
// CPython's answer to the last digit, and `stdev` is the correctly rounded
// square root of an exact fraction, as CPython's is. Errors are its
// StatisticsError, a ValueError, with its messages.

const statBits = (n) => (n === 0n ? 0 : n.toString(2).length);

/** A number as an exact fraction [numerator, denominator]: CPython's `as_integer_ratio()`. */
function statRatio(x) {
  if (typeof x === "boolean") x = Number(x);
  if (typeof x !== "number") throw pyError("TypeError", `can't convert type '${typeOf(x)}' to numerator/denominator`);
  if (Number.isInteger(x)) return [BigInt(x), 1n];
  let [m, d] = [x, 1n];
  while (!Number.isInteger(m)) [m, d] = [m * 2, d * 2n];
  return [BigInt(m), d];
}

/** `num / den` as the nearest float, ties to even: CPython's int / int, and `float(Fraction)`. */
function statFloat(num, den) {
  if (den < 0n) [num, den] = [-num, -den];
  if (num === 0n) return 0;
  const negative = num < 0n;
  if (negative) num = -num;
  // A quotient of at least 55 bits, with a sticky last bit for what is left,
  // rounds once, correctly, when it becomes a float.
  const shift = 55 - (statBits(num) - statBits(den));
  let [q, r] = shift >= 0 ? [(num << BigInt(shift)) / den, (num << BigInt(shift)) % den] : [num / (den << BigInt(-shift)), num % (den << BigInt(-shift))];
  if (r !== 0n) q |= 1n;
  const result = Number(q) * 2 ** (-shift >> 1) * 2 ** (-shift - (-shift >> 1));
  return negative ? -result : result;
}

/** The exact sum of numbers: [numerator, denominator, count], or the float sum of the infinite ones and NaNs, as `special`. */
function statSum(values) {
  let [num, den, count, special] = [0n, 1n, 0, null];
  for (const x of values) {
    count++;
    if (typeof x === "number" && !Number.isFinite(x)) {
      special = (special ?? 0) + x;
      continue;
    }
    const [n, d] = statRatio(x);
    if (d > den) [num, den] = [num * (d / den), d];
    num += n * (den / d);
  }
  return { num, den, count, special };
}

const statError = (message) => pyError("StatisticsError", message);
const statList = (data) => [...toList(data)];

/** `math.fsum(iterable)`: the exact sum of the floats, rounded once. */
export function pyMathFsum(iterable) {
  const items = statList(iterable).map(mathReal);
  if (items.some(Number.isNaN)) return NaN;
  const [up, down] = [items.includes(Infinity), items.includes(-Infinity)];
  if (up && down) throw pyError("ValueError", "-inf + inf in fsum");
  if (up || down) return up ? Infinity : -Infinity;
  const { num, den } = statSum(items);
  const total = statFloat(num, den);
  if (!Number.isFinite(total)) throw pyError("OverflowError", "intermediate overflow in fsum");
  return total;
}

/** `math.sumprod(p, q)`, exactly, then rounded once. */
function statSumprod(p, q) {
  if (p.length !== q.length) throw pyError("ValueError", "Inputs are not the same length");
  let [num, den, special] = [0n, 1n, null];
  for (let i = 0; i < p.length; i++) {
    const [a, b] = [mathReal(p[i]), mathReal(q[i])];
    if (!Number.isFinite(a) || !Number.isFinite(b)) {
      special = (special ?? 0) + a * b;
      continue;
    }
    const [[n1, d1], [n2, d2]] = [statRatio(a), statRatio(b)];
    const [n, d] = [n1 * n2, d1 * d2];
    if (d > den) [num, den] = [num * (d / den), d];
    num += n * (den / d);
  }
  return special ?? statFloat(num, den);
}

/** The integer square root of a BigInt. */
function statIsqrt(n) {
  if (n < 2n) return n;
  let x = 1n << BigInt(Math.ceil(statBits(n) / 2));
  for (;;) {
    const y = (x + n / x) >> 1n;
    if (y >= x) return x;
    x = y;
  }
}

/** CPython's `_float_sqrt_of_frac`: the square root of n/m, correctly rounded. */
function statSqrtOfFrac(n, m) {
  const rto = (a, b) => {
    const root = statIsqrt(a / b);
    return root | (root * root * b !== a ? 1n : 0n);
  };
  const q = Math.floor((statBits(n) - statBits(m) - 109) / 2);
  return q >= 0 ? statFloat(rto(n, m << BigInt(2 * q)) << BigInt(q), 1n) : statFloat(rto(n << BigInt(-2 * q), m), 1n << BigInt(-q));
}

/** `mean(data)`. */
export function pyStatMean(data) {
  const { num, den, count, special } = statSum(statList(data));
  if (count < 1) throw statError("mean requires at least one data point");
  return special !== null ? special / count : statFloat(num, den * BigInt(count));
}

/** `fmean(data, weights=None)`. */
export function pyStatFmean(data, weights = null) {
  const items = statList(data);
  if (weights === null) {
    if (!items.length) throw statError("fmean requires at least one data point");
    return pyMathFsum(items) / items.length;
  }
  const given = statList(weights);
  if (given.length !== items.length) throw statError("data and weights must be the same length");
  const num = statSumprod(items, given);
  const den = pyMathFsum(given);
  if (!den) throw statError("sum of weights must be non-zero");
  return num / den;
}

/** `geometric_mean(data)`. */
export function pyStatGeometricMean(data) {
  let [n, zero] = [0, false];
  const logs = [];
  for (const x of toList(data)) {
    n++;
    if (pyGt(x, 0) || Number.isNaN(x)) logs.push(Math.log(mathReal(x)));
    else if (eq(x, 0)) zero = true;
    else throw statError(`('No negative inputs allowed', ${repr(x)})`);
  }
  const total = pyMathFsum(logs);
  if (!n) throw statError("Must have a non-empty dataset");
  if (Number.isNaN(total)) return NaN;
  if (zero) return total === Infinity ? NaN : 0;
  return Math.exp(total / n);
}

/** `harmonic_mean(data, weights=None)`. */
export function pyStatHarmonicMean(data, weights = null) {
  const items = statList(data);
  const message = "harmonic mean does not support negative values";
  const n = items.length;
  if (n < 1) throw statError("harmonic_mean requires at least one data point");
  if (n === 1 && weights === null) {
    if (!isNum(items[0])) throw pyError("TypeError", "unsupported type");
    if (items[0] < 0) throw statError(message);
    return items[0];
  }
  let given;
  let sumWeights;
  if (weights === null) {
    given = Array(n).fill(1);
    sumWeights = [BigInt(n), 1n];
  } else {
    given = statList(weights);
    if (given.length !== n) throw statError("Number of weights does not match data size");
    for (const w of given) if (pyLt(w, 0)) throw statError(message);
    const sum = statSum(given);
    sumWeights = [sum.num, sum.den];
  }
  const parts = [];
  for (let i = 0; i < n; i++) {
    if (pyLt(items[i], 0)) throw statError(message);
    if (!truthy(given[i])) parts.push(0);
    else if (eq(items[i], 0)) return 0;
    else parts.push(pyDiv(given[i], items[i]));
  }
  const total = statSum(parts);
  if (total.special !== null ? total.special <= 0 : total.num <= 0n) throw statError("Weighted sum must be positive");
  if (total.special !== null) return statFloat(sumWeights[0], sumWeights[1]) / total.special;
  return statFloat(sumWeights[0] * total.den, sumWeights[1] * total.num);
}

/** `median(data)`, `median_low(data)` and `median_high(data)`. */
export function pyStatMedian(data) {
  const items = sorted(data);
  const n = items.length;
  if (!n) throw statError("no median for empty data");
  if (n % 2) return items[(n - 1) / 2];
  return pyDiv(pyAdd(items[n / 2 - 1], items[n / 2]), 2);
}
export function pyStatMedianLow(data) {
  const items = sorted(data);
  if (!items.length) throw statError("no median for empty data");
  return items[items.length % 2 ? (items.length - 1) / 2 : items.length / 2 - 1];
}
export function pyStatMedianHigh(data) {
  const items = sorted(data);
  if (!items.length) throw statError("no median for empty data");
  return items[Math.floor(items.length / 2)];
}

/** `median_grouped(data, interval=1.0)`. */
export function pyStatMedianGrouped(data, interval = 1) {
  const items = sorted(data);
  const n = items.length;
  if (!n) throw statError("no median for empty data");
  let x = items[Math.floor(n / 2)];
  let i = 0;
  while (i < n && compare(items[i], x) < 0) i++;
  let j = i;
  while (j < n && compare(items[j], x) <= 0) j++;
  try {
    [interval, x] = [pyFloat(interval), pyFloat(x)];
  } catch (error) {
    if (error.name === "ValueError") throw pyError("TypeError", "Value cannot be converted to a float");
    throw error;
  }
  return x - interval / 2 + (interval * (n / 2 - i)) / (j - i);
}

/** The items and how often each comes, in the order first seen. */
function statCounts(data) {
  const counts = new Map();
  for (const item of toList(data)) {
    const key = hashKey(item);
    const known = counts.get(key);
    if (known) known[1]++;
    else counts.set(key, [item, 1]);
  }
  return [...counts.values()];
}

/** `mode(data)` and `multimode(data)`. */
export function pyStatMode(data) {
  const counts = statCounts(data);
  if (!counts.length) throw statError("no mode for empty data");
  return counts.reduce((best, entry) => (entry[1] > best[1] ? entry : best))[0];
}
export function pyStatMultimode(data) {
  const counts = statCounts(data);
  const most = Math.max(0, ...counts.map((entry) => entry[1]));
  return counts.filter((entry) => entry[1] === most).map((entry) => entry[0]);
}

/** CPython's `_ss`: the exact sum of squared deviations, as [numerator, denominator], or a float when it is not finite. */
function statSs(data, c) {
  const items = statList(data);
  if (c !== null) {
    const { num, den, count, special } = statSum(items.map((x) => {
      const d = pySub(x, c);
      return pyMul(d, d);
    }));
    return { num, den, count, special };
  }
  let [sx, sxx, den, special] = [0n, 0n, 1n, null];
  for (const x of items) {
    if (typeof x === "number" && !Number.isFinite(x)) {
      special = (special ?? 0) + x;
      continue;
    }
    const [n, d] = statRatio(x);
    if (d > den) [sx, sxx, den] = [sx * (d / den), sxx * (d / den) * (d / den), d];
    sx += n * (den / d);
    sxx += n * n * (den / d) * (den / d);
  }
  const count = BigInt(items.length);
  if (special !== null) return { special, count: items.length };
  if (!items.length) return { num: 0n, den: 1n, count: 0, special: null };
  return { num: count * sxx - sx * sx, den: den * den * count, count: items.length, special: null };
}

/** `variance(data, xbar=None)` and `pvariance(data, mu=None)`. */
export function pyStatVariance(data, xbar = null) {
  const ss = statSs(data, xbar);
  if (ss.count < 2) throw statError("variance requires at least two data points");
  return ss.special !== null ? ss.special / (ss.count - 1) : statFloat(ss.num, ss.den * BigInt(ss.count - 1));
}
export function pyStatPvariance(data, mu = null) {
  const ss = statSs(data, mu);
  if (ss.count < 1) throw statError("pvariance requires at least one data point");
  return ss.special !== null ? ss.special / ss.count : statFloat(ss.num, ss.den * BigInt(ss.count));
}

/** `stdev(data, xbar=None)` and `pstdev(data, mu=None)`: correctly rounded square roots. */
export function pyStatStdev(data, xbar = null) {
  const ss = statSs(data, xbar);
  if (ss.count < 2) throw statError("stdev requires at least two data points");
  if (ss.special !== null) throw pyError("ValueError", "inf or nan encountered in data");
  return statSqrtOfFrac(ss.num, ss.den * BigInt(ss.count - 1));
}
export function pyStatPstdev(data, mu = null) {
  const ss = statSs(data, mu);
  if (ss.count < 1) throw statError("pstdev requires at least one data point");
  if (ss.special !== null) throw pyError("ValueError", "inf or nan encountered in data");
  return statSqrtOfFrac(ss.num, ss.den * BigInt(ss.count));
}

/** Two equal-length inputs of at least two points, as CPython checks them. */
function statPair(x, y, what) {
  const [a, b] = [statList(x), statList(y)];
  if (a.length !== b.length) throw statError(`${what} requires that both inputs have same number of data points`);
  if (a.length < 2) throw statError(`${what} requires at least two data points`);
  return [a, b];
}

/** `covariance(x, y)`. */
export function pyStatCovariance(x, y) {
  const [a, b] = statPair(x, y, "covariance");
  const [abar, bbar] = [pyMathFsum(a) / a.length, pyMathFsum(b) / b.length];
  return statSumprod(a.map((v) => v - abar), b.map((v) => v - bbar)) / (a.length - 1);
}

/** CPython's `_sqrtprod`: sqrt(x * y), more accurately. */
function statSqrtprod(x, y) {
  const h = Math.sqrt(x * y);
  if (!Number.isFinite(h)) {
    if (h === Infinity && Number.isFinite(x) && Number.isFinite(y)) return statSqrtprod(2 ** -512 * x, 2 ** -512 * y) / 2 ** -512;
    return h;
  }
  if (!h) return x && y ? statSqrtprod(2 ** 537 * x, 2 ** 537 * y) / 2 ** 537 : h;
  return h + statSumprod([x, h], [y, -h]) / (2 * h);
}

/** CPython's `_rank`: ranks from `start`, ties given their average. */
function statRank(data, start) {
  const order = data.map((value, i) => [value, i]);
  const by = sorted(order, (pair) => pair[0]);
  const ranks = Array(data.length).fill(0);
  let i = start - 1;
  for (let k = 0; k < by.length; ) {
    let end = k;
    while (end < by.length && eq(by[end][0], by[k][0])) end++;
    const rank = i + (end - k + 1) / 2;
    for (let m = k; m < end; m++) ranks[by[m][1]] = rank;
    i += end - k;
    k = end;
  }
  return ranks;
}

/** `correlation(x, y, *, method='linear')`: Pearson's, or Spearman's with `method='ranked'`. */
export function pyStatCorrelation(x, y, method = "linear") {
  let [a, b] = statPair(x, y, "correlation");
  if (method !== "linear" && method !== "ranked") throw pyError("ValueError", `Unknown method: ${repr(method)}`);
  if (method === "ranked") {
    const start = (a.length - 1) / -2;
    [a, b] = [statRank(a, start), statRank(b, start)];
  } else {
    const [abar, bbar] = [pyMathFsum(a) / a.length, pyMathFsum(b) / b.length];
    [a, b] = [a.map((v) => v - abar), b.map((v) => v - bbar)];
  }
  const [sxy, sxx, syy] = [statSumprod(a, b), statSumprod(a, a), statSumprod(b, b)];
  const root = statSqrtprod(sxx, syy);
  if (root === 0) throw statError("at least one of the inputs is constant");
  return sxy / root;
}

/** `linear_regression(x, y, *, proportional=False)`: (slope, intercept). */
export function pyStatLinearRegression(x, y, proportional = false) {
  let [a, b] = statPair(x, y, "linear regression");
  let [abar, bbar] = [0, 0];
  if (!truthy(proportional)) {
    [abar, bbar] = [pyMathFsum(a) / a.length, pyMathFsum(b) / b.length];
    [a, b] = [a.map((v) => v - abar), b.map((v) => v - bbar)];
  }
  const [sxy, sxx] = [statSumprod(a, b), statSumprod(a, a)];
  if (sxx === 0) throw statError("x is constant");
  const slope = sxy / sxx;
  return tuple([slope, truthy(proportional) ? 0 : bbar - slope * abar]);
}

/** `quantiles(data, *, n=4, method='exclusive')`. */
export function pyStatQuantiles(data, n = 4, method = "exclusive") {
  n = integer(n);
  if (n < 1) throw statError("n must be at least 1");
  const items = sorted(data);
  const ld = items.length;
  if (ld < 2) {
    if (ld === 1) return Array(n - 1).fill(items[0]);
    throw statError("must have at least one data point");
  }
  const at = (j, delta) => pyDiv(pyAdd(pyMul(items[j], n - delta), pyMul(items[j + 1], delta)), n);
  if (method === "inclusive") {
    return Array.from({ length: n - 1 }, (_, k) => at(Math.floor(((k + 1) * (ld - 1)) / n), ((k + 1) * (ld - 1)) % n));
  }
  if (method === "exclusive") {
    return Array.from({ length: n - 1 }, (_, k) => {
      const m = ld + 1;
      let j = Math.floor(((k + 1) * m) / n);
      j = j < 1 ? 1 : j > ld - 1 ? ld - 1 : j;
      return at(j - 1, (k + 1) * m - j * n);
    });
  }
  throw pyError("ValueError", `Unknown method: ${repr(method)}`);
}

/** `string.capwords(s, sep=None)`. */
export function pyStringCapwords(s, sep = null) {
  return pyJoin(sep === null ? " " : sep, pySplit(s, sep).map((word) => pyCapitalize(word)));
}
// --- statistics.NormalDist: a normal distribution, worked out as CPython's.
//
// `cdf()` and `overlap()` need erfc, which JavaScript lacks. spidder's sums
// its series in double-double arithmetic, so it is within a unit in the
// last place of the C library's, as `math`'s other functions are.

/** `a + b` exactly, as a double and what it rounded away. */
const ddTwoSum = (a, b) => {
  const sum = a + b;
  const v = sum - a;
  return [sum, a - (sum - v) + (b - v)];
};

/** `a * b` exactly, as a double and what it rounded away: Dekker's product. */
function ddTwoProd(a, b) {
  const product = a * b;
  const split = (x) => {
    const t = 134217729 * x;
    const high = t - (t - x);
    return [high, x - high];
  };
  const [ah, al] = split(a);
  const [bh, bl] = split(b);
  return [product, ah * bh - product + ah * bl + al * bh + al * bl];
}

const ddAdd = ([ah, al], [bh, bl]) => {
  const [sum, err] = ddTwoSum(ah, bh);
  return ddTwoSum(sum, err + al + bl);
};
const ddMul = ([ah, al], [bh, bl]) => {
  const [product, err] = ddTwoProd(ah, bh);
  return ddTwoSum(product, err + ah * bl + al * bh);
};
const ddDiv = ([ah, al], b) => {
  const q = ah / b;
  const [product, err] = ddTwoProd(q, b);
  return ddTwoSum(q, (ah - product - err + al) / b);
};

/** 2/sqrt(pi), as a double-double. */
const DD_TWO_OVER_ROOT_PI = [1.1283791670955126, 1.533545961316588e-17];

/** erfc(x): its Taylor series near 0, a continued fraction in the tails. */
function mathErfc(x) {
  if (Number.isNaN(x)) return NaN;
  if (x <= -3) return 2 - mathErfc(-x);
  if (x >= 27) return 0;
  if (x < 3) {
    // 1 - (2/sqrt(pi)) * sum of (-1)^n x^(2n+1) / (n! (2n+1)).
    const square = ddTwoProd(x, x);
    let term = [x, 0];
    let sum = [x, 0];
    for (let n = 1; n < 200; n++) {
      term = ddDiv(ddMul(term, square), -n);
      const part = ddDiv(term, 2 * n + 1);
      sum = ddAdd(sum, part);
      if (Math.abs(part[0]) < 1e-34 * Math.abs(sum[0])) break;
    }
    const erf = ddMul(sum, DD_TWO_OVER_ROOT_PI);
    const rest = ddAdd([1, 0], [-erf[0], -erf[1]]);
    return rest[0] + rest[1];
  }
  // e^(-x^2) / sqrt(pi) / (x + (1/2) / (x + 1 / (x + (3/2) / (x + ...)))), from its far end.
  let f = x;
  for (let n = 160; n >= 1; n--) f = x + n / 2 / f;
  const [square, err] = ddTwoProd(x, x);
  return (Math.exp(-square) * (1 - err)) / (1.7724538509055159 * f);
}

/** CPython's `_normal_dist_inv_cdf`: Wichura's algorithm AS241. */
function ndInvCdf(p, mu, sigma) {
  const q = p - 0.5;
  if (Math.abs(q) <= 0.425) {
    const r = 0.180625 - q * q;
    const num = (((((((2.5090809287301226727e+3 * r + 3.3430575583588128105e+4) * r + 6.7265770927008700853e+4) * r +
      4.5921953931549871457e+4) * r + 1.3731693765509461125e+4) * r + 1.9715909503065514427e+3) * r +
      1.3314166789178437745e+2) * r + 3.3871328727963666080e+0) * q;
    const den = (((((((5.2264952788528545610e+3 * r + 2.8729085735721942674e+4) * r + 3.9307895800092710610e+4) * r +
      2.1213794301586595867e+4) * r + 5.3941960214247511077e+3) * r + 6.8718700749205790830e+2) * r +
      4.2313330701600911252e+1) * r + 1.0);
    return mu + (num / den) * sigma;
  }
  let r = Math.sqrt(-Math.log(q <= 0 ? p : 1 - p));
  let num;
  let den;
  if (r <= 5) {
    r -= 1.6;
    num = (((((((7.74545014278341407640e-4 * r + 2.27238449892691845833e-2) * r + 2.41780725177450611770e-1) * r +
      1.27045825245236838258e+0) * r + 3.64784832476320460504e+0) * r + 5.76949722146069140550e+0) * r +
      4.63033784615654529590e+0) * r + 1.42343711074968357734e+0);
    den = (((((((1.05075007164441684324e-9 * r + 5.47593808499534494600e-4) * r + 1.51986665636164571966e-2) * r +
      1.48103976427480074590e-1) * r + 6.89767334985100004550e-1) * r + 1.67638483018380384940e+0) * r +
      2.05319162663775882187e+0) * r + 1.0);
  } else {
    r -= 5;
    num = (((((((2.01033439929228813265e-7 * r + 2.71155556874348757815e-5) * r + 1.24266094738807843860e-3) * r +
      2.65321895265761230930e-2) * r + 2.96560571828504891230e-1) * r + 1.78482653991729133580e+0) * r +
      5.46378491116411436990e+0) * r + 6.65790464350110377720e+0);
    den = (((((((2.04426310338993978564e-15 * r + 1.42151175831644588870e-7) * r + 1.84631831751005468180e-5) * r +
      7.86869131145613259100e-4) * r + 1.48753612908506148525e-2) * r + 1.36929880922735805310e-1) * r +
      5.99832206555887937690e-1) * r + 1.0);
  }
  const x = num / den;
  return mu + (q < 0 ? -x : x) * sigma;
}

/** A float as Python's repr() writes it: `100.0`, not `100`. */
const floatRepr = (x) => (Number.isInteger(x) && Math.abs(x) < 1e16 ? `${x}.0` : str(x));

/** A number argument, as a float. */
function ndNumber(x) {
  if (!isNum(x)) throw pyError("TypeError", `must be real number, not ${typeOf(x)}`);
  return Number(x);
}

function ndOf(mu, sigma) {
  return Object.freeze(Object.assign(new PyNormalDist(), { mean: mu, stdev: sigma, variance: sigma * sigma, median: mu, mode: mu }));
}

function ndCdf(dist, x) {
  if (!dist.stdev) throw statError("cdf() not defined when sigma is zero");
  return 0.5 * mathErfc((dist.mean - ndNumber(x)) / (dist.stdev * Math.SQRT2));
}

function ndInverse(dist, p) {
  p = ndNumber(p);
  if (p <= 0 || p >= 1) throw statError("p must be in the range 0.0 < p < 1.0");
  return ndInvCdf(p, dist.mean, dist.stdev);
}

const PyNormalDist = class {};
Object.defineProperty(PyNormalDist, "name", { value: "NormalDist" });

PyNormalDist.prototype[RECORD] = {
  fields: ["mean", "stdev", "variance", "median", "mode"],
  short: "NormalDist",
  text: (dist) => `NormalDist(mu=${floatRepr(dist.mean)}, sigma=${floatRepr(dist.stdev)})`,
  eq: (a, b) => b instanceof PyNormalDist && a.mean === b.mean && a.stdev === b.stdev, // hook for eq
  hash: (dist) => `nd${dist.mean},${dist.stdev}`,
  operate: (symbol, dist, other, reflected) => { // hook for operate
    const isDist = other instanceof PyNormalDist;
    if (symbol === "pos") return ndOf(dist.mean, dist.stdev);
    if (symbol === "neg") return ndOf(-dist.mean, dist.stdev);
    if (symbol === "+" && isDist) return ndOf(dist.mean + other.mean, Math.hypot(dist.stdev, other.stdev));
    if (symbol === "-" && isDist) {
      const [a, b] = reflected ? [other, dist] : [dist, other];
      return ndOf(a.mean - b.mean, Math.hypot(a.stdev, b.stdev));
    }
    if (!isNum(other)) return undefined;
    const n = Number(other);
    if (symbol === "+") return ndOf(dist.mean + n, dist.stdev);
    if (symbol === "-") return ndOf(reflected ? n - dist.mean : dist.mean - n, dist.stdev);
    if (symbol === "*") return ndOf(dist.mean * n, dist.stdev * Math.abs(n));
    if (symbol === "/" && !reflected) {
      if (n === 0) throw pyError("ZeroDivisionError", "float division by zero");
      return ndOf(dist.mean / n, dist.stdev / Math.abs(n));
    }
    return undefined;
  },
  methods: {
    pdf: (dist, args, named) => { // method
      const [x] = dtArgs("pdf", args, named, [["x"]]);
      const variance = dist.stdev * dist.stdev;
      if (!variance) throw statError("pdf() not defined when sigma is zero");
      const diff = ndNumber(x) - dist.mean;
      return Math.exp((diff * diff) / (-2 * variance)) / Math.sqrt(2 * Math.PI * variance);
    },
    cdf: (dist, args, named) => ndCdf(dist, ...dtArgs("cdf", args, named, [["x"]])), // method
    inv_cdf: (dist, args, named) => ndInverse(dist, ...dtArgs("inv_cdf", args, named, [["p"]])), // method
    zscore: (dist, args, named) => { // method
      const [x] = dtArgs("zscore", args, named, [["x"]]);
      if (!dist.stdev) throw statError("zscore() not defined when sigma is zero");
      return (ndNumber(x) - dist.mean) / dist.stdev;
    },
    quantiles: (dist, args, named) => { // method
      const n = integer(dtArgs("quantiles", args, named, [["n", 4]])[0]);
      return Array.from({ length: Math.max(n - 1, 0) }, (_, i) => ndInverse(dist, (i + 1) / n));
    },
    overlap: (dist, args, named) => { // method
      const [other] = dtArgs("overlap", args, named, [["other"]]);
      if (!(other instanceof PyNormalDist)) throw pyError("TypeError", "Expected another NormalDist instance");
      let [x, y] = [dist, other];
      if (y.stdev < x.stdev || (y.stdev === x.stdev && y.mean < x.mean)) [x, y] = [y, x];
      const [xVar, yVar] = [x.variance, y.variance];
      if (!xVar || !yVar) throw statError("overlap() not defined when sigma is zero");
      const dv = yVar - xVar;
      const dm = Math.abs(y.mean - x.mean);
      if (!dv) return mathErfc(dm / (2 * x.stdev * Math.SQRT2));
      const a = x.mean * yVar - y.mean * xVar;
      const b = x.stdev * y.stdev * Math.sqrt(dm * dm + dv * Math.log(yVar / xVar));
      const [x1, x2] = [(a + b) / dv, (a - b) / dv];
      return 1 - (Math.abs(ndCdf(y, x1) - ndCdf(x, x1)) + Math.abs(ndCdf(y, x2) - ndCdf(x, x2)));
    },
    samples: (dist, args, named) => { // method
      if (args.length > 1) throw pyError("TypeError", `NormalDist.samples() takes 2 positional arguments but ${args.length + 1} were given`);
      const n = integer(dtArgs("samples", args, {}, [["n"]])[0]);
      const seed = named.seed ?? null;
      // A seed gives its own numbers, as `random.Random(seed)` does, and leaves `random`'s alone.
      const [state, next] = [randomState?.slice() ?? null, randomNext];
      if (seed !== null) pyRandomSeed(seed);
      try {
        return Array.from({ length: Math.max(n, 0) }, () => ndInvCdf(pyRandomRandom(), dist.mean, dist.stdev));
      } finally {
        if (seed !== null) [randomState, randomNext] = [state, next];
      }
    },
  },
};
PyNormalDist.prototype[NOT_DICT] = "record";

/** `NormalDist(mu=0.0, sigma=1.0)`. */
export function pyStatNormalDist(mu = 0, sigma = 1) {
  if (isNum(sigma) && sigma < 0) throw statError("sigma must be non-negative");
  return ndOf(pyFloat(mu), pyFloat(sigma));
}

/** `NormalDist.from_samples(data)`: the sample's mean and standard deviation. */
export function pyStatNormalDistFromSamples(data) {
  const items = [...toList(data)];
  const stdev = pyStatStdev(items);
  return ndOf(Number(pyStatMean(items)), stdev);
}

// --- re ----------------------------------------------------------------------
//
// `import re`, as CPython's re: a Python pattern is read as CPython's parser
// reads it, with its errors at their positions, and written as a JavaScript
// regex that matches what Python's matches. Nothing passes through as it is
// where the two differ: `\d`, `\w`, `\s` and `\b` are Unicode's, as Python's
// are; `$` also matches before a last newline; `.` matches `\r`; `{` may be a
// plain character; positions count characters, not UTF-16 units. What
// JavaScript cannot match (atomic groups, possessive repeats, a scoped
// IGNORECASE, conditionals) is an error that says so. `match`, `search`,
// `findall`, `sub`, `split` and the rest follow CPython's, empty matches
// included.

const RE_FLAGS = { i: 2, L: 4, m: 8, s: 16, u: 32, x: 64, a: 256 };
const RE_NAMES = [[2, "IGNORECASE"], [4, "LOCALE"], [8, "MULTILINE"], [16, "DOTALL"], [64, "VERBOSE"], [256, "ASCII"]];
const RE_SPACE = " \\t\\n\\r\\f\\v\\x1c-\\x1f\\x85\\xa0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000";
const reError = (message, at) => pyError("PatternError", at === undefined ? message : `${message} at position ${at}`);

/** A code point as a JavaScript regex writes it, safely, in or out of a class. */
const reChar = (char) => (/[A-Za-z0-9_ ]/.test(char) ? char : `\\u{${char.codePointAt(0).toString(16)}}`);

/** Python's pattern, as JavaScript's: { source, flags, groups, names }. */
function reTranslate(pattern, flags) {
  const chars = [...pattern];
  let at = 0;
  let groups = 0;
  const names = {};
  const open = new Set();
  let global = flags;
  const ascii = () => global & RE_FLAGS.a;
  const word = () => (ascii() ? "A-Za-z0-9_" : "\\p{L}\\p{N}_");
  const digit = () => (ascii() ? "0-9" : "\\p{Nd}");
  const space = () => (ascii() ? " \\t\\n\\r\\f\\v" : RE_SPACE);
  const peek = (k = 0) => chars[at + k];
  const isName = (name) => /^[\p{L}_][\p{L}\p{N}_]*$/u.test(name);
  // What the pattern ignores between items: `(?#...)` comments, and with VERBOSE, spaces and `#` comments.
  const skipVerbose = (verbose) => {
    for (;;) {
      if (peek() === "(" && peek(1) === "?" && peek(2) === "#") {
        const start = at;
        while (at < chars.length && peek() !== ")") at++;
        if (peek() !== ")") throw reError("missing ), unterminated comment", start);
        at++;
        continue;
      }
      if (!verbose) return;
      while (at < chars.length && /\s/.test(peek())) at++;
      if (peek() !== "#") return;
      while (at < chars.length && peek() !== "\n") at++;
    }
  };
  // Whether the pattern at `at` is a repeat in braces, `{2}`, `{,3}`, `{,}`: not `{}` or `{3`.
  const braces = () => {
    const found = /^\{(\d*)(,\d*)?\}/.exec(chars.slice(at, at + 40).join(""));
    return Boolean(found) && !(found[1] === "" && found[2] === undefined);
  };
  // An escape, `\` at `start`: a code point, or a set or an assertion by name.
  const escape = (start, inClass) => {
    at++;
    const c = peek();
    if (c === undefined) throw reError("bad escape (end of pattern)", start);
    at++;
    const simple = { a: "\x07", f: "\f", n: "\n", r: "\r", t: "\t", v: "\v", "\\": "\\" };
    if (Object.hasOwn(simple, c)) return { char: simple[c] };
    if (inClass && c === "b") return { char: "\b" };
    if ("dDsSwW".includes(c)) return { set: c };
    if (!inClass && "AZbB".includes(c)) return { assert: c };
    if (c === "x" || c === "u" || c === "U") {
      const size = { x: 2, u: 4, U: 8 }[c];
      const hex = chars.slice(at, at + size).join("");
      if (!new RegExp(`^[0-9a-fA-F]{${size}}$`).test(hex)) throw reError(`incomplete escape \\${c}${hex.match(/^[0-9a-fA-F]*/)[0]}`, start);
      at += size;
      const code = parseInt(hex, 16);
      if (code > 0x10ffff) throw reError(`bad escape \\${c}${hex}`, start);
      return { char: String.fromCodePoint(code) };
    }
    if (c === "N") throw reError("spidder does not compile \\N{...} names: write the character itself", start);
    if (c === "0" || (/[0-7]/.test(c) && /[0-7]/.test(peek() ?? "") && /[0-7]/.test(peek(1) ?? "")) || (inClass && /[0-7]/.test(c))) {
      let digits = c;
      while (digits.length < 3 && /[0-7]/.test(peek() ?? "")) digits += chars[at++];
      const code = parseInt(digits, 8);
      if (code > 0o377) throw reError(`octal escape value \\${digits} outside of range 0-0o377`, start);
      return { char: String.fromCodePoint(code) };
    }
    if (/[0-9]/.test(c)) {
      if (inClass) throw reError(`bad escape \\${c}`, start);
      let digits = c;
      if (/[0-9]/.test(peek() ?? "")) digits += chars[at++];
      const group = Number(digits);
      if (group > groups || group === 0) throw reError(`invalid group reference ${group}`, start + 1);
      if (open.has(group)) throw reError("cannot refer to an open group", start);
      return { ref: group };
    }
    if (/[A-Za-z]/.test(c)) throw reError(`bad escape \\${c}`, start);
    return { char: c };
  };
  // The JavaScript for a set by its letter, as a class's contents (`positive`), or whole.
  const setBody = (letter) => ({ d: digit(), s: space(), w: word() })[letter.toLowerCase()];
  const assertion = (letter) => {
    const w = `[${word()}]`;
    return {
      A: "(?<![\\s\\S])",
      Z: "(?![\\s\\S])",
      b: `(?:(?<=${w})(?!${w})|(?<!${w})(?=${w}))`,
      B: `(?:(?<=${w})(?=${w})|(?<!${w})(?!${w}))`,
    }[letter];
  };
  const charClass = (start) => {
    at++;
    let negated = false;
    if (peek() === "^") {
      negated = true;
      at++;
    }
    let positive = "";
    const negative = [];
    let first = true;
    for (;;) {
      if (at >= chars.length) throw reError("unterminated character set", start);
      if (peek() === "]" && !first) {
        at++;
        break;
      }
      first = false;
      const itemAt = at;
      const item = peek() === "\\" ? escape(at, true) : { char: chars[at++] };
      if (item.set) {
        if (peek() === "-" && peek(1) !== "]" && peek(1) !== undefined) {
          at++;
          if (peek() === "\\") escape(at, true);
          else at++;
          throw reError(`bad character range ${chars.slice(itemAt, at).join("")}`, itemAt);
        }
        if (item.set === item.set.toLowerCase()) positive += setBody(item.set);
        else negative.push(setBody(item.set));
        continue;
      }
      if (peek() === "-" && peek(1) !== "]" && peek(1) !== undefined) {
        at++;
        const endAt = at;
        const end = peek() === "\\" ? escape(at, true) : { char: chars[at++] };
        if (end.set) throw reError(`bad character range ${chars.slice(itemAt, at).join("")}`, itemAt);
        if (end.char.codePointAt(0) < item.char.codePointAt(0)) {
          throw reError(`bad character range ${chars.slice(itemAt, at).join("")}`, itemAt);
        }
        void endAt;
        positive += `${reChar(item.char)}-${reChar(end.char)}`;
      } else {
        positive += reChar(item.char);
      }
    }
    if (!negative.length) return negated ? (positive ? `[^${positive}]` : "[\\s\\S]") : positive ? `[${positive}]` : "[^\\s\\S]";
    if (!negated) return `(?:${[positive && `[${positive}]`, ...negative.map((set) => `[^${set}]`)].filter(Boolean).join("|")})`;
    return `${positive ? `(?![${positive}])` : ""}${negative.slice(0, -1).map((set) => `(?=[${set}])`).join("")}[${negative.at(-1)}]`;
  };
  // A repeat after an item at `itemAt`, if there is one: `*`, `+`, `?`, `{m,n}`, lazy or not.
  const repeat = () => {
    const c = peek();
    if (c === "*" || c === "+" || c === "?") {
      at++;
      return c;
    }
    if (c !== "{") return null;
    const found = /^\{(\d*)(?:(,)(\d*))?\}/.exec(chars.slice(at, at + 40).join(""));
    if (!found || (found[1] === "" && found[2] === undefined)) return null;
    const [whole, low, comma, high] = found;
    if (low !== "" && high !== undefined && high !== "" && Number(high) < Number(low)) {
      throw reError("min repeat greater than max repeat", at + 1);
    }
    at += [...whole].length;
    return `{${low || 0}${comma ? "," : ""}${high ?? ""}}`;
  };
  const sequence = (local) => {
    let out = "";
    for (;;) {
      skipVerbose(local & RE_FLAGS.x);
      const c = peek();
      if (c === undefined || c === "|" || c === ")") return out;
      const itemAt = at;
      let item;
      let repeatable = true;
      if (c === "*" || c === "+" || c === "?" || (c === "{" && braces())) {
        throw reError("nothing to repeat", itemAt);
      }
      if (c === "(") item = group(local);
      else if (c === "[") item = charClass(at);
      else if (c === ".") {
        at++;
        item = local & RE_FLAGS.s ? "[\\s\\S]" : "[^\\n]";
      } else if (c === "^") {
        at++;
        item = local & RE_FLAGS.m ? "(?<![^\\n])" : "(?<![\\s\\S])";
        repeatable = false;
      } else if (c === "$") {
        at++;
        item = local & RE_FLAGS.m ? "(?=\\n|(?![\\s\\S]))" : "(?=\\n?(?![\\s\\S]))";
        repeatable = false;
      } else if (c === "\\") {
        const found = escape(at, false);
        if (found.assert) {
          item = assertion(found.assert);
          repeatable = false;
        } else if (found.set) {
          const body = setBody(found.set);
          item = found.set === found.set.toLowerCase() ? `[${body}]` : `[^${body}]`;
        } else if (found.ref) item = `(?:\\${found.ref})`;
        else item = reChar(found.char);
      } else {
        at++;
        item = reChar(c);
      }
      if (item.lookaround) item = item.lookaround;
      skipVerbose(local & RE_FLAGS.x);
      const repeatAt = at;
      const times = repeat();
      if (times !== null) {
        if (!repeatable) throw reError("nothing to repeat", repeatAt);
        let lazy = "";
        if (peek() === "?") {
          at++;
          lazy = "?";
        } else if (peek() === "+") {
          throw reError("spidder does not compile possessive repeats such as `a*+`", at);
        }
        skipVerbose(local & RE_FLAGS.x);
        if (peek() === "*" || peek() === "+" || peek() === "?" || (peek() === "{" && braces())) {
          throw reError("multiple repeat", at);
        }
        item = `(?:${item})${times}${lazy}`;
      }
      out += item;
    }
  };
  const alternation = (local) => {
    const parts = [sequence(local)];
    while (peek() === "|") {
      at++;
      parts.push(sequence(local));
    }
    return parts.join("|");
  };
  const group = (local) => {
    const start = at;
    at++;
    if (peek() !== "?") {
      const number = ++groups;
      open.add(number);
      const body = alternation(local);
      if (peek() !== ")") throw reError("missing ), unterminated subpattern", start);
      at++;
      open.delete(number);
      return `(${body})`;
    }
    at++;
    const kind = peek();
    if (kind === undefined) throw reError("unexpected end of pattern", at);
    const close = (body) => {
      if (peek() !== ")") throw reError("missing ), unterminated subpattern", start);
      at++;
      return body;
    };
    if (kind === ":") {
      at++;
      return close(`(?:${alternation(local)})`);
    }
    if (kind === "P") {
      at++;
      if (peek() === "<") {
        at++;
        const nameAt = at;
        let name = "";
        while (at < chars.length && peek() !== ">") name += chars[at++];
        if (peek() !== ">") throw reError("missing >, unterminated name", nameAt);
        if (!name) throw reError("missing group name", nameAt);
        if (!isName(name)) throw reError(`bad character in group name ${repr(name)}`, nameAt);
        at++;
        const number = ++groups;
        if (Object.hasOwn(names, name)) {
          throw reError(`redefinition of group name ${repr(name)} as group ${number}; was group ${names[name]}`, nameAt);
        }
        names[name] = number;
        open.add(number);
        const body = alternation(local);
        open.delete(number);
        return close(`(?<${name}>${body})`);
      }
      if (peek() === "=") {
        at++;
        const nameAt = at;
        let name = "";
        while (at < chars.length && peek() !== ")") name += chars[at++];
        if (!name) throw reError("missing group name", nameAt);
        if (!isName(name)) throw reError(`bad character in group name ${repr(name)}`, nameAt);
        if (!Object.hasOwn(names, name)) throw reError(`unknown group name ${repr(name)}`, nameAt);
        if (open.has(names[name])) throw reError("cannot refer to an open group", nameAt);
        return close(`(?:\\k<${name}>)`);
      }
      throw reError(`unknown extension ?P${peek() ?? ""}`, start + 1);
    }
    if (kind === "=" || kind === "!") {
      at++;
      return { lookaround: close(`(?${kind}${alternation(local)})`) };
    }
    if (kind === "<") {
      at++;
      const which = peek();
      if (which !== "=" && which !== "!") throw reError(`unknown extension ?<${which ?? ""}`, start + 1);
      at++;
      return { lookaround: close(`(?<${which}${alternation(local)})`) };
    }
    if (kind === "#") {
      while (at < chars.length && peek() !== ")") at++;
      if (peek() !== ")") throw reError("missing ), unterminated comment", start);
      at++;
      return "";
    }
    if (kind === ">") throw reError("spidder does not compile atomic groups `(?>...)`", start);
    if (kind === "(") {
      at++;
      let ref = "";
      while (at < chars.length && peek() !== ")") ref += chars[at++];
      if (/^\d+$/.test(ref) && Number(ref) > groups) throw reError(`invalid group reference ${Number(ref)}`, start + 3);
      throw reError("spidder does not compile conditional groups `(?(1)...)`", start);
    }
    if (/[aiLmsux-]/.test(kind)) {
      let [on, off, removing] = [0, 0, false];
      while (/[aiLmsux-]/.test(peek() ?? "")) {
        const letter = chars[at++];
        if (letter === "-") {
          removing = true;
          continue;
        }
        if (letter === "L") throw reError("bad inline flags: cannot use 'L' flag with a str pattern", at - 1);
        if (removing) off |= RE_FLAGS[letter];
        else on |= RE_FLAGS[letter];
      }
      if (peek() === ")") throw reError("global flags not at the start of the expression", start);
      if (peek() !== ":") throw reError(peek() === undefined ? "missing -, : or )" : `unknown flag`, at);
      if ((on | off) & RE_FLAGS.i) throw reError("spidder does not compile IGNORECASE for part of a pattern: give re.IGNORECASE for all of it", start);
      at++;
      return close(`(?:${alternation((local | on) & ~off)})`);
    }
    throw reError(`unknown extension ?${kind}`, start + 1);
  };
  // Global inline flags come first: `(?i)`, `(?x)`, one group or more.
  let source = "";
  for (;;) {
    const found = /^\(\?([aiLmsux]+)\)/.exec(chars.slice(at, at + 12).join(""));
    if (!found) break;
    for (const letter of found[1]) {
      if (letter === "L") throw reError("bad inline flags: cannot use 'L' flag with a str pattern", at + found[0].length - 1);
      global |= RE_FLAGS[letter];
    }
    if ((global & RE_FLAGS.a) && (global & RE_FLAGS.u)) {
      throw reError("bad inline flags: flags 'a', 'u' and 'L' are incompatible", at + found[0].length - 1);
    }
    at += found[0].length;
  }
  if (global & RE_FLAGS.L) throw pyError("ValueError", "cannot use LOCALE flag with a str pattern");
  if ((global & RE_FLAGS.a) && (flags & RE_FLAGS.u)) throw pyError("ValueError", "ASCII and UNICODE flags are incompatible");
  source += alternation(global);
  while (peek() === ")") throw reError("unbalanced parenthesis", at);
  return { source, flags: global | (global & RE_FLAGS.a ? 0 : RE_FLAGS.u), groups, names };
}


/** The compiled patterns, by pattern and flags, as CPython keeps up to 512. */
const RE_CACHE = new Map();

/** A str pattern compiled: a `re.Pattern` record, with its JavaScript regex. */
function reCompile(pattern, flags) {
  if (pattern instanceof RePattern) {
    if (flags) throw pyError("ValueError", "cannot process flags argument with a compiled pattern");
    return pattern;
  }
  if (typeof pattern !== "string") throw pyError("TypeError", "first argument must be string or compiled pattern");
  flags = integer(flags);
  if (flags & RE_FLAGS.L) throw pyError("ValueError", "cannot use LOCALE flag with a str pattern");
  if ((flags & RE_FLAGS.a) && (flags & RE_FLAGS.u)) throw pyError("ValueError", "ASCII and UNICODE flags are incompatible");
  const key = `${flags}:${pattern}`;
  const known = RE_CACHE.get(key);
  if (known) return known;
  const made = reTranslate(pattern, flags);
  const regex = new RegExp(made.source, made.flags & RE_FLAGS.i ? "udgi" : "udg");
  const compiled = Object.freeze(Object.assign(new RePattern(), {
    pattern,
    flags: made.flags,
    groups: made.groups,
    groupindex: { ...made.names },
    regex,
    names: Object.keys(made.names),
  }));
  if (RE_CACHE.size >= 512) RE_CACHE.clear();
  RE_CACHE.set(key, compiled);
  return compiled;
}

/** A str to search, checked as CPython checks it. */
function reSubject(text) {
  if (typeof text !== "string") throw pyError("TypeError", `expected string or bytes-like object, got '${typeOf(text)}'`);
  return text;
}

/** UTF-16 positions in `text` as character positions: the same when it has no pair of surrogates. */
function rePositions(text) {
  if (!/[\uD800-\uDBFF][\uDC00-\uDFFF]/.test(text)) return (i) => i;
  const map = new Uint32Array(text.length + 1);
  let count = 0;
  for (let i = 0; i < text.length; i++) {
    map[i] = count;
    const code = text.charCodeAt(i);
    if (code < 0xd800 || code > 0xdbff || i + 1 >= text.length) count++;
  }
  map[text.length] = count;
  return (i) => map[i];
}

/** A character position in `text` as a UTF-16 one. */
const reUnits = (text, position) => [...text].slice(0, position).join("").length;

/**
 * The matches of `compiled` in `text`, from `start` (UTF-16) and up to
 * `end`: one, at `start` if `sticky`, or all, as CPython's finditer
 * finds them, an empty match moving on one character.
 */
function reExec(compiled, text, { start = 0, end = text.length, sticky = false, whole = false, all = false } = {}) {
  let regex = compiled.regex;
  if (whole) regex = new RegExp(`(?:${regex.source})(?![\\s\\S])`, regex.flags);
  const subject = end < text.length ? text.slice(0, end) : text;
  const found = [];
  regex.lastIndex = start;
  while (regex.lastIndex <= subject.length) {
    const at = regex.lastIndex;
    const match = regex.exec(subject);
    if (!match || (sticky && match.index !== at)) break;
    found.push(reMatch(compiled, text, match));
    if (!all) break;
    if (match[0] === "") regex.lastIndex = match.index + (subject.codePointAt(match.index) > 0xffff ? 2 : 1);
    if (regex.lastIndex > subject.length) break;
  }
  regex.lastIndex = 0;
  return found;
}

/** A `re.Match`: its groups' text and character spans. */
function reMatch(compiled, text, match) {
  const position = rePositions(text);
  const spans = match.indices.map((span) => (span ? [position(span[0]), position(span[1])] : [-1, -1]));
  let lastindex = null;
  for (let i = 1; i < match.length; i++) if (match[i] !== undefined && (lastindex === null || match.indices[i][1] >= match.indices[lastindex][1])) lastindex = i;
  const values = [...match].map((value) => value ?? null);
  const made = Object.assign(new ReMatch(), {
    string: text,
    re: compiled,
    pos: 0,
    endpos: [...text].length,
    lastindex,
    lastgroup: lastindex === null ? null : compiled.names.find((name) => compiled.groupindex[name] === lastindex) ?? null,
  });
  Object.defineProperties(made, {
    values: { value: values },
    spans: { value: spans },
  });
  // `m["word"]`: a named group, read as a key.
  for (const name of compiled.names) {
    if (!(name in made)) Object.defineProperty(made, name, { value: values[compiled.groupindex[name]] });
  }
  return Object.freeze(made);
}

/** A group's number, from its number or name, as CPython finds it. */
function reGroup(m, group) {
  const number = typeof group === "string" ? m.re.groupindex[group] : isInt(group) && typeof group !== "boolean" ? Number(group) : undefined;
  if (number === undefined || number < 0 || number > m.re.groups) throw pyError("IndexError", "no such group");
  return number;
}

/** `m.expand(template)`, and `re.sub`'s template: `\1`, `\g<name>`, `\n`, as CPython reads them. */
function reExpand(template, m) {
  const chars = [...template];
  let out = "";
  for (let i = 0; i < chars.length; i++) {
    if (chars[i] !== "\\") {
      out += chars[i];
      continue;
    }
    const start = i;
    const c = chars[++i];
    if (c === undefined) throw reError("bad escape (end of pattern)", start);
    if (c === "g") {
      if (chars[i + 1] !== "<") throw reError("missing <", i + 1);
      const close = chars.indexOf(">", i + 2);
      if (close < 0) throw reError("missing >, unterminated name", i + 2);
      const name = chars.slice(i + 2, close).join("");
      if (!name) throw reError("missing group name", i + 2);
      let number;
      if (/^\d+$/.test(name)) {
        number = Number(name);
        if (number > m.re.groups) throw reError(`invalid group reference ${number}`, i + 2);
      } else if (/^[\p{L}_][\p{L}\p{N}_]*$/u.test(name)) {
        if (!Object.hasOwn(m.re.groupindex, name)) throw pyError("IndexError", `unknown group name ${repr(name)}`);
        number = m.re.groupindex[name];
      } else {
        throw reError(`bad character in group name ${repr(name)}`, i + 2);
      }
      out += m.values[number] ?? "";
      i = close;
      continue;
    }
    if (c === "0" || (/[1-7]/.test(c) && /[0-7]/.test(chars[i + 1] ?? "") && /[0-7]/.test(chars[i + 2] ?? ""))) {
      let digits = c;
      while (digits.length < 3 && /[0-7]/.test(chars[i + 1] ?? "")) digits += chars[++i];
      const code = parseInt(digits, 8);
      if (code > 0o377) throw reError(`octal escape value \\${digits} outside of range 0-0o377`, start);
      out += String.fromCodePoint(code);
      continue;
    }
    if (/[0-9]/.test(c)) {
      let digits = c;
      if (/[0-9]/.test(chars[i + 1] ?? "")) digits += chars[++i];
      if (Number(digits) > m.re.groups) throw reError(`invalid group reference ${Number(digits)}`, start + 1);
      out += m.values[Number(digits)] ?? "";
      continue;
    }
    const simple = { a: "\x07", b: "\b", f: "\f", n: "\n", r: "\r", t: "\t", v: "\v", "\\": "\\" };
    if (Object.hasOwn(simple, c)) out += simple[c];
    else if (/[A-Za-z]/.test(c)) throw reError(`bad escape \\${c}`, start);
    else out += "\\" + c;
  }
  return out;
}

/** CPython's `_compile_template` check, for a template no match reaches: its errors come first. */
function reCheckTemplate(template, compiled) {
  const fake = { re: compiled, values: [] };
  reExpand(template, fake);
}

const RE_PATTERN_FIELDS = ["pattern", "flags", "groups", "groupindex"];
const RE_MATCH_FIELDS = ["string", "re", "pos", "endpos", "lastindex", "lastgroup"];

const RePattern = dtClassLike("re.Pattern", "Pattern", RE_PATTERN_FIELDS, {
  text: (p) => {
    const shown = RE_NAMES.filter(([bit]) => p.flags & bit).map(([, name]) => `re.${name}`);
    return `re.compile(${repr(p.pattern)}${shown.length ? ", " + shown.join("|") : ""})`;
  },
  eq: (a, b) => b instanceof RePattern && a.pattern === b.pattern && a.flags === b.flags, // hook for eq
  hash: (p) => `${p.flags}:${p.pattern}`,
  methods: {
    search: (p, args, named) => reSearchAt(p, ...reArgs("search", args, named, [["string"], ["pos", 0], ["endpos", RE_END]]), false), // method
    match: (p, args, named) => reSearchAt(p, ...reArgs("match", args, named, [["string"], ["pos", 0], ["endpos", RE_END]]), true), // method
    fullmatch: (p, args, named) => reSearchAt(p, ...reArgs("fullmatch", args, named, [["string"], ["pos", 0], ["endpos", RE_END]]), true, true), // method
    findall: (p, args, named) => reFindall(p, ...reArgs("findall", args, named, [["string"], ["pos", 0], ["endpos", RE_END]])), // method
    finditer: (p, args, named) => reFinditer(p, ...reArgs("finditer", args, named, [["string"], ["pos", 0], ["endpos", RE_END]])), // method
    sub: (p, args, named) => reSub(p, ...reArgs("sub", args, named, [["repl"], ["string"], ["count", 0]]), false), // method
    subn: (p, args, named) => reSub(p, ...reArgs("subn", args, named, [["repl"], ["string"], ["count", 0]]), true), // method
    split: (p, args, named) => reSplit(p, ...reArgs("split", args, named, [["string"], ["maxsplit", 0]])), // method
  },
});

const ReMatch = dtClassLike("re.Match", "Match", RE_MATCH_FIELDS, {
  text: (m) => `<re.Match object; span=(${m.spans[0][0]}, ${m.spans[0][1]}), match=${repr(m.values[0])}>`,
  eq: (a, b) => a === b, // hook for eq
  item: (m, group) => m.values[reGroup(m, group)],
  methods: {
    group: (m, args) => { // method
      if (args.length <= 1) return m.values[reGroup(m, args[0] ?? 0)];
      return tuple(args.map((group) => m.values[reGroup(m, group)]));
    },
    groups: (m, args, named) => { // method
      const [fallback] = reArgs("groups", args, named, [["default", null]]);
      return tuple(m.values.slice(1).map((value) => value ?? fallback));
    },
    groupdict: (m, args, named) => { // method
      const [fallback] = reArgs("groupdict", args, named, [["default", null]]);
      return Object.fromEntries(m.re.names.map((name) => [name, m.values[m.re.groupindex[name]] ?? fallback]));
    },
    start: (m, args) => m.spans[reGroup(m, args[0] ?? 0)][0], // method
    end: (m, args) => m.spans[reGroup(m, args[0] ?? 0)][1], // method
    span: (m, args) => tuple([...m.spans[reGroup(m, args[0] ?? 0)]]), // method
    expand: (m, args) => reExpand(args[0], m), // method
  },
});

// `m[0]`: a literal index, which the compiler writes as `.at(0)`.
Object.defineProperty(ReMatch.prototype, "at", { value(group) { return this.values[reGroup(this, group)]; } });

/** A class of records with its Python name, as `datetime`'s are made, for `re`'s. */
function dtClassLike(name, short, fields, hooks) {
  const made = class {};
  Object.defineProperty(made, "name", { value: name });
  made.prototype[RECORD] = { fields, short, ...hooks };
  made.prototype[NOT_DICT] = "record";
  return made;
}

/** A method's arguments, by position then name, with defaults. */
function reArgs(name, args, named, params) {
  if (args.length > params.length) throw pyError("TypeError", `${name}() takes at most ${params.length} arguments (${args.length} given)`);
  return params.map(([param, fallback], i) => {
    if (i < args.length) return args[i];
    if (Object.hasOwn(named, param)) return named[param];
    if (fallback === undefined) throw pyError("TypeError", `${name}() missing required argument '${param}' (pos ${i + 1})`);
    return fallback;
  });
}

/** A UTF-16 range of `text` from character positions `pos` and `endpos`, as CPython clips them. */
function reRange(text, pos, endpos) {
  const count = [...text].length;
  const clip = (value) => Math.max(0, Math.min(count, integer(value)));
  return [reUnits(text, clip(pos)), reUnits(text, endpos === RE_END ? count : clip(endpos))];
}

/** `endpos` left out, which CPython tells from an `endpos` of None, an error. */
const RE_END = Symbol("end");

function reSearchAt(compiled, text, pos, endpos, sticky, whole = false) {
  reSubject(text);
  const [start, end] = reRange(text, pos, endpos);
  return reExec(compiled, text, { start, end, sticky, whole })[0] ?? null;
}

/** `findall`: each match's text, its one group's, or a tuple of its groups', unmatched ones as "". */
function reFindall(compiled, text, pos = 0, endpos = RE_END) {
  reSubject(text);
  const [start, end] = reRange(text, pos, endpos);
  return reExec(compiled, text, { start, end, all: true }).map((m) => {
    if (compiled.groups === 0) return m.values[0];
    if (compiled.groups === 1) return m.values[1] ?? "";
    return tuple(m.values.slice(1).map((value) => value ?? ""));
  });
}

function reFinditer(compiled, text, pos = 0, endpos = RE_END) {
  reSubject(text);
  const [start, end] = reRange(text, pos, endpos);
  return reExec(compiled, text, { start, end, all: true });
}

/** `sub` and `subn`: each match replaced by the template, or by what `repl(match)` gives. */
function reSub(compiled, repl, text, count, withCount) {
  reSubject(text);
  count = integer(count);
  if (typeof repl === "string") reCheckTemplate(repl, compiled);
  else if (typeof repl !== "function") throw pyError("TypeError", `expected str instance, ${typeOf(repl)} found`);
  let out = "";
  let last = 0;
  let made = 0;
  for (const m of reExec(compiled, text, { all: true })) {
    if (count > 0 && made >= count) break;
    const [from, to] = [reUnits(text, m.spans[0][0]), reUnits(text, m.spans[0][1])];
    const replacement = typeof repl === "string" ? reExpand(repl, m) : repl(m);
    if (typeof replacement !== "string") throw pyError("TypeError", `expected str instance, ${typeOf(replacement)} found`);
    out += text.slice(last, from) + replacement;
    last = to;
    made++;
  }
  out += text.slice(last);
  return withCount ? tuple([out, made]) : out;
}

/** `split`: the text between matches, with each match's groups between them. */
function reSplit(compiled, text, maxsplit) {
  reSubject(text);
  maxsplit = integer(maxsplit);
  const out = [];
  let last = 0;
  let made = 0;
  for (const m of reExec(compiled, text, { all: true })) {
    if (maxsplit > 0 && made >= maxsplit) break;
    const [from, to] = [reUnits(text, m.spans[0][0]), reUnits(text, m.spans[0][1])];
    out.push(text.slice(last, from), ...m.values.slice(1));
    last = to;
    made++;
  }
  out.push(text.slice(last));
  return out;
}

/** `re.compile(pattern, flags=0)`. */
export function pyReCompile(pattern, flags = 0) {
  return reCompile(pattern, flags);
}

/** `re.search`, `re.match` and `re.fullmatch(pattern, string, flags=0)`: a Match, or None. */
export function pyReSearch(pattern, text, flags = 0) {
  return reSearchAt(reCompile(pattern, flags), text, 0, RE_END, false);
}
export function pyReMatch(pattern, text, flags = 0) {
  return reSearchAt(reCompile(pattern, flags), text, 0, RE_END, true);
}
export function pyReFullmatch(pattern, text, flags = 0) {
  return reSearchAt(reCompile(pattern, flags), text, 0, RE_END, true, true);
}

/** `re.findall` and `re.finditer(pattern, string, flags=0)`: a list here, where CPython gives an iterator. */
export function pyReFindall(pattern, text, flags = 0) {
  return reFindall(reCompile(pattern, flags), text);
}
export function pyReFinditer(pattern, text, flags = 0) {
  return reFinditer(reCompile(pattern, flags), text);
}

/** `re.sub` and `re.subn(pattern, repl, string, count=0, flags=0)`. */
export function pyReSub(pattern, repl, text, count = 0, flags = 0) {
  return reSub(reCompile(pattern, flags), repl, text, count, false);
}
export function pyReSubn(pattern, repl, text, count = 0, flags = 0) {
  return reSub(reCompile(pattern, flags), repl, text, count, true);
}

/** `re.split(pattern, string, maxsplit=0, flags=0)`. */
export function pyReSplit(pattern, text, maxsplit = 0, flags = 0) {
  return reSplit(reCompile(pattern, flags), text, maxsplit);
}

/** `re.escape(pattern)`: CPython's, which escapes only what a pattern gives a meaning. */
export function pyReEscape(pattern) {
  if (typeof pattern !== "string") throw pyError("TypeError", `expected str instance, ${typeOf(pattern)} found`);
  return [...pattern].map((char) => ("()[]{}?*+-|^$\\.&~# \t\n\r\v\f".includes(char) ? "\\" + char : char)).join("");
}






// --- time --------------------------------------------------------------------
//
// `import time`: the clock. A page cannot wait without freezing, so there
// is no `sleep()`: `after(seconds, ...)` runs something later instead.

/** `time.time()`: seconds since 1970, as a float. */
export function pyTimeTime() {
  return (performance.timeOrigin + performance.now()) / 1000;
}

/** `time.monotonic()` and `time.perf_counter()`: seconds on a clock that never goes back. */
export function pyTimeMonotonic() {
  return performance.now() / 1000;
}

/** `time.monotonic_ns()` and `time.perf_counter_ns()`: the same, in whole nanoseconds. */
export function pyTimeMonotonicNs() {
  return Math.round(performance.now() * 1e6);
}

/** `time.strftime(format)`: the browser's local time now, formatted. */
export function pyTimeStrftime(format) {
  if (typeof format !== "string") throw pyError("TypeError", `strftime() argument 1 must be str, not ${typeOf(format)}`);
  return dtStrftime(pyDtNow(), format);
}

// --- uuid --------------------------------------------------------------------
//
// `import uuid`: a UUID is a record of its 32 hex digits. It prints, compares
// and hashes as Python's does, so it can be a dict key. `uuid4()` takes the
// browser's crypto randomness; `uuid5()` hashes with SHA-1, as CPython does.

/** `12345678-1234-...` from 32 hex digits. */
const uuidText = (hex) => `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;

const PyUuid = class {};
Object.defineProperty(PyUuid, "name", { value: "UUID" });

PyUuid.prototype[RECORD] = {
  fields: ["hex", "version", "urn"],
  short: "UUID",
  text: (uuid, forStr) => (forStr ? uuidText(uuid.hex) : `UUID('${uuidText(uuid.hex)}')`),
  eq: (a, b) => b instanceof PyUuid && a.hex === b.hex, // hook for eq
  hash: (uuid) => "u" + uuid.hex,
  compare: (a, b) => (b instanceof PyUuid ? (a.hex < b.hex ? -1 : a.hex > b.hex ? 1 : 0) : undefined), // hook for compare
};
PyUuid.prototype[NOT_DICT] = "record";

/** The UUID of 32 lowercase hex digits. Its version is Python's: only an RFC 4122 one has one. */
function uuidOf(hex) {
  const rfc = (parseInt(hex[16], 16) & 0xc) === 0x8;
  return Object.freeze(Object.assign(new PyUuid(), { hex, version: rfc ? parseInt(hex[12], 16) : null, urn: "urn:uuid:" + uuidText(hex) }));
}

const uuidHex = (bytes) => [...bytes].map((byte) => byte.toString(16).padStart(2, "0")).join("");

/** `UUID(hex)`: from its digits, with or without `-`, `{}` and `urn:uuid:`. */
export function pyUuid(hex) {
  if (typeof hex !== "string") throw pyError("AttributeError", `'${typeOf(hex)}' object has no attribute 'replace'`);
  const digits = hex.replace("urn:", "").replace("uuid:", "").replace(/^[{}]+|[{}]+$/g, "").replaceAll("-", "");
  if (digits.length !== 32) throw pyError("ValueError", "badly formed hexadecimal UUID string");
  if (!/^[0-9a-fA-F]+$/.test(digits)) throw pyError("ValueError", `invalid literal for int() with base 16: ${repr(digits)}`);
  return uuidOf(digits.toLowerCase());
}

/** `uuid4()`: a random UUID. */
export function pyUuid4() {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  bytes[6] = (bytes[6] & 0x0f) | 0x40;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  return uuidOf(uuidHex(bytes));
}

/** SHA-1 of some bytes: its 20 bytes. */
function sha1(bytes) {
  const padded = new Uint8Array(((bytes.length + 72) >> 6) << 6);
  padded.set(bytes);
  padded[bytes.length] = 0x80;
  const view = new DataView(padded.buffer);
  view.setUint32(padded.length - 8, Math.floor(bytes.length / 0x20000000));
  view.setUint32(padded.length - 4, (bytes.length * 8) >>> 0);
  const h = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
  const w = new Uint32Array(80);
  for (let block = 0; block < padded.length; block += 64) {
    for (let i = 0; i < 16; i++) w[i] = view.getUint32(block + i * 4);
    for (let i = 16; i < 80; i++) {
      const x = w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16];
      w[i] = (x << 1) | (x >>> 31);
    }
    let [a, b, c, d, e] = h;
    for (let i = 0; i < 80; i++) {
      const f = i < 20 ? (b & c) | (~b & d) : i < 40 || i >= 60 ? b ^ c ^ d : (b & c) | (b & d) | (c & d);
      const k = i < 20 ? 0x5a827999 : i < 40 ? 0x6ed9eba1 : i < 60 ? 0x8f1bbcdc : 0xca62c1d6;
      const t = (((a << 5) | (a >>> 27)) + f + e + k + w[i]) | 0;
      [e, d, c, b, a] = [d, c, (b << 30) | (b >>> 2), a, t];
    }
    [a, b, c, d, e].forEach((part, i) => (h[i] = (h[i] + part) | 0));
  }
  const out = new Uint8Array(20);
  h.forEach((part, i) => new DataView(out.buffer).setUint32(i * 4, part >>> 0));
  return out;
}

/** `uuid5(namespace, name)`: the same UUID for the same name, always. */
export function pyUuid5(namespace, name) {
  if (!(namespace instanceof PyUuid)) throw pyError("AttributeError", `'${typeOf(namespace)}' object has no attribute 'bytes'`);
  if (typeof name !== "string") throw pyError("TypeError", `can't concat ${typeOf(name)} to bytes`);
  const space = namespace.hex.match(/../g).map((pair) => parseInt(pair, 16));
  const bytes = sha1(Uint8Array.from([...space, ...new TextEncoder().encode(name)])).slice(0, 16);
  bytes[6] = (bytes[6] & 0x0f) | 0x50;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  return uuidOf(uuidHex(bytes));
}

/** `uuid.NAMESPACE_DNS` and the others, for `uuid5()`. */
export const pyUuidNamespaceDns = () => uuidOf("6ba7b8109dad11d180b400c04fd430c8");
export const pyUuidNamespaceUrl = () => uuidOf("6ba7b8119dad11d180b400c04fd430c8");
export const pyUuidNamespaceOid = () => uuidOf("6ba7b8129dad11d180b400c04fd430c8");
export const pyUuidNamespaceX500 = () => uuidOf("6ba7b8149dad11d180b400c04fd430c8");

// --- Statements in helper functions ----------------------------------------
//
// A helper may change a list or dict it made itself (the compiler checks
// which), raise and catch errors, and unpack values. These do each the way
// Python does, errors included.

// `match`: what a `case` pattern checks, beyond `==` and `isinstance`.

/** `case [a, b, *rest]:` matches a list or tuple, never a str, of `length` items, or at least that many with a `*`. */
export function pyMatchSequence(value, length, starred) {
  if (!Array.isArray(value)) return false;
  return starred ? value.length >= length : value.length === length;
}

/** What `*rest` binds: the items from `start` to `after` from the end, as a list. */
export function pyMatchRest(value, start, after) {
  return value.slice(start, value.length - after);
}

/** `case {"type": t}:` matches a dict that has every one of `keys`. */
export function pyMatchMapping(value, keys) {
  return isDict(value) && keys.every((key) => Object.hasOwn(value, keyName(key)));
}

/** What `**rest` binds: a new dict of the other keys. */
export function pyMatchMappingRest(value, keys) {
  const taken = keys.map(keyName);
  const rest = {};
  for (const name of Object.keys(value)) if (!taken.includes(name)) putItem(rest, name, keyUnder(value, name), value[name]);
  return rest;
}

/** `case Point(x=0):` matches only a value that has the attribute. */
export function pyMatchHas(value, name) {
  if (isRecord(value) && value[RECORD].object && name in value) return true; // class hook
  return isRecord(value) && value[RECORD].fields.includes(name);
}

/**
 * Python `isinstance(value, (int, str))`, `types` being the names. A bool is
 * an int, as in Python. JavaScript has one number type, so a whole-valued
 * float such as `2.0` counts as an int, not a float.
 */
export function pyIsinstance(value, types) {
  return types.some((type) => {
    // A `@dataclass`, as its class.
    if (typeof type === "function") return isRecord(value) && value instanceof type;
    switch (type) {
      case "bool":
        return typeof value === "boolean";
      case "int":
        return typeof value === "boolean" || Number.isInteger(value);
      case "float":
        return typeof value === "number" && !Number.isInteger(value);
      case "str":
        return typeof value === "string";
      case "list":
        return Array.isArray(value) && !isTuple(value);
      case "tuple":
        return isTuple(value);
      case "set":
        return isSet(value);
      case "dict":
        return isDict(value);
      default:
        return false;
    }
  });
}

/** For `JSON.stringify`: a set cannot be sent, as in Python's `json`. */
function sendable(key, value) {
  if (isSet(value) || isRecord(value)) {
    throw pyError("TypeError", `Object of type ${typeOf(value)} is not JSON serializable`);
  }
  // A dict with keys that are not strs: its keys as `json.dumps` writes them.
  if (isDict(value) && value[KEYS]) { // hook for putItem
    return Object.fromEntries(dictEntries(value).map(([dictKey, item]) => {
      const text = jsonKey(dictKey, true);
      if (text === undefined) throw pyError("TypeError", `keys must be str, int, float, bool or None, not ${typeOf(dictKey)}`);
      return [text, item];
    }));
  }
  return value;
}

/** A local read where it might not be set yet: Python raises. */
export function pyBound(value, name) {
  if (value === undefined) {
    throw pyError("UnboundLocalError", `cannot access local variable '${name}' where it is not associated with a value`);
  }
  return value;
}

/** `a, b = value`: exactly `count` values, or Python's ValueError. */
export function pyUnpack(value, count) {
  if (isRecord(value) && value[RECORD].iter) value = toList(value); // class hook
  if (!(typeof value === "string" || Array.isArray(value) || isDict(value))) {
    throw pyError("TypeError", `cannot unpack non-iterable ${typeOf(value)} object`);
  }
  const items = toList(value);
  if (items.length < count) {
    throw pyError("ValueError", `not enough values to unpack (expected ${count}, got ${items.length})`);
  }
  if (items.length > count) throw pyError("ValueError", `too many values to unpack (expected ${count})`);
  return items;
}

/**
 * `a, (b, c) = value` and `first, *rest = value`: the names' values, in
 * order, checked as Python checks them. In `shape`, `null` is one name,
 * `"*"` the starred one, which gets a list, and a list a part taken apart
 * again.
 */
export function pyDestructure(value, shape) {
  const out = [];
  destructureInto(value, shape, out);
  return out;
}

function destructureInto(value, shape, out) {
  const star = shape.indexOf("*");
  let items;
  if (star < 0) {
    items = pyUnpack(value, shape.length);
  } else {
    if (isRecord(value) && value[RECORD].iter) value = toList(value); // class hook
    if (!(typeof value === "string" || Array.isArray(value) || isDict(value))) {
      throw pyError("TypeError", `cannot unpack non-iterable ${typeOf(value)} object`);
    }
    const all = toList(value);
    const after = shape.length - star - 1;
    if (all.length < shape.length - 1) {
      throw pyError(
        "ValueError",
        `not enough values to unpack (expected at least ${shape.length - 1}, got ${all.length})`,
      );
    }
    items = [...all.slice(0, star), all.slice(star, all.length - after), ...all.slice(all.length - after)];
  }
  for (let i = 0; i < shape.length; i++) {
    if (Array.isArray(shape[i])) destructureInto(items[i], shape[i], out);
    else out.push(items[i]);
  }
}

/** `for i, (a, b) in items`: each item taken apart, as `pyDestructure` does. */
export function pyDestructureAll(items, shape) {
  return list(items).map((item) => pyDestructure(item, shape));
}

/** The lists of a comprehension's later `for` clauses, joined. */
export function pyFlat(lists) {
  return lists.flat();
}

/** A dict literal with a key that is not a str: `{1: "a", **rest}`. Its
 * parts, in order, are `[key, value]` pairs and `[mapping]`s to spread. */
export function pyDictOf(...parts) {
  const dict = {};
  for (const part of parts) {
    if (part.length === 2) setItem(dict, part[0], part[1]);
    else if (isDict(part[0])) mergeDict(dict, part[0]);
    else throw pyError("TypeError", `'${typeOf(part[0])}' object is not a mapping`);
  }
  return dict;
}

/** `column["format"](value)`: a call of the function a dict holds. */
export function pyCall(callee, ...args) {
  if (typeof callee !== "function") {
    throw pyError("TypeError", `'${typeOf(callee)}' object is not callable`);
  }
  return callee(...args);
}

/** `dict.fromkeys(keys, value)`: each key, with `value`. */
export function pyDictFromkeys(keys, value = null) {
  const dict = {};
  for (const key of toList(keys)) setItem(dict, key, value);
  return dict;
}

/** `xs[0]` on a value of unknown kind: a dict's key `0`; for anything else,
 * `.at()`, as a list, tuple, str, match or object of the app's gives it. */
export function pyItem(base, index) {
  if (isDict(base)) return pyAt(base, index);
  const value = base.at(index);
  return value !== undefined ? value : pyAt(base, index);
}

/**
 * `{k: v for ...}`: a dict from key and value pairs. A dict's keys are
 * strings here, so a key of another kind is refused, not turned into one.
 */
export function pyDictFrom(pairs) {
  const dict = {};
  for (const [key, value] of pairs) setItem(dict, key, value);
  return dict;
}

/** A list position for `items[i] = x`, `del items[i]` and `pop(i)`. */
function position(items, index, problem) {
  if (!isInt(index)) {
    throw pyError("TypeError", `list indices must be integers or slices, not ${typeOf(index)}`);
  }
  const at = Number(index) < 0 ? items.length + Number(index) : Number(index);
  if (at < 0 || at >= items.length) throw pyError("IndexError", problem);
  return at;
}

/** `items.insert(i, x)`: a position past either end inserts at that end. */
export function pyInsert(items, index, value) {
  let at = integer(index);
  if (at < 0) at = Math.max(0, items.length + at);
  items.splice(Math.min(at, items.length), 0, value);
}

/** `items.pop()` or `items.pop(i)`. */
export function pyPop(items, index = -1) {
  if (items.length === 0) throw pyError("IndexError", "pop from empty list");
  return items.splice(position(items, index, "pop index out of range"), 1)[0];
}

/** `d.pop(key)`, or `d.pop(key, default)`, which gives the default for a missing key. */
export function pyDictPop(dict, key, ...fallback) {
  const name = keyName(key);
  if (!Object.hasOwn(dict, name)) {
    if (fallback.length) return fallback[0];
    throw pyError("KeyError", repr(key));
  }
  const value = dict[name];
  delete dict[name];
  return value;
}

/** `d.setdefault(key, default)`: the value, set to the default first if missing. */
export function pySetdefault(dict, key, fallback = null) {
  const name = keyName(key);
  if (!Object.hasOwn(dict, name)) putItem(dict, name, key, fallback);
  return dict[name];
}

/** `d.popitem()`: the last key and value put in, taken out. */
export function pyPopitem(dict) {
  const keys = Object.keys(dict);
  if (keys.length === 0) throw pyError("KeyError", "'popitem(): dictionary is empty'");
  const name = keys[keys.length - 1];
  const value = dict[name];
  const key = keyUnder(dict, name);
  delete dict[name];
  return tuple([key, value]);
}

/** `items.sort(key=..., reverse=...)`, in place, stable, as Python sorts. */
export function pySortInPlace(items, key = null, reverse = false) {
  const order = sorted(items, key, reverse);
  items.splice(0, items.length, ...order);
}

/** `items.reverse()`, in place. */
export function pyReverseInPlace(items) {
  items.reverse();
}

/** `items.remove(x)`: the first item equal to `x`, as Python compares. */
export function pyRemove(items, value) {
  const at = items.findIndex((item) => eq(item, value));
  if (at < 0) throw pyError("ValueError", "list.remove(x): x not in list");
  items.splice(at, 1);
}

/** `items.clear()` or `d.clear()`. */
export function pyClear(value) {
  if (Array.isArray(value)) value.length = 0;
  else if (isSet(value)) value.items.clear();
  else for (const key of Object.keys(value)) delete value[key];
}

/** `d.update(other)`: another dict, or a list of key and value pairs. */
export function pyUpdate(dict, other) {
  if (dict[COLLECTION]?.update) return dict[COLLECTION].update(dict, other); // record hook
  if (isDict(other)) {
    mergeDict(dict, other);
    return;
  }
  if (!Array.isArray(other) && !isIterator(other)) throw pyError("TypeError", `'${typeOf(other)}' object is not iterable`);
  for (const pair of other) {
    const [key, value] = pyUnpack(pair, 2);
    setItem(dict, key, value);
  }
}

/** `items[i] = x` or `d[key] = x`. */
export function pySetAt(base, index, value) {
  if (isDict(base)) {
    setItem(base, index, value);
    return;
  }
  if (typeof base === "string" || isTuple(base)) {
    throw pyError("TypeError", `'${typeOf(base)}' object does not support item assignment`);
  }
  base[position(base, index, "list assignment index out of range")] = value;
}

/** `del items[i]` or `del d[key]`. */
export function pyDelAt(base, index) {
  if (isTuple(base)) throw pyError("TypeError", "'tuple' object doesn't support item deletion");
  if (isDict(base)) {
    const name = keyName(index);
    if (!Object.hasOwn(base, name)) throw pyError("KeyError", repr(index));
    delete base[name];
    return;
  }
  base.splice(position(base, index, "list assignment index out of range"), 1);
}

/** `raise ValueError("...")`. */
export function pyRaise(name, message) {
  return pyError(name, message);
}

// Which error is a kind of which, for `except`: a KeyError is a LookupError.
const PARENT_ERRORS = {
  JSONDecodeError: "ValueError", // record hook
  StatisticsError: "ValueError", // record hook
  ZoneInfoNotFoundError: "KeyError", // hook for pyZoneInfo
  ZeroDivisionError: "ArithmeticError",
  OverflowError: "ArithmeticError",
  KeyError: "LookupError",
  IndexError: "LookupError",
  UnboundLocalError: "NameError",
  NotImplementedError: "RuntimeError",
};

/** Whether `except (A, B):` catches `error`. Every error is an `Exception`. */
export function pyCatches(error, names) {
  if (names.includes("Exception")) return true;
  for (let name = error?.name; name; name = PARENT_ERRORS[name]) {
    if (names.includes(name)) return true;
  }
  return false;
}

/** `except ValueError as e`: `e` is the message, what Python's `str(e)` gives. */
export function pyMessage(error) {
  return error instanceof Error ? error.message : String(error);
}

/**
 * `repr(e)` in `except KeyError as e`, `e` being `value`: the error's class
 * and its message, `KeyError('price')`, as Python writes it. A KeyError's
 * message is its key's `repr()` already. `repr()` of `value` alone if `e`
 * was set to something else since.
 */
export function pyErrorRepr(value, error) {
  if (!(error instanceof Error) || value !== error.message) return repr(value);
  let key = false;
  for (let name = error.name; name; name = PARENT_ERRORS[name]) key ||= name === "KeyError";
  const shown = error.message === "" ? "" : key ? error.message : repr(error.message);
  return `${error.name}(${shown})`;
}

function sequence(value, what) {
  if (typeof value === "string" || Array.isArray(value)) return value;
  throw pyError("TypeError", `'${typeOf(value)}' object is not ${what}`);
}

/** Python `base[i]` for a position or key known only while running. */
export function pyAt(base, index) {
  if (isRecord(base) && base[RECORD].item) return base[RECORD].item(base, index); // record hook
  if (isDict(base)) {
    const name = keyName(index);
    if (Object.hasOwn(base, name)) return base[name];
    if (base[COLLECTION]) return base[COLLECTION].missing(base, index); // record hook
    throw pyError("KeyError", repr(index));
  }
  sequence(base, "subscriptable");
  const kind = typeof base === "string" ? "string" : isTuple(base) ? "tuple" : base[NOT_DICT] === "deque" ? "deque" : "list";
  if (!isInt(index)) {
    const type = typeOf(index);
    throw pyError(
      "TypeError",
      kind === "string" ? `string indices must be integers, not '${type}'`
        : kind === "deque" ? `sequence index must be integer, not '${type}'`
        : `${kind} indices must be integers or slices, not ${type}`,
    );
  }
  const position = Number(index) < 0 ? base.length + Number(index) : Number(index);
  if (position < 0 || position >= base.length) {
    throw pyError("IndexError", `${kind} index out of range`);
  }
  return base[position];
}

/**
 * `d["key"]`: the value, or Python's KeyError when the key is missing. Every
 * value a dict's prototype gives is a function (`constructor`), so a plain
 * dict's value that is not one is surely its own. Anything else (a missing
 * key, a function, a base that is not a plain dict) takes `pyAt`'s full check.
 */
export function pyKey(base, key) {
  const value = base[key];
  return value !== undefined && typeof value !== "function" && base.constructor === Object ? value : pyAt(base, key);
}

/** `xs[0]` on a list, tuple or str: the item, or Python's IndexError when the
 * position is past either end. No item is `undefined`, so one check does. */
export function pyPosition(base, index) {
  const value = base.at(index);
  return value !== undefined ? value : pyAt(base, index);
}

/** Python `base[start:stop:step]`, for strings and lists. */
export function pySlice(base, start, stop, step) {
  sequence(base, "subscriptable");
  const length = base.length;
  const bound = (value) => {
    if (value === null || value === undefined) return null;
    if (!isInt(value)) {
      throw pyError(
        "TypeError",
        "slice indices must be integers or None or have an __index__ method",
      );
    }
    return Number(value);
  };
  step = bound(step) ?? 1;
  if (step === 0) throw pyError("ValueError", "slice step cannot be zero");
  // CPython's `slice.indices`: clamp into range, from either end.
  const clamp = (value, fallback) => {
    if (value === null) return fallback;
    if (value < 0) value += length;
    if (step > 0) return Math.min(Math.max(value, 0), length);
    return Math.min(Math.max(value, -1), length - 1);
  };
  const from = clamp(bound(start), step > 0 ? 0 : length - 1);
  const to = clamp(bound(stop), step > 0 ? length : -1);
  const items = typeof base === "string" ? [...base] : base;
  if (step === 1) {
    const part = items.slice(from, Math.max(from, to));
    return typeof base === "string" ? part.join("") : isTuple(base) ? tuple(part) : part;
  }
  const out = [];
  for (let i = from; step > 0 ? i < to : i > to; i += step) out.push(items[i]);
  return typeof base === "string" ? out.join("") : isTuple(base) ? tuple(out) : out;
}

function group(digits) {
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
}

/** Python's exponent form: `1.5e+03`, with at least two exponent digits. */
function exponent(value, digits) {
  const [mantissa, power] = value.toExponential(digits).split("e");
  const sign = power[0] === "-" ? "-" : "+";
  return `${mantissa}e${sign}${power.replace(/^[+-]/, "").padStart(2, "0")}`;
}

/** Python's general form, used for a precision with no type: `{x:.3}`. */
function general(value, precision) {
  if (!Number.isFinite(value)) return String(value);
  const p = precision === 0 ? 1 : precision;
  const power = value === 0 ? 0 : Number(value.toExponential(p - 1).split("e")[1]);
  const text = power >= -4 && power < p ? fixed(value, p - 1 - power) : exponent(value, p - 1);
  // Trailing zeros go, as does a bare point.
  return text.replace(/(\.\d*?)0+(?=$|e)/, "$1").replace(/\.(?=$|e)/, "");
}

const SPEC = /^(?:(.)?([<>^=]))?([+\- ])?(0)?(\d+)?(,)?(?:\.(\d+))?([dfes%])?$/;

/**
 * An f-string replacement field with a format spec: `f"{price:,.2f}"`.
 * Supports fill and alignment, sign, width, `,` grouping, precision, and
 * the types `d`, `f`, `e`, `%` and `s`. `!r` formats the `repr()` instead.
 */
export function pyFormat(value, spec, useRepr, float = false) {
  // A float the compiler knows of: a whole one is still a float, `1,234.0`,
  // and a float's repr is its str. What isn't a number after all (`td / 2`
  // is a timedelta) is formatted as it is.
  float &&= typeof value === "number";
  if (useRepr && !float) value = repr(value);
  if (spec === "") return float ? floatStr(value) : str(value);
  // A date's spec is its strftime format: `f"{day:%d %b}"`.
  if (isRecord(value) && value[RECORD].format) return dtRecordFormat(value, spec); // record hook
  const match = SPEC.exec(spec);
  if (!match) throw pyError("ValueError", `Invalid format specifier '${spec}'`);
  let [, fill, align, sign, zero, width, comma, precision, type] = match;
  if (zero && !align) [fill, align] = ["0", "="];
  fill ??= " ";
  width = width === undefined ? 0 : Number(width);
  precision = precision === undefined ? undefined : Number(precision);

  let body;
  let prefix = "";
  if (typeof value === "string") {
    if (type && type !== "s") {
      throw pyError("ValueError", `Unknown format code '${type}' for object of type 'str'`);
    }
    if (sign) throw pyError("ValueError", "Sign not allowed in string format specifier");
    if (comma) throw pyError("ValueError", "Cannot specify ',' with 's'.");
    if (align === "=") {
      throw pyError("ValueError", "'=' alignment not allowed in string format specifier");
    }
    body = precision === undefined ? value : [...value].slice(0, precision).join("");
    align ??= "<";
  } else if (isNum(value)) {
    const number = Number(value);
    if (type === "s") {
      throw pyError("ValueError", `Unknown format code 's' for object of type '${typeOf(value)}'`);
    }
    if (type === "d") {
      if (float || !isInt(value)) {
        throw pyError("ValueError", `Unknown format code 'd' for object of type '${float ? "float" : typeOf(value)}'`);
      }
      if (precision !== undefined) {
        throw pyError("ValueError", "Precision not allowed in integer format specifier");
      }
    }
    const negative = number < 0 || Object.is(number, -0);
    const magnitude = Math.abs(number);
    let digits;
    if (type === "f") digits = fixed(magnitude, precision ?? 6);
    else if (type === "%") digits = fixed(magnitude * 100, precision ?? 6) + "%";
    else if (type === "e") digits = exponent(magnitude, precision ?? 6);
    else if (type === "d" || (precision === undefined && isInt(value) && !float)) {
      digits = String(magnitude);
    } else if (precision !== undefined) digits = general(magnitude, precision);
    else digits = float ? floatStr(magnitude) : str(magnitude);
    if (!Number.isFinite(magnitude)) digits = Number.isNaN(magnitude) ? "nan" : "inf";
    if (comma) {
      const [whole, ...rest] = digits.split(/(?=[.e%])/);
      digits = group(whole) + rest.join("");
    }
    prefix = negative && !Number.isNaN(number) ? "-" : sign === "+" ? "+" : sign === " " ? " " : "";
    body = digits;
    align ??= ">";
  } else {
    throw pyError("TypeError", `unsupported format string passed to ${typeOf(value)}.__format__`);
  }

  const padding = Math.max(0, width - prefix.length - [...body].length);
  if (align === "=") return prefix + fill.repeat(padding) + body;
  const text = prefix + body;
  if (align === "<") return text + fill.repeat(padding);
  if (align === ">") return fill.repeat(padding) + text;
  const left = Math.floor(padding / 2);
  return fill.repeat(left) + text + fill.repeat(padding - left);
}

/**
 * Build `fn` inside a fresh scope. Returns its result and a disposer. If
 * `fn` raises, what it had started is stopped before the error goes on.
 */
function scope(fn) {
  const cleanups = [];
  const previous = OWNER;
  OWNER = cleanups;
  const stop = () => cleanUp(cleanups);
  try {
    return [fn(), stop];
  } catch (error) {
    stop();
    throw error;
  } finally {
    OWNER = previous;
  }
}

/**
 * Run a scope's cleanups, emptying it: each is a function, or an effect to
 * stop, pushed as it is (see `effect`).
 */
function cleanUp(cleanups) {
  for (const cleanup of cleanups.splice(0)) {
    if (typeof cleanup === "function") cleanup();
    else dispose(cleanup);
  }
}

function run(node) {
  if (node.disposed) return; // Queued before disposal; must not resurrect.
  // Drop stale edges so branches resubscribe correctly (a first run has none).
  if (node.sources.size) unsubscribe(node);
  const previous = CURRENT;
  CURRENT = node;
  try {
    node.fn();
  } catch (error) {
    // One failing effect must not abort the rest of the flush. Report it the
    // way an uncaught error would be, tell the page it belongs to, and carry on.
    report(error);
    node.catcher?.(error);
  } finally {
    CURRENT = previous;
  }
}

/**
 * Report an error as an uncaught one would be: in the console, and to
 * `spidder dev`'s error panel. Once: a computed value that failed raises the
 * same error in everything that reads it.
 */
function report(error) {
  const object = typeof error === "object" && error !== null;
  if (object && REPORTED.has(error)) return;
  if (object) REPORTED.add(error);
  (globalThis.reportError ?? console.error)(error);
}

function unsubscribe(node) {
  for (const subscribers of node.sources) subscribers.delete(node);
  node.sources.clear();
}

function dispose(node) {
  node.disposed = true;
  unsubscribe(node);
}

/** Coalesce updates so a burst of sets costs one flush. */
function schedule(node) {
  if (node.queued) return;
  node.queued = true;
  heapPush(node);
  if (flushing) return;
  flushing = true;
  queueMicrotask(flush);
}

/**
 * Run everything queued, oldest first: in the order the nodes were made.
 *
 * A conditional's effect is older than everything in the branch it built,
 * so it runs first and removes a branch that no longer shows before
 * anything inside can run with values that no longer fit, such as
 * `file["size"]` once `file` is None. A computed value is older than what
 * reads it, so `total` is worked out before the text that shows both
 * `items` and `total`, which is written once, with both new.
 */
function flush() {
  while (QUEUE.length) {
    const node = heapPop();
    node.queued = false;
    run(node); // which skips a disposed node
  }
  flushing = false;
}

/** Add `node` to `QUEUE`: move it up past every older parent. */
function heapPush(node) {
  let at = QUEUE.push(node) - 1;
  for (let up; at && QUEUE[(up = (at - 1) >> 1)].order > node.order; at = up) QUEUE[at] = QUEUE[up];
  QUEUE[at] = node;
}

/** Take the oldest node from `QUEUE`: move the last one down from the top. */
function heapPop() {
  const top = QUEUE[0];
  const last = QUEUE.pop();
  let at = 0;
  for (let child = 1; child < QUEUE.length; at = child, child = 2 * at + 1) {
    if (QUEUE[child + 1]?.order < QUEUE[child].order) child++;
    if (QUEUE[child].order >= last.order) break;
    QUEUE[at] = QUEUE[child];
  }
  if (QUEUE.length) QUEUE[at] = last;
  return top;
}
