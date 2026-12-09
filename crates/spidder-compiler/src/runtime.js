// spidder runtime — fine-grained reactivity with ownership.
//
// A signal holds a value and the set of effects that read it. Setting a signal
// notifies only those effects, and each one writes a single DOM node. There is
// no virtual tree and nothing is diffed.
//
// Effects belong to the scope that created them. When a conditional branch is
// removed, its scope is disposed, which stops every effect inside it — so
// nodes that have left the page are never written to again.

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
 * Format a value for display the way Python's `str()` would, for the types
 * the compiler currently supports. JavaScript would print `true`, `null`.
 */
export function str(value) {
  if (value === true) return "True";
  if (value === false) return "False";
  if (value === null || value === undefined) return "None";
  return String(value);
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
