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

/** Effects queued for the next microtask, deduplicated. */
const PENDING = new Set();
let flushing = false;

/** Create a reactive value. */
export function signal(initial) {
  let value = initial;
  const subscribers = new Set();

  return {
    get() {
      // Reading inside an effect is what wires the dependency. This is why
      // there are no dependency arrays.
      if (CURRENT) {
        subscribers.add(CURRENT);
        CURRENT.sources.add(subscribers);
      }
      return value;
    },
    set(next) {
      if (Object.is(value, next)) return; // Equal values change nothing.
      value = next;
      for (const sub of subscribers) schedule(sub);
    },
  };
}

/** Run `fn` now, and again whenever a signal it read changes. */
export function effect(fn) {
  const node = { fn, sources: new Set(), disposed: false };
  if (OWNER) OWNER.push(() => dispose(node));
  run(node);
  return () => dispose(node);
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

  let rows = []; // { key, item, node, dispose }, in DOM order
  let warned = false;

  const removeRow = (row) => {
    row.dispose();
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
      for (const row of rows) removeRow(row);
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
      return { key, item, node: null, dispose: null, position: -1 };
    });

    for (const queue of pool.values()) for (const row of queue) removeRow(row);

    for (const row of next) {
      if (row.node) continue;
      const item = signal(row.item);
      const [node, dispose] = scope(() => buildRow(item));
      Object.assign(row, { item, node, dispose });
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
  if (name === "value") {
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
 * answer can never overwrite a fresh one. A URL of None fetches nothing.
 * Leaving the page cancels the request. Returns a function that fetches the
 * current URL again (`reload`).
 */
export function fetchJson(url, data, loading, error, options) {
  let controller = null;
  let latest = 0; // which request may still write its answer
  let current = null;

  const load = (target) => {
    const request = ++latest;
    if (controller) controller.abort();
    controller = null;
    if (target === null || target === undefined) {
      loading.set(false);
      return;
    }
    controller = new AbortController();
    loading.set(true);
    error.set(null);
    fetch(target, requestInit(null, options, controller.signal))
      .then(readResponse)
      .then((value) => {
        if (request !== latest) return;
        data.set(value);
        loading.set(false);
      })
      .catch((failure) => {
        if (request !== latest || failure.name === "AbortError") return;
        error.set(String(failure.message || failure));
        loading.set(false);
      });
  };

  effect(() => {
    current = url();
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
 * string as text.
 *
 * While a request is out, `pending` is True and further calls are ignored,
 * so a double-clicked Submit sends once. On success, `result` (if asked for)
 * holds the answer and `then(answer)` runs; on failure, `error` holds the
 * message and `then` does not run. Leaving the page cancels the request.
 */
export function send(method, url, pending, error, result, then, options) {
  let controller = null;
  const alive = lifetime(() => {
    if (controller) controller.abort();
  });
  return (body) => {
    if (!alive() || untrack(() => pending.get())) return;
    controller = new AbortController();
    pending.set(true);
    error.set(null);
    fetch(untrack(url), requestInit({ method, body }, options, controller.signal))
      .then(readResponse)
      .then((value) => {
        if (!alive()) return;
        if (result) result.set(value);
        pending.set(false);
        if (then) untrack(() => then(value));
      })
      .catch((failure) => {
        if (!alive() || failure.name === "AbortError") return;
        error.set(String(failure.message || failure));
        pending.set(false);
      });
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
      const text = typeof body === "string";
      init.body = text ? body : JSON.stringify(body);
      const named = Object.keys(init.headers).some((key) => key.toLowerCase() === "content-type");
      if (!named) init.headers["Content-Type"] = text ? "text/plain; charset=utf-8" : "application/json";
    }
  }
  return init;
}

/**
 * A response's answer: parsed JSON, or text, or None for an empty answer
 * (such as 204 No Content). An HTTP error status becomes an Error with
 * a message like "404 Not Found".
 */
function readResponse(response) {
  if (!response.ok) {
    throw new Error(`${response.status} ${response.statusText}`.trim());
  }
  const type = response.headers.get("content-type") || "";
  return response.text().then((text) => {
    if (text === "") return null;
    return type.includes("json") ? JSON.parse(text) : text;
  });
}

/**
 * The value an event gives a handler that takes a parameter: the key for a
 * key event; `checked` for a checkbox or radio; a number (or `None` when
 * empty) for a number or range input; otherwise the text typed or picked.
 * The event object itself never reaches Python code.
 */
export function value(event) {
  if (event.type === "keydown" || event.type === "keyup") return event.key;
  const el = event.target;
  if (el.type === "checkbox" || el.type === "radio") return el.checked;
  if (el.type === "number" || el.type === "range") return el.value === "" ? null : Number(el.value);
  return el.value;
}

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

const isDict = (value) =>
  value !== null && typeof value === "object" && !Array.isArray(value);

const typeName = (value) =>
  value === null || value === undefined
    ? "NoneType"
    : Array.isArray(value)
      ? "list"
      : isDict(value)
        ? "dict"
        : { string: "str", number: "int", boolean: "bool" }[typeof value] ?? typeof value;

/** Python truthiness: empty strings, lists and dicts are falsy. */
export function truthy(value) {
  if (Array.isArray(value) || typeof value === "string") return value.length > 0;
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

/** Python `==`: lists and dicts compare by value, not by reference. */
export function eq(a, b) {
  if (a === b) return true;
  if (Array.isArray(a)) {
    return Array.isArray(b) && a.length === b.length && a.every((x, i) => eq(x, b[i]));
  }
  if (isDict(a)) {
    if (!isDict(b)) return false;
    const keys = Object.keys(a);
    return keys.length === Object.keys(b).length &&
      keys.every((key) => Object.hasOwn(b, key) && eq(a[key], b[key]));
  }
  return false;
}

/** Python `len()`. */
export function len(value) {
  if (Array.isArray(value) || typeof value === "string") return value.length;
  if (isDict(value)) return Object.keys(value).length;
  throw new TypeError(`object of type '${typeName(value)}' has no len()`);
}

/** Python `item in container`. */
export function contains(container, item) {
  if (typeof container === "string") return container.includes(item);
  if (Array.isArray(container)) return container.some((x) => eq(x, item));
  if (isDict(container)) return Object.hasOwn(container, item);
  throw new TypeError(`argument of type '${typeName(container)}' is not iterable`);
}

/** Python `list(x)`: a shallow copy, iterating strings and dicts like Python. */
export function list(value) {
  return [...toList(value)];
}

/** Python `reversed(x)`, as a list. */
export function reversed(value) {
  return list(value).reverse();
}

/**
 * Python `sorted(x)`. JavaScript's default sort compares as strings, so
 * `[10, 9]` would stay `[10, 9]`; this orders numbers numerically.
 */
export function sorted(value) {
  return list(value).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
}

/** The items of an iterable, without copying a list that already is one. */
function toList(value) {
  if (Array.isArray(value)) return value;
  if (typeof value === "string") return [...value];
  if (isDict(value)) return Object.keys(value);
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
  if (Array.isArray(value) || isDict(value)) return repr(value);
  return String(value);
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
  if (Array.isArray(value)) return "[" + value.map(repr).join(", ") + "]";
  if (isDict(value)) {
    return "{" + Object.entries(value).map(([k, v]) => `${repr(k)}: ${repr(v)}`).join(", ") + "}";
  }
  return str(value);
}

/** Build `fn` inside a fresh scope. Returns its result and a disposer. */
function scope(fn) {
  const cleanups = [];
  const previous = OWNER;
  OWNER = cleanups;
  try {
    return [fn(), () => {
      for (const cleanup of cleanups.splice(0)) cleanup();
    }];
  } finally {
    OWNER = previous;
  }
}

function run(node) {
  if (node.disposed) return; // Queued before disposal; must not resurrect.
  unsubscribe(node); // Drop stale edges so branches resubscribe correctly.
  const previous = CURRENT;
  CURRENT = node;
  try {
    node.fn();
  } catch (error) {
    // One failing effect must not abort the rest of the flush. Report it the
    // way an uncaught error would be, and carry on.
    (globalThis.reportError ?? console.error)(error);
  } finally {
    CURRENT = previous;
  }
}

function unsubscribe(node) {
  for (const subscribers of node.sources) subscribers.delete(node);
  node.sources.clear();
}

function dispose(node) {
  node.disposed = true;
  unsubscribe(node);
  PENDING.delete(node);
}

/** Coalesce updates so a burst of sets costs one flush. */
function schedule(node) {
  PENDING.add(node);
  if (flushing) return;
  flushing = true;
  queueMicrotask(() => {
    const queue = [...PENDING];
    PENDING.clear();
    flushing = false;
    for (const node of queue) run(node);
  });
}
