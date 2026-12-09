// spidder runtime — fine-grained reactivity in ~40 lines.
//
// A signal holds a value and the set of effects that read it. Setting a signal
// notifies only those effects, and each one writes a single DOM node. There is
// no virtual tree and nothing is diffed.

/** The effect currently running, if any. Reads during a run subscribe to it. */
let CURRENT = null;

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
  const node = { fn, sources: new Set() };
  run(node);
  return () => dispose(node);
}

function run(node) {
  dispose(node); // Drop stale edges so branches resubscribe correctly.
  const previous = CURRENT;
  CURRENT = node;
  try {
    node.fn();
  } finally {
    CURRENT = previous;
  }
}

function dispose(node) {
  for (const subscribers of node.sources) subscribers.delete(node);
  node.sources.clear();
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
