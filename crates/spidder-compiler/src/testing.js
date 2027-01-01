// spidder test runtime: what `spidder.testing` does, in the browser.
//
// Only test files import it; an app never does, so nothing here reaches an
// app's build. It imports the app's own runtime, the same module the
// components use, so what it renders is built exactly as the app builds it.
//
// A test is an async function: each call here that acts on the page or looks
// at it is awaited, and first lets the page settle, so the Python reads as
// plain steps. Effects run in a microtask, a fetch's answer in a later one;
// a macrotask lets all of them run. A read, such as `el.text`, does not wait.
//
// Each test runs in a page of its own (an iframe, from `spidder test`), so
// state at the top of a file, the URL and storage start fresh for each.

import * as rt from "./runtime.js";

// Before the test file loads, and with it a `saved_state()` at the top of one
// of the app's: no test finds what another, or an app at this address, kept.
rt.savedInMemory();
rt.showAtOnce();

/** Byte offset in the test file of the statement running: a failure is
 * reported there. Set by `at()`, which the compiled test calls. */
let AT = 0;

/** Errors the app reported while the test ran: in an effect, a handler, a
 * timer. Thrown at the next step, where the test is. */
const REPORTED = [];

/** How long `find` waits for its element, in milliseconds. */
const FIND_WAIT = 1000;

addEventListener("error", (event) => {
  REPORTED.push(event.error ?? new Error(event.message));
  event.preventDefault();
});
addEventListener("unhandledrejection", (event) => {
  REPORTED.push(event.reason instanceof Error ? event.reason : new Error(String(event.reason)));
  event.preventDefault();
});

/** Where the test is: the statement at this byte offset. */
export function at(offset) {
  AT = offset;
}

/** An error the test fails with, named as Python would name it. */
function failure(name, message) {
  const error = new Error(message);
  error.name = name;
  error.at = AT;
  return error;
}

// One task later: every microtask, so every effect, has run by then. A
// message, not `setTimeout(0)`, which browsers hold back 4 ms once timers
// nest, and a test settles after every step.
const CHANNEL = new MessageChannel();
const WAITING = [];
CHANNEL.port1.onmessage = () => WAITING.shift()();
function nextTask() {
  return new Promise((resolve) => {
    WAITING.push(resolve);
    CHANNEL.port2.postMessage(null);
  });
}

/** Let effects run, and answers from `mock_fetch()` arrive, then raise
 * what the app reported meanwhile. An answer takes a few steps (the
 * response, its body, what the app does with it, which may fetch again),
 * so this waits while they go on, a task at a time. A `delay=` answer is
 * not waited for: it stands for a slow server, and `find` waits for what
 * it brings, or `wait` brings it at once. */
async function settle() {
  // Once an answer has moved, a few quiet tasks in a row: the app's own
  // reading of it (an upload's, made by the runtime) may take one.
  let quiet = 0;
  let moved = false;
  for (let round = 0; round < 100; round++) {
    const before = ACTIVITY;
    await nextTask();
    if (READING.size > 0) await readings();
    if (ACTIVITY !== before || ANSWERING > 0) {
      moved = true;
      quiet = 0;
    } else if (++quiet >= (moved ? 3 : 1)) {
      break;
    }
  }
  if (REPORTED.length > 0) {
    const error = REPORTED.shift();
    REPORTED.length = 0;
    if (error.at === undefined) error.at = AT;
    throw error;
  }
}

/** Until every body being read has been. Tasks can't be counted for this:
 * Firefox reads one on another thread, which on a busy machine takes longer
 * than a hundred tasks. A body that never ends, which only an app's own
 * JavaScript can make, is given up on after five seconds. */
async function readings() {
  let timer;
  const enough = new Promise((resolve) => (timer = LATER(resolve, 5000)));
  await Promise.race([Promise.allSettled([...READING]), enough.then(() => READING.clear())]);
  NEVER_MIND(timer);
}

// The browser's own clock, before `standIn` puts the test's in its place.
const LATER = window.setTimeout.bind(window);
const NEVER_MIND = window.clearTimeout.bind(window);

// --- What `render` gives, and what is found on it ---------------------------

const ELEMENT = Symbol("element");
let MADE = 0;

/** The screen `render()` gives: the page it put the view on. */
class Screen {
  constructor(root) {
    this[ELEMENT] = root;
  }
}

/** An element found on the page. One per element, so `==` is `is`. */
class Found {
  constructor(el) {
    this[ELEMENT] = el;
    // Enumerable, so Python's `==`, which compares an object's fields, tells
    // two elements apart.
    this.element = ++MADE;
  }
}

const FOUND = new WeakMap();
function found(el) {
  let handle = FOUND.get(el);
  if (!handle) FOUND.set(el, (handle = new Found(el)));
  return handle;
}

/** `<button "+">`, `[<li "Milk">, <li "Eggs">]`, else Python's repr. */
function repr(value) {
  if (value instanceof Found) {
    const el = value[ELEMENT];
    const shown = textOf(el);
    const short = shown.length > 40 ? shown.slice(0, 39) + "…" : shown;
    return `<${el.tagName.toLowerCase()}${short ? ` "${short}"` : ""}>`;
  }
  if (value instanceof Screen) return "<screen>";
  if (Array.isArray(value) && value.some((item) => item instanceof Found || item instanceof Screen)) {
    return "[" + value.map(repr).join(", ") + "]";
  }
  return rt.pyFormat(value, "", true);
}

/** What `assert` raises: `assert '3' == '2'`, as pytest shows it. */
export function failed(op, left, right, message) {
  if (message !== null) return failure("AssertionError", message);
  if (op === null) return failure("AssertionError", `assert ${repr(left)}`);
  return failure("AssertionError", `assert ${repr(left)} ${op} ${repr(right)}`);
}

/** The page element a method is called on, or Python's AttributeError. */
function scopeOf(target, method) {
  if (target instanceof Screen || target instanceof Found) return target[ELEMENT];
  throw failure("AttributeError", `'${typeOf(target)}' object has no attribute '${method}'`);
}

/** The element an action is done to. */
function elementOf(target, action) {
  if (target instanceof Found) return target[ELEMENT];
  const what = target instanceof Screen ? "the screen" : `a ${typeOf(target)}`;
  throw failure("TypeError", `${action}() takes an element, from find(), not ${what}`);
}

function typeOf(value) {
  if (value === null || value === undefined) return "NoneType";
  if (Array.isArray(value)) return "list";
  return { string: "str", number: "int", boolean: "bool" }[typeof value] ?? "object";
}

// --- render -----------------------------------------------------------------

/** `render(Counter(start=1))`: build the view on the page, as the app would. */
export async function render(build, options = {}) {
  // The app sees the path it would be at: `/`, or `url=` for a page of an
  // app with a Router. The test's page is at a real address on the test
  // server, so the path changes as it would in the app.
  const url = options.url ?? "/";
  if (typeof url !== "string" || !url.startsWith("/") || url.startsWith("//")) {
    throw failure("TypeError", `render(url=) takes a path in the app, such as "/users/42", not ${rt.pyFormat(url, "", true)}`);
  }
  history.replaceState(null, "", url);
  // A test starts light, whatever the `theme` setting or the machine says,
  // so it passes the same everywhere; `theme="dark"` starts it dark.
  const theme = options.theme ?? "light";
  if (theme !== "light" && theme !== "dark") {
    throw failure("TypeError", `render(theme=) takes "light" or "dark", not ${rt.pyFormat(theme, "", true)}`);
  }
  rt.showTheme(theme);
  // An app already on the page reads the address again, as after Back.
  dispatchEvent(new PopStateEvent("popstate", { state: null }));
  const root = document.createElement("div");
  document.body.appendChild(root);
  rt.mount(build, root);
  await settle();
  return new Screen(root);
}

// --- Finding ----------------------------------------------------------------

/** Text as a person reads it: runs of white space are one space. */
const normal = (text) => (text ?? "").replace(/\s+/g, " ").trim();
const textOf = (el) => normal(el.textContent);

/** The element's own text, without its children's: an `li` holding "Milk"
 * and a delete button is "Milk". */
const ownText = (el) =>
  normal([...el.childNodes].filter((node) => node.nodeType === 3).map((node) => node.data).join(""));

/** Whether someone could see it: not hidden, not in a closed dialog. An
 * option of a select is seen as its select is, unless it is hidden itself:
 * while the select is closed it has no box, and Chrome says it can't be
 * seen, yet it is one of the choices the select offers. */
function visible(el) {
  const select = el.tagName === "OPTION" || el.tagName === "OPTGROUP" ? el.closest("select") : null;
  if (select) {
    for (let at = el; at !== select; at = at.parentElement) {
      if (getComputedStyle(at).display === "none") return false;
    }
    return visible(select);
  }
  return typeof el.checkVisibility === "function" ? el.checkVisibility({ visibilityProperty: true }) : true;
}

/** Whether a test can find it: what can be seen, and an audio with no
 * controls where it is seen. That audio is never drawn, yet it is what an
 * app's own buttons play, so a test fires its events. */
function findable(el) {
  if (el.tagName === "AUDIO" && !el.controls) return el.parentElement !== null && visible(el.parentElement);
  return visible(el);
}

/** The ARIA role an element has, given or implied by its tag. */
function roleOf(el) {
  const given = el.getAttribute("role");
  if (given) return given.trim().split(/\s+/)[0];
  const tag = el.tagName.toLowerCase();
  switch (tag) {
    case "button":
      return "button";
    case "a":
      return el.hasAttribute("href") ? "link" : null;
    case "input": {
      const type = (el.getAttribute("type") || "text").toLowerCase();
      if (["button", "submit", "reset", "image"].includes(type)) return "button";
      if (type === "checkbox" || type === "radio") return type;
      if (type === "range") return "slider";
      if (type === "number") return "spinbutton";
      if (type === "search") return "searchbox";
      if (["text", "email", "tel", "url"].includes(type)) return "textbox";
      return null;
    }
    case "textarea":
      return "textbox";
    case "select":
      return el.multiple || el.size > 1 ? "listbox" : "combobox";
    case "option":
      return "option";
    case "ul":
    case "ol":
      return "list";
    case "li":
      return "listitem";
    case "img":
      return el.getAttribute("alt") === "" ? "presentation" : "img";
    case "nav":
      return "navigation";
    case "main":
      return "main";
    case "header":
      return "banner";
    case "footer":
      return "contentinfo";
    case "aside":
      return "complementary";
    case "form":
      return "form";
    case "dialog":
      return "dialog";
    case "table":
      return "table";
    case "tr":
      return "row";
    case "td":
      return "cell";
    case "th":
      return "columnheader";
    case "thead":
    case "tbody":
      return "rowgroup";
    case "article":
      return "article";
    case "section":
      return "region";
    case "fieldset":
      return "group";
    case "hr":
      return "separator";
    case "progress":
      return "progressbar";
    default:
      return /^h[1-6]$/.test(tag) ? "heading" : null;
  }
}

const CONTROLS = ["input", "select", "textarea"];

/** The roles of a control built from another element, such as spidder.ui's
 * Switch, a `button` with role "switch": found by its label as a field is. */
const CONTROL_ROLES = ["checkbox", "combobox", "listbox", "radio", "searchbox", "slider", "spinbutton", "switch", "textbox"];

/** Whether `label=` finds it: a form field, a contenteditable, or an
 * element with a control's role. */
const labelled = (el) =>
  CONTROLS.includes(el.tagName.toLowerCase()) || el.isContentEditable || CONTROL_ROLES.includes(el.getAttribute("role"));

/** Whether it is ticked: a checkbox or radio button says, and a control with
 * a role such as "switch" says by `aria-checked` ("mixed" is not ticked). */
const ticked = (el) => (el instanceof HTMLInputElement ? el.checked : el.getAttribute("aria-checked") === "true");

/** Whether `check()` takes it: a checkbox or radio button, or an element
 * with the role of one, or of a switch. */
function tickable(el) {
  const type = (el.getAttribute("type") || "").toLowerCase();
  if (el.tagName.toLowerCase() === "input") return type === "checkbox" || type === "radio" ? type : null;
  const role = el.getAttribute("role");
  return ["checkbox", "radio", "switch"].includes(role) ? role : null;
}

/** What a form control's label says: `<label for>`, a label around it,
 * `aria-label` or `aria-labelledby`. */
function labelOf(el) {
  const labelledBy = el.getAttribute("aria-labelledby");
  if (labelledBy) {
    const parts = labelledBy.split(/\s+/).map((id) => el.ownerDocument.getElementById(id));
    return normal(parts.filter(Boolean).map(textOf).join(" "));
  }
  const label = el.getAttribute("aria-label");
  if (label) return normal(label);
  if (el.labels && el.labels.length > 0) return normal([...el.labels].map(labelText).join(" "));
  return "";
}

/** A label's own words: "Size" for `label("Size", select(...))`, without
 * the options of the select inside it. */
function labelText(label) {
  let text = "";
  const walk = (node) => {
    for (const child of node.childNodes) {
      if (child.nodeType === 3) text += child.data;
      else if (child.nodeType === 1 && !CONTROLS.includes(child.tagName.toLowerCase())) walk(child);
    }
  };
  walk(label);
  return normal(text);
}

/** An element's accessible name, as a screen reader would read it. */
function nameOf(el) {
  const label = labelOf(el);
  if (label) return label;
  const tag = el.tagName.toLowerCase();
  if (CONTROLS.includes(tag)) {
    const type = (el.getAttribute("type") || "").toLowerCase();
    if (tag === "input" && ["button", "submit", "reset"].includes(type)) return normal(el.value);
    return normal(el.getAttribute("placeholder") || el.getAttribute("title") || "");
  }
  if (tag === "img") return normal(el.getAttribute("alt") || el.getAttribute("title") || "");
  if (tag === "fieldset") {
    const legend = el.querySelector(":scope > legend");
    if (legend) return textOf(legend);
  }
  return textOf(el) || normal(el.getAttribute("title") || "");
}

/** `text="Milk"`, `role="button", name="Add"`, as Python wrote it. */
function described(options) {
  return Object.entries(options)
    .map(([key, value]) => `${key}=${rt.pyFormat(value, "", true)}`)
    .join(", ");
}

/** Every findable element in `scope` that matches every option given. */
function matching(scope, options, method) {
  for (const [key, value] of Object.entries(options)) {
    if (typeof value !== "string") {
      throw failure("TypeError", `${method}(${key}=...) takes a str, not ${typeOf(value)}`);
    }
  }
  let elements;
  if (options.css !== undefined) {
    try {
      elements = [...scope.querySelectorAll(options.css)];
    } catch {
      throw failure("ValueError", `${method}(css=${rt.pyFormat(options.css, "", true)}) is not a CSS selector`);
    }
  } else {
    elements = [...scope.querySelectorAll("*")];
  }
  let found = elements.filter((el) => findable(el));
  if (options.role !== undefined) found = found.filter((el) => roleOf(el) === options.role);
  if (options.name !== undefined) found = found.filter((el) => nameOf(el) === normal(options.name));
  if (options.label !== undefined) {
    const label = normal(options.label);
    found = found.filter((el) => labelled(el) && labelOf(el) === label);
  }
  if (options.text !== undefined) {
    const text = normal(options.text);
    found = found.filter((el) => textOf(el) === text || ownText(el) === text);
    // The innermost: a `span` saying "2", not every element around it.
    found = found.filter((el) => !found.some((other) => other !== el && el.contains(other)));
  }
  return found;
}

/** What the page shows, to say where something was not found. */
function shows(scope, options) {
  if (options.role !== undefined) {
    const same = [...scope.querySelectorAll("*")].filter((el) => visible(el) && roleOf(el) === options.role);
    if (same.length === 0) return `There is no element with role ${rt.pyFormat(options.role, "", true)}.`;
    const names = same.slice(0, 10).map((el) => rt.pyFormat(nameOf(el), "", true));
    return `Elements with role ${rt.pyFormat(options.role, "", true)}: ${names.join(", ")}${same.length > 10 ? ", ..." : ""}.`;
  }
  const quoted = (text) => rt.pyFormat(text.length > 60 ? text.slice(0, 59) + "…" : text, "", true);
  if (options.label !== undefined) {
    const fields = [...scope.querySelectorAll("*")].filter(
      (el) => visible(el) && labelled(el),
    );
    const labels = fields.map(labelOf).filter((label) => label !== "");
    if (labels.length > 0) {
      return `Fields with a label: ${labels.slice(0, 10).map(quoted).join(", ")}${labels.length > 10 ? ", ..." : ""}.`;
    }
    // A placeholder is gone once something is typed, and is not read out
    // as the field's name: say so, as it is the usual cause.
    const hint = fields.map((el) => el.getAttribute("placeholder")).find(Boolean);
    if (hint) {
      return `No field has a label. A placeholder, such as ${quoted(normal(hint))}, is not one: give the field aria_label=, or put it in a label().`;
    }
    if (fields.length > 0) return "No field has a label.";
  }
  // Each piece of text on its own, as the page sets it apart.
  const pieces = [];
  const walker = scope.ownerDocument.createTreeWalker(scope, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node && pieces.length <= 15; node = walker.nextNode()) {
    const piece = normal(node.data);
    if (piece !== "" && node.parentElement && visible(node.parentElement)) pieces.push(piece);
  }
  if (pieces.length === 0) return "The page is empty.";
  return `The page shows: ${pieces.slice(0, 15).map(quoted).join(", ")}${pieces.length > 15 ? ", ..." : ""}.`;
}

/** `screen.find(text="+")`: the one element, waiting up to a second for it. */
export async function find(target, options) {
  const scope = scopeOf(target, "find");
  await settle();
  let found = matching(scope, options, "find");
  if (found.length === 1) return foundOne(found[0]);
  const until = performance.now() + FIND_WAIT;
  startFinding();
  try {
    while (found.length !== 1 && performance.now() < until) {
      // The real clock: a find waits in real time, whatever `wait` does.
      await new Promise((resolve) => REAL.setTimeout(resolve, 10));
      await settle();
      found = matching(scope, options, "find");
    }
  } finally {
    stopFinding();
  }
  if (found.length === 1) return foundOne(found[0]);
  if (found.length === 0) {
    throw failure("LookupError", `find(${described(options)}) found nothing. ${shows(scope, options)}`);
  }
  throw failure(
    "LookupError",
    `find(${described(options)}) found ${found.length} elements: ${found.slice(0, 5).map(foundOne).map(repr).join(", ")}${found.length > 5 ? ", ..." : ""}. Say which, or use find_all()`,
  );
}

const foundOne = (el) => found(el);

/** `screen.find_all(role="listitem")`: every one there now, in page order. */
export async function findAll(target, options) {
  const scope = scopeOf(target, "find_all");
  await settle();
  return matching(scope, options, "find_all").map(foundOne);
}

/** `screen.has(text="Saved")`: whether one is there now. */
export async function has(target, options) {
  const scope = scopeOf(target, "has");
  await settle();
  return matching(scope, options, "has").length > 0;
}

// --- Reading ----------------------------------------------------------------

/** `el.text`, `el.value`, `screen.text`; a record's field otherwise. */
export function read(target, name) {
  if (target instanceof Screen) {
    if (name === "text") return textOf(target[ELEMENT]);
    // Where the app is: its path and query, as a link in it would write.
    if (name === "url") return location.pathname + location.search;
    // The tab's title, as page_title() set it.
    if (name === "title") return document.title;
    // What the app last copied, with clipboard().
    if (name === "copied") return COPIED;
    throw failure("AttributeError", `the screen has no attribute '${name}'. It has text, url, title and copied; find an element on it with find()`);
  }
  if (target instanceof FetchMock) {
    if (name === "requests") return [...target.requests];
    throw failure("AttributeError", `a mock_fetch() has no attribute '${name}'. It has requests, what the app sent`);
  }
  if (target instanceof FetchRequest) {
    if (FETCH_REQUEST.includes(name)) return target[name];
    throw failure("AttributeError", `a request has no attribute '${name}'. It has ${FETCH_REQUEST.join(", ")}`);
  }
  if (typeof target === "function" && target[RECORDED]) {
    if (name === "calls") return target[RECORDED].map((args) => [...args]);
    throw failure("AttributeError", `a calls() has no attribute '${name}'. It has calls, the arguments of each call`);
  }
  if (!(target instanceof Found)) return rt.pyAttr(target, name);
  const el = target[ELEMENT];
  switch (name) {
    case "text":
      return textOf(el);
    case "value":
      return "value" in el ? el.value : null;
    case "checked":
      return ticked(el) === true;
    case "disabled":
      return el.matches(":disabled") || el.getAttribute("aria-disabled") === "true";
    case "tag":
      return el.tagName.toLowerCase();
    case "classes":
      return [...el.classList];
    case "focused":
      return el.ownerDocument.activeElement === el;
    case "visible":
      return visible(el);
    case "paused":
    case "current_time":
    case "duration":
    case "volume":
    case "muted":
    case "playback_rate": {
      if (!(el instanceof HTMLMediaElement)) {
        throw failure("AttributeError", `only a video or an audio has '${name}', not ${repr(found(el))}`);
      }
      const value = el[MEDIA_VALUES[name] ?? name];
      // A length not known yet is None, as `on_loadedmetadata` gives it.
      return Number.isNaN(value) ? null : value;
    }
    default:
      throw failure(
        "AttributeError",
        `an element has no attribute '${name}'. It has text, value, checked, disabled, tag, classes, focused and visible; a video or an audio also has paused, current_time, duration, volume, muted and playback_rate; and attr("name") gives any other`,
      );
  }
}

/** `el.attr("href")`: the attribute as written, or `None`. */
export function attribute(target, name) {
  const el = elementOf(target, "attr");
  return el.getAttribute(String(name));
}

// --- Acting -----------------------------------------------------------------

function usable(el, action) {
  if (!el.isConnected) {
    throw failure("RuntimeError", `${action}(): ${repr(found(el))} is no longer on the page`);
  }
  if (el.matches(":disabled")) throw failure("RuntimeError", `${action}(): ${repr(found(el))} is disabled`);
}

/** `click(button)`: as a person clicks it. */
export async function click(target) {
  const el = elementOf(target, "click");
  await settle();
  usable(el, "click");
  if (typeof el.focus === "function") el.focus();
  el.click();
  await settle();
}

/** `scroll(box, 400)`: scroll an element that scrolls to `top` pixels down,
 * as a person would with the wheel or its scroll bar, so its `on_scroll`
 * hears it, once. Past the bottom, it stops there, as a browser does; a box
 * already there doesn't move, and hears nothing. */
export async function scroll(target, top) {
  const el = elementOf(target, "scroll");
  await settle();
  if (typeof top !== "number" || !Number.isFinite(top) || top < 0) {
    throw failure("ValueError", `scroll() takes how far down to scroll, in pixels, 0 or more, not ${rt.pyFormat(top, "", true)}`);
  }
  if (el.scrollHeight <= el.clientHeight) {
    throw failure(
      "ValueError",
      `scroll(): ${repr(found(el))} has nothing to scroll, as what it holds fits in it: scroll the element with a height and overflow-y: auto`,
    );
  }
  // A box that shows what spills out of it doesn't scroll: setting its
  // scrollTop does nothing, and the test would go on as if it had. A test's
  // page has no Tailwind, so `overflow-y-auto` in className sets nothing.
  const overflow = getComputedStyle(el).overflowY;
  if (overflow === "visible" || overflow === "clip") {
    throw failure(
      "ValueError",
      `scroll(): ${repr(found(el))} doesn't scroll, as its overflow-y is ${overflow}: give it overflow-y: auto in style=. A test's page has no Tailwind, so a class such as overflow-y-auto sets nothing there`,
    );
  }
  const before = el.scrollTop;
  el.scrollTop = top;
  // A box that didn't move hears nothing, as in a browser.
  if (el.scrollTop === before) {
    await settle();
    return;
  }
  // The browser sends its own scroll event for the move, in its next frame:
  // wait for that one. A page that isn't drawing frames sends none, so one is
  // sent by hand if none has come after two frames, or 200 ms (a real clock:
  // the page's timers are the test's).
  const heard = await new Promise((resolve) => {
    let done = false;
    const finish = (came) => {
      if (done) return;
      done = true;
      el.removeEventListener("scroll", onScroll);
      resolve(came);
    };
    const onScroll = () => finish(true);
    el.addEventListener("scroll", onScroll);
    requestAnimationFrame(() => requestAnimationFrame(() => finish(false)));
    const started = performance.now();
    (async () => {
      while (!done && performance.now() - started < 200) await nextTask();
      finish(false);
    })();
  });
  if (!heard) el.dispatchEvent(new Event("scroll"));
  await settle();
}

const TYPED = ["input", "textarea"];
const NOT_TYPED = ["checkbox", "radio", "file", "button", "submit", "reset", "image", "range", "color"];

/** `fill(box, "Milk")`: replace what is in a text box, as typing would. */
export async function fill(target, text) {
  const el = elementOf(target, "fill");
  await settle();
  usable(el, "fill");
  const tag = el.tagName.toLowerCase();
  const typed = (TYPED.includes(tag) && !NOT_TYPED.includes((el.getAttribute("type") || "").toLowerCase())) || el.isContentEditable;
  if (!typed) throw failure("TypeError", `fill() takes a text box, not ${repr(found(el))}`);
  if (el.readOnly) throw failure("RuntimeError", `fill(): ${repr(found(el))} is read-only`);
  const value = rt.str(text);
  el.focus();
  if (el.isContentEditable) el.textContent = value;
  else el.value = value;
  el.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: value }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

/** `choose(select, "Large")`: pick the option with this text, or value. */
export async function choose(target, option) {
  const el = elementOf(target, "choose");
  await settle();
  usable(el, "choose");
  if (el.tagName.toLowerCase() !== "select") throw failure("TypeError", `choose() takes a select, not ${repr(found(el))}`);
  const wanted = rt.str(option);
  const options = [...el.options];
  const picked = options.find((item) => textOf(item) === normal(wanted)) ?? options.find((item) => item.value === wanted);
  if (!picked) {
    const there = options.map((item) => rt.pyFormat(textOf(item), "", true)).join(", ");
    throw failure("LookupError", `choose(): ${repr(found(el))} has no option ${rt.pyFormat(wanted, "", true)}. It has ${there}`);
  }
  el.focus();
  el.value = picked.value;
  el.dispatchEvent(new Event("input", { bubbles: true }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

/** `check(box)`, `check(box, False)`: tick or untick, by clicking. */
export async function check(target, on = true) {
  const el = elementOf(target, "check");
  await settle();
  usable(el, "check");
  const type = tickable(el);
  if (type === null) {
    throw failure("TypeError", `check() takes a checkbox, a radio button or a switch, not ${repr(found(el))}`);
  }
  const wanted = rt.truthy(on);
  if (ticked(el) === wanted) return;
  if (type === "radio" && !wanted) throw failure("RuntimeError", "check(..., False): a radio button is unticked by ticking another");
  el.focus();
  el.click();
  await settle();
}

/** `press(box, "Enter")`: a key, as the browser names it. */
export async function press(target, key) {
  const el = elementOf(target, "press");
  await settle();
  usable(el, "press");
  const name = rt.str(key);
  if (typeof el.focus === "function") el.focus();
  const down = new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true });
  const allowed = el.dispatchEvent(down);
  // Enter in a text box sends its form, as the browser does for a real key.
  if (allowed && name === "Enter" && el.tagName.toLowerCase() === "input" && el.form) el.form.requestSubmit();
  el.dispatchEvent(new KeyboardEvent("keyup", { key: name, bubbles: true }));
  await settle();
}

/** `submit(form)`, or any element in it: send the form, as its button would. */
export async function submit(target) {
  const el = elementOf(target, "submit");
  await settle();
  const form = el.tagName.toLowerCase() === "form" ? el : el.closest("form");
  if (!form) throw failure("TypeError", `submit() takes a form, or an element in one, not ${repr(found(el))}`);
  form.requestSubmit();
  await settle();
}

/** `pick(field, "photo.png")`: files chosen in a file input, as a person
 * picks them. Each holds a line of text; its type comes from its name, or
 * `type=`. */
export async function pick(target, ...rest) {
  const options = rest.length && typeof rest[rest.length - 1] === "object" ? rest.pop() : {};
  const el = elementOf(target, "pick");
  await settle();
  usable(el, "pick");
  if (el.tagName.toLowerCase() !== "input" || el.type !== "file") {
    throw failure("TypeError", `pick() takes a file input, not ${repr(found(el))}`);
  }
  const names = rest.map((name) => rt.str(name));
  if (names.length > 1 && !el.multiple) {
    throw failure("RuntimeError", `pick(): ${repr(found(el))} takes one file; give it multiple=True for more`);
  }
  const transfer = new DataTransfer();
  for (const name of names) {
    transfer.items.add(new File([`${name}\n`], name, { type: options.type ?? typeOfFile(name) }));
  }
  el.files = transfer.files;
  el.dispatchEvent(new Event("input", { bubbles: true }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
  await settle();
}

const FILE_TYPES = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  svg: "image/svg+xml",
  pdf: "application/pdf",
  json: "application/json",
  csv: "text/csv",
  txt: "text/plain",
  html: "text/html",
  mp3: "audio/mpeg",
  mp4: "video/mp4",
  zip: "application/zip",
};

function typeOfFile(name) {
  const extension = name.includes(".") ? name.split(".").pop().toLowerCase() : "";
  return FILE_TYPES[extension] ?? "application/octet-stream";
}

// --- Standing in for the network -------------------------------------------

/** What `mock_fetch()` set up, newest last: the newest that matches answers. */
const MOCKS = [];

/** For `settle`: each step of an answer without `delay=` counts, and how
 * many such answers are still on their way, until their body is read. */
let ACTIVITY = 0;
let ANSWERING = 0;

/** The bodies the browser is reading now, an answer's or a picked file's. */
const READING = new Set();

/** `body`, a promise the browser gives for one, as `settle` waits for it. */
function reading(body) {
  READING.add(body);
  const done = () => {
    READING.delete(body);
    ACTIVITY++;
  };
  body.then(done, done);
  return body;
}

/** `todos = mock_fetch("/api/todos", json=[...])`: an answer, and what the
 * app sent. */
class FetchMock {
  constructor(method, url, answer) {
    this.method = method;
    this.url = url;
    this.answer = answer;
    this.requests = [];
  }
}

/** What a request carried, for a test to check: `todos.requests[0].json`. */
class FetchRequest {}
const FETCH_REQUEST = ["method", "url", "json", "text", "form", "files", "headers"];

/** Each status's words, for the error an app shows: "404 Not Found". */
const REASONS = {
  200: "OK", 201: "Created", 202: "Accepted", 204: "No Content", 301: "Moved Permanently", 302: "Found",
  304: "Not Modified", 400: "Bad Request", 401: "Unauthorized", 403: "Forbidden", 404: "Not Found",
  405: "Method Not Allowed", 409: "Conflict", 410: "Gone", 413: "Content Too Large", 422: "Unprocessable Content",
  429: "Too Many Requests", 500: "Internal Server Error", 502: "Bad Gateway", 503: "Service Unavailable",
  504: "Gateway Timeout",
};

/** `mock_fetch(url, json=..., text=..., status=200, method="GET", delay=0)`:
 * how the server answers `method` to `url`. `pieces=[...]` answers a part at
 * a time, `every=` seconds apart, and `cut_off=True` loses the connection
 * after the last (see `inPieces`). A URL without a query string
 * answers any query. Set it before what fetches: a request no mock answers
 * fails the test. */
export function mockFetch(url, options = {}) {
  if (typeof url !== "string" || url === "") throw failure("TypeError", `mock_fetch() takes the URL it answers, such as "/api/todos"`);
  if (["json", "text", "pieces"].filter((name) => name in options).length > 1) {
    throw failure("TypeError", "mock_fetch() answers json=, text= or pieces=: give one of them");
  }
  const status = options.status ?? 200;
  if (!Number.isInteger(status) || status < 200 || status > 599) {
    throw failure("ValueError", `mock_fetch(status=) is an HTTP status from 200 to 599, not ${rt.pyFormat(status, "", true)}`);
  }
  const delay = options.delay ?? 0;
  if (typeof delay !== "number" || delay < 0) throw failure("ValueError", "mock_fetch(delay=) is a number of seconds");
  const { pieces, every = 0 } = options;
  if (pieces === undefined) {
    if ("every" in options || "cut_off" in options) throw failure("TypeError", "mock_fetch(every=, cut_off=) say how pieces= come: give pieces= too");
  } else if (!Array.isArray(pieces)) {
    throw failure("TypeError", `mock_fetch(pieces=) is a list, each part of the answer in turn, not ${rt.pyFormat(pieces, "", true)}`);
  } else if (pieces.some((piece) => typeof piece === "string") && !pieces.every((piece) => typeof piece === "string")) {
    throw failure("TypeError", 'mock_fetch(pieces=) is all text, for stream="text", or all values, one JSON line each, for stream="jsonl"');
  }
  if (typeof every !== "number" || every < 0) throw failure("ValueError", "mock_fetch(every=) is a number of seconds");
  const method = rt.str(options.method ?? "GET").toUpperCase();
  const mock = new FetchMock(method, url, { status, delay, options });
  MOCKS.push(mock);
  return mock;
}

/** The mock that answers `method` to `url`: the newest that matches. */
function mockFor(method, url) {
  const asked = new URL(url, location.href);
  for (let i = MOCKS.length - 1; i >= 0; i--) {
    const mock = MOCKS[i];
    const answers = new URL(mock.url, location.href);
    if (
      mock.method === method &&
      answers.origin === asked.origin &&
      answers.pathname === asked.pathname &&
      (!mock.url.includes("?") || answers.search === asked.search)
    ) {
      return mock;
    }
  }
  return null;
}

/** A URL as a test would write it: the path, for one on this site. */
function shownUrl(url) {
  const address = new URL(url, location.href);
  return address.origin === location.origin ? address.pathname + address.search : address.href;
}

/** What the app sent, as a test reads it. */
function recorded(method, url, init) {
  const request = new FetchRequest();
  request.method = method;
  request.url = shownUrl(url);
  request.headers = { ...(init.headers ?? {}) };
  request.json = null;
  request.text = null;
  request.form = null;
  request.files = [];
  const body = init.body;
  if (typeof body === "string") {
    request.text = body;
    try {
      request.json = JSON.parse(body);
    } catch {
      // Not JSON: the text is what was sent.
    }
  } else if (body instanceof FormData) {
    request.form = {};
    for (const [key, value] of body) {
      const shown = value instanceof File ? value.name : value;
      if (value instanceof File) request.files.push(value.name);
      if (key in request.form) request.form[key] = [].concat(request.form[key], shown);
      else request.form[key] = shown;
    }
  } else if (body instanceof File) {
    request.files.push(body.name);
  }
  return request;
}

/** `fetch()` in a test: answered by a mock, never the network. */
async function mockedFetch(input, init = {}) {
  const url = typeof input === "string" ? input : String(input?.url ?? input);
  const method = (init.method ?? "GET").toUpperCase();
  const mock = mockFor(method, url);
  if (!mock) {
    const how = method === "GET" ? "" : `, method="${method}"`;
    const error = failure(
      "RuntimeError",
      `the app fetched ${method} ${shownUrl(url)}, which no mock_fetch() answers: add mock_fetch("${shownUrl(url)}"${how}, json=...) before it is fetched`,
    );
    REPORTED.push(error);
    throw error;
  }
  mock.requests.push(recorded(method, url, init));
  const { status, delay, options } = mock.answer;
  // Until the response is made, `settle` waits for it; then the
  // response counts itself (see CountedResponse).
  const waited = delay === 0;
  if (waited) {
    ACTIVITY++;
    ANSWERING++;
  }
  if (delay > 0) await new Promise((resolve) => schedule(resolve, delay * 1000, [], false, true));
  if (waited) ANSWERING--;
  if (init.signal?.aborted) throw new DOMException("Aborted", "AbortError");
  if (options.pieces) return inPieces(options, { status, statusText: REASONS[status] ?? "" }, url, init.signal);
  const json = "json" in options;
  const body = json ? JSON.stringify(options.json ?? null) : "text" in options ? rt.str(options.text) : null;
  const empty = [204, 205, 304].includes(status);
  const headers = body === null ? {} : { "content-type": json ? "application/json" : "text/plain; charset=utf-8" };
  const response = new CountedResponse(empty ? null : body, { status, statusText: REASONS[status] ?? "", headers }, url);
  // One the app stops reading part-way is no longer on its way.
  init.signal?.addEventListener("abort", () => response.arrived());
  return response;
}

/** The answer of `mock_fetch(pieces=)`: the first piece has come with it, and
 * each other comes `every=` seconds after the one before, on the test's
 * clock, as an answer with `delay=` does. It ends with the last, or is cut
 * off there. What it does goes on in microtasks, which `settle` lets run, so
 * a piece still to come is not waited for. */
function inPieces({ pieces, every = 0, cut_off: cutOff = false }, init, url, signal) {
  const text = pieces.every((piece) => typeof piece === "string");
  const type = text ? "text/plain; charset=utf-8" : "application/x-ndjson";
  const coming = text ? [...pieces] : pieces.map((piece) => `${JSON.stringify(piece ?? null)}\n`);
  const here = [];
  let wake = () => {};
  let timer = 0;
  const come = () => {
    do {
      if (coming.length > 0) here.push(coming.shift());
    } while (every === 0 && coming.length > 0);
    if (coming.length > 0) timer = schedule(come, every * 1000, [], false, true);
    ACTIVITY++;
    wake();
  };
  signal?.addEventListener("abort", () => {
    clear(timer);
    wake();
  });
  come();

  const next = async () => {
    for (;;) {
      if (signal?.aborted) throw new DOMException("Aborted", "AbortError");
      if (here.length > 0) return here.shift();
      if (coming.length === 0) {
        if (cutOff) throw new TypeError("network error");
        return null;
      }
      await new Promise((resolve) => (wake = resolve));
    }
  };
  const whole = async () => {
    let all = "";
    for (let piece = await next(); piece !== null; piece = await next()) all += piece;
    return all;
  };
  const read = async () => {
    const piece = await next();
    return piece === null ? { done: true, value: undefined } : { done: false, value: new TextEncoder().encode(piece) };
  };
  const response = new CountedResponse(null, { ...init, headers: { "content-type": type } }, url);
  const own = {
    body: { getReader: () => ({ read }) },
    text: whole,
    json: async () => JSON.parse(await whole()),
    blob: async () => new Blob([await whole()], { type }),
  };
  for (const [name, value] of Object.entries(own)) Object.defineProperty(response, name, { value });
  return response;
}

/** A response in a test's page: one with a body to read counts as on its
 * way, for `settle`, until it is read. The runtime makes one too, from an
 * upload's answer, so `Response` is this in the test's page. An error
 * status's body is read for the server's message, but one that is retried
 * is dropped unread, so it counts as arrived as it is made: reading it
 * takes a task, which `settle`'s quiet tasks wait out. */
const UNREAD = Symbol("unread");

class CountedResponse extends Response {
  constructor(body, init, url = "") {
    super(body, init);
    // Where it came from, which names a file from `download()`.
    if (url) Object.defineProperty(this, "url", { value: new URL(url, location.href).href });
    this[UNREAD] = this.ok && body !== null && body !== undefined;
    ACTIVITY++;
    if (this[UNREAD]) ANSWERING++;
  }
  json() {
    return this.counted(super.json());
  }
  text() {
    return this.counted(super.text());
  }
  blob() {
    return this.counted(super.blob());
  }
  /** `stream=` reads the body itself, a piece at a time. */
  get body() {
    const body = super.body;
    if (!body) return body;
    return {
      getReader: () => {
        const reader = body.getReader();
        return {
          read: () =>
            reading(reader.read()).then((piece) => {
              if (piece.done) this.arrived();
              return piece;
            }),
        };
      },
    };
  }
  counted(body) {
    return reading(body).finally(() => this.arrived());
  }
  arrived() {
    if (this[UNREAD]) {
      this[UNREAD] = false;
      ANSWERING--;
    }
  }
}

/** `XMLHttpRequest`, which an upload with progress uses, over the mocks:
 * the whole body goes at once. */
class MockedRequest {
  constructor() {
    this.upload = {};
    this.headers = {};
    this.status = 0;
    this.statusText = "";
    this.responseText = "";
    this.withCredentials = false;
    this.type = null;
    this.aborted = false;
  }
  open(method, url) {
    this.method = method;
    this.url = url;
  }
  setRequestHeader(name, value) {
    this.headers[name] = value;
  }
  getResponseHeader(name) {
    return name.toLowerCase() === "content-type" ? this.type : null;
  }
  abort() {
    this.aborted = true;
  }
  send(body) {
    mockedFetch(this.url, { method: this.method, headers: this.headers, body }).then(
      async (response) => {
        if (this.aborted) return;
        this.upload.onprogress?.({ lengthComputable: true, loaded: 1, total: 1 });
        this.status = response.status;
        this.statusText = response.statusText;
        this.type = response.headers.get("content-type");
        this.responseText = await response.text();
        this.onload?.();
      },
      () => {
        if (!this.aborted) this.onerror?.();
      },
    );
  }
}

// --- Callbacks and the clock -------------------------------------------------

const RECORDED = Symbol("recorded");

/** `on_save = calls()`: a callback to give a component, which records the
 * arguments of each call, so a test can check what the component passed:
 * `on_save.calls == [["Ada"]]`. */
export function calls() {
  const recorded = [];
  const callback = (...args) => {
    recorded.push(args);
    ACTIVITY++;
  };
  callback[RECORDED] = recorded;
  return callback;
}

/** The test page's clock, which `after` and `every` read through
 * `setTimeout` and `setInterval`. It keeps time with the real one, and
 * `wait(seconds)` moves it on at once: what was due by then runs, in
 * order, as if the time had passed. */
const REAL = {
  setTimeout: window.setTimeout.bind(window),
  clearTimeout: window.clearTimeout.bind(window),
};
const TIMERS = new Map();
let NEXT_TIMER = 1;
/** How far `wait()` has moved the clock past the real one, in ms. */
let SKIPPED = 0;
const now = () => performance.now() + SKIPPED;

/** How long the test has waited in all, in ms: in `wait`, and in a `find`
 * that didn't have its element at once. An answer with `delay=` comes when
 * the test has waited for it, and never while it works: on a busy machine
 * the delay may be over before the test has looked at the page once. */
let WAITED = 0;
/** When the `find` that is waiting began to, by the real clock. */
let FINDING = null;
const waited = () => WAITED + (FINDING === null ? 0 : performance.now() - FINDING);

/** In a `find` the answers come in real time, each when its delay is over. */
function startFinding() {
  FINDING = performance.now();
  armAnswers();
}

function stopFinding() {
  WAITED = waited();
  FINDING = null;
  armAnswers();
}

function armAnswers() {
  for (const [id, timer] of TIMERS) if (timer.after !== null) arm(id, timer);
}

/** Most timers one `wait()` runs: an `every(0, ...)` would never end. */
const MOST_FIRED = 10_000;

function schedule(fn, ms, args, repeats, answer = false) {
  const id = NEXT_TIMER++;
  const delay = Math.max(0, Number(ms) || 0);
  // Browsers run an interval at most every 4 ms, so a wait ends.
  // An answer's `after` is how long the test must have waited by then.
  const after = answer ? waited() + delay : null;
  const timer = { fn, args, every: repeats ? Math.max(delay, 4) : null, due: now() + delay, after, real: 0 };
  TIMERS.set(id, timer);
  arm(id, timer);
  return id;
}

/** The real timer that runs it when its time comes, if no `wait` does. An
 * answer has one only during a `find`. */
function arm(id, timer) {
  REAL.clearTimeout(timer.real);
  if (timer.after !== null && FINDING === null) return;
  timer.real = REAL.setTimeout(() => fireTimer(id), Math.max(0, timer.due - now()));
}

function fireTimer(id) {
  const timer = TIMERS.get(id);
  if (!timer) return;
  if (timer.every === null) {
    TIMERS.delete(id);
    REAL.clearTimeout(timer.real);
  } else {
    timer.due += timer.every;
    arm(id, timer);
  }
  if (typeof timer.fn === "function") timer.fn(...timer.args);
}

function clear(id) {
  const timer = TIMERS.get(id);
  if (!timer) return;
  REAL.clearTimeout(timer.real);
  TIMERS.delete(id);
}

/** `wait(3)`: three seconds pass on the page's clock, at once. Each timer
 * due by then runs in turn, and the page settles after each, so a toast
 * that goes after 3 seconds has gone, and `every(1, ...)` has run three
 * times. A `mock_fetch(delay=)` answer is one of those timers, so
 * `wait(2)` brings a two-second answer, and `wait(1)` never does. */
export async function wait(seconds) {
  if (typeof seconds !== "number" || !Number.isFinite(seconds) || seconds < 0) {
    throw failure("ValueError", `wait() takes a number of seconds, 0 or more, not ${rt.pyFormat(seconds, "", true)}`);
  }
  await settle();
  const from = now();
  const until = from + seconds * 1000;
  const before = WAITED;
  const enough = before + seconds * 1000;
  // Seconds added up, 0.2 + 0.08, are a hair off 0.28 at times.
  const comes = (timer) => (timer.after === null ? timer.due <= until : timer.after <= enough + 0.001);
  for (let fired = 0; ; fired++) {
    let next = null;
    for (const [id, timer] of TIMERS) {
      if (comes(timer) && (next === null || timer.due < TIMERS.get(next).due)) next = id;
    }
    if (next === null) break;
    if (fired === MOST_FIRED) {
      throw failure("RuntimeError", `wait(${rt.pyFormat(seconds, "", true)}) ran ${MOST_FIRED.toLocaleString("en")} timers and more were due: wait less, or run the every() less often`);
    }
    const { due, after } = TIMERS.get(next);
    SKIPPED += Math.max(0, due - now());
    WAITED = Math.max(WAITED, after ?? before + due - from);
    fireTimer(next);
    await settle();
  }
  SKIPPED += Math.max(0, until - now());
  WAITED = enough;
  // What is still to come, from the clock's new time.
  for (const [id, timer] of TIMERS) arm(id, timer);
}

// --- Media ------------------------------------------------------------------

// A video, an audio and an image do things by themselves: they load, play
// on, end, fail. In a test nothing happens by itself, so a test gives the
// same result each time: no file plays, and what the browser's own loading
// would report is not heard. The test says what happens, with `fire()`.
//
// Each video and audio has a stand-in for what it reports (`.paused`,
// `.current_time`, ...). The app's `paused=`, `current_time=`, `volume=` and
// `playback_rate=` set it as they would set a browser's, and it answers with
// the events a browser would send: `play()` sends `play`, a seek sends
// `seeking`, `timeupdate` and `seeked`.

/** What a video or an audio can say happened, for `fire()`. */
const MEDIA_EVENTS = [
  "loadstart", "progress", "suspend", "abort", "error", "emptied", "stalled", "loadedmetadata", "loadeddata",
  "canplay", "canplaythrough", "playing", "waiting", "seeking", "seeked", "ended", "durationchange",
  "timeupdate", "play", "pause", "ratechange", "resize", "volumechange",
];
const IMAGE_EVENTS = ["load", "error"];

/** What `fire()` can set on a video or an audio first: Python name, property. */
const MEDIA_VALUES = {
  current_time: "currentTime",
  duration: "duration",
  volume: "volume",
  muted: "muted",
  playback_rate: "playbackRate",
};
const IMAGE_VALUES = ["width", "height"];

/** Each video's and audio's stand-in. */
const PLAYING = new WeakMap();
function playing(el) {
  let now = PLAYING.get(el);
  if (!now) {
    now = { paused: true, ended: false, currentTime: 0, duration: NaN, volume: 1, muted: false, playbackRate: 1, defaultPlaybackRate: 1, error: null };
    PLAYING.set(el, now);
  }
  return now;
}

/** Each image's size, once `fire(img, "load", width=, height=)` gave it. */
const SIZES = new WeakMap();

/** Send events a browser would send, as it would: after the call. */
function later(el, ...types) {
  queueMicrotask(() => {
    for (const type of types) el.dispatchEvent(new Event(type));
  });
}

/** Set a property of the stand-in, and say so if it changed. */
function change(el, property, value, type) {
  const now = playing(el);
  if (Object.is(now[property], value)) return;
  now[property] = value;
  later(el, type);
}

function standInMedia() {
  const media = HTMLMediaElement.prototype;
  const own = (proto, name, get, set) => Object.defineProperty(proto, name, { configurable: true, get, set });
  for (const name of ["paused", "ended", "duration", "error"]) {
    own(media, name, function () {
      return playing(this)[name];
    });
  }
  own(
    media,
    "currentTime",
    function () {
      return playing(this).currentTime;
    },
    function (seconds) {
      const now = playing(this);
      const end = Number.isNaN(now.duration) ? Infinity : now.duration;
      now.currentTime = Math.min(end, Math.max(0, Number(seconds) || 0));
      now.ended = false;
      later(this, "seeking", "timeupdate", "seeked");
    },
  );
  own(
    media,
    "volume",
    function () {
      return playing(this).volume;
    },
    function (volume) {
      const value = Number(volume);
      // As a browser does: a volume outside 0 to 1 is an error.
      if (!(value >= 0 && value <= 1)) throw new DOMException(`The volume provided (${volume}) is outside the range [0, 1].`, "IndexSizeError");
      change(this, "volume", value, "volumechange");
    },
  );
  own(
    media,
    "muted",
    function () {
      return playing(this).muted;
    },
    function (muted) {
      change(this, "muted", Boolean(muted), "volumechange");
    },
  );
  for (const name of ["playbackRate", "defaultPlaybackRate"]) {
    own(
      media,
      name,
      function () {
        return playing(this)[name];
      },
      function (rate) {
        change(this, name, Number(rate), "ratechange");
      },
    );
  }
  media.play = function () {
    const now = playing(this);
    if (now.paused) {
      now.paused = false;
      now.ended = false;
      later(this, "play", "playing");
    }
    return Promise.resolve();
  };
  media.pause = function () {
    const now = playing(this);
    if (!now.paused) {
      now.paused = true;
      later(this, "pause");
    }
  };
  media.load = function () {
    PLAYING.delete(this);
  };
  const image = HTMLImageElement.prototype;
  own(image, "naturalWidth", function () {
    return SIZES.get(this)?.width ?? 0;
  });
  own(image, "naturalHeight", function () {
    return SIZES.get(this)?.height ?? 0;
  });
  // What the browser's own loading says is not heard: only `fire()` says
  // what happened. A listener on the document, capturing, hears it first. Not
  // on the window: a `load` never gets there from what is on the page.
  for (const type of new Set([...MEDIA_EVENTS, ...IMAGE_EVENTS])) {
    document.addEventListener(
      type,
      (event) => {
        const target = event.target;
        if (event.isTrusted && (target instanceof HTMLMediaElement || target instanceof HTMLImageElement || target instanceof HTMLSourceElement)) {
          event.stopImmediatePropagation();
        }
      },
      true,
    );
  }
}

/** `fire(video, "ended")`, `fire(video, "timeupdate", current_time=30)`,
 * `fire(img, "load", width=800, height=600)`: say that a video, an audio
 * or an image did something by itself, having first set what it reports. */
export async function fire(target, type, options = {}) {
  const el = elementOf(target, "fire");
  await settle();
  const tag = el.tagName.toLowerCase();
  const isMedia = tag === "video" || tag === "audio";
  if (!isMedia && tag !== "img") {
    throw failure("TypeError", `fire() takes a video, an audio or an img, not ${repr(found(el))}. click(), fill() and the others act on the rest, as a person would`);
  }
  if (typeof type !== "string") throw failure("TypeError", `fire() takes the event's name, such as "ended", not ${rt.pyFormat(type, "", true)}`);
  const what = isMedia ? `a ${tag}` : "an img";
  const events = isMedia ? MEDIA_EVENTS : IMAGE_EVENTS;
  if (!events.includes(type)) {
    const bare = type.startsWith("on_") ? type.slice(3) : null;
    const hint =
      bare !== null && events.includes(bare)
        ? `: the event is ${rt.pyFormat(bare, "", true)}, without on_`
        : isMedia
          ? `. It has events such as 'play', 'pause', 'ended', 'timeupdate', 'loadedmetadata' and 'error'`
          : `. It has 'load' and 'error'`;
    throw failure("ValueError", `fire(): ${what} has no event ${rt.pyFormat(type, "", true)}${hint}`);
  }
  const takes = isMedia ? Object.keys(MEDIA_VALUES) : IMAGE_VALUES;
  for (const [name, value] of Object.entries(options)) {
    if (!takes.includes(name)) {
      throw failure("TypeError", `fire(): ${what} has no ${name}=. It takes ${takes.map((each) => `${each}=`).join(", ")}`);
    }
    if (name === "muted") {
      if (typeof value !== "boolean") throw failure("TypeError", `fire(muted=) takes True or False, not ${rt.pyFormat(value, "", true)}`);
      continue;
    }
    // A video's length may be unknown (None) or a live stream's (inf).
    const unknown = name === "duration" && (value === null || value === Infinity);
    if (!unknown && (typeof value !== "number" || !Number.isFinite(value) || value < 0)) {
      throw failure("ValueError", `fire(${name}=) takes a number, 0 or more, not ${rt.pyFormat(value, "", true)}`);
    }
    if (name === "volume" && value > 1) throw failure("ValueError", `fire(volume=) takes a number from 0 to 1, not ${rt.pyFormat(value, "", true)}`);
  }
  if (isMedia) {
    const now = playing(el);
    for (const [name, value] of Object.entries(options)) now[MEDIA_VALUES[name]] = value === null ? NaN : value;
    const was = now.paused;
    if (type === "play" || type === "playing") {
      now.paused = false;
      now.ended = false;
    } else if (type === "pause") {
      now.paused = true;
    } else if (type === "ended") {
      // As a browser does at the end: it says where it is, then pauses there,
      // so `on_timeupdate` and `on_pause` hear it too.
      now.paused = true;
      now.ended = true;
      if (Number.isFinite(now.duration)) now.currentTime = now.duration;
      el.dispatchEvent(new Event("timeupdate"));
      if (!was) el.dispatchEvent(new Event("pause"));
    } else if (type === "error") {
      // The file wasn't found, or its format isn't supported.
      now.error = { code: 4, message: "" };
    }
  } else if (type === "load") {
    const size = SIZES.get(el) ?? { width: 0, height: 0 };
    SIZES.set(el, { width: options.width ?? size.width, height: options.height ?? size.height });
  } else {
    SIZES.delete(el);
  }
  el.dispatchEvent(new Event(type));
  await settle();
}

/** What the app under test last put on the clipboard, `screen.copied`. */
let COPIED = null;

/** In the test's page only: no request leaves it, the clock is the
 * test's, for `wait`, and media does only what `fire()` says. */
function standIn() {
  window.fetch = mockedFetch;
  window.XMLHttpRequest = MockedRequest;
  window.Response = CountedResponse;
  // `read_text()` reads a picked file this way.
  const { arrayBuffer } = Blob.prototype;
  Blob.prototype.arrayBuffer = function () {
    return reading(arrayBuffer.call(this));
  };
  // A test saves no files: `download()` clicks a link that is on no page.
  const click = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () {
    if (this.isConnected || !this.download) click.call(this);
  };
  // `clipboard()` leaves this machine's clipboard as it was.
  const writeText = async (text) => void (COPIED = text);
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  window.setTimeout = (fn, ms, ...args) => schedule(fn, ms, args, false);
  window.setInterval = (fn, ms, ...args) => schedule(fn, ms, args, true);
  window.clearTimeout = clear;
  window.clearInterval = clear;
  standInMedia();
}

/** `[item.text for item in items if ...]` where the item or the test
 * waits: one item at a time, in order, as Python runs it. */
export async function comprehension(items, test, item) {
  const out = [];
  for (const value of items) {
    if (test !== null && !(await test(value))) continue;
    out.push(await item(value));
  }
  return out;
}

// --- Running ----------------------------------------------------------------

/**
 * Run the test `name` from the compiled test file `module`. Gives whether it
 * passed, and if not the error's Python name, its message, and where in the
 * test file it was (a byte offset).
 */
export async function run(module, name) {
  AT = 0;
  REPORTED.length = 0;
  standIn();
  const started = performance.now();
  try {
    await module[name]();
    await settle();
    return { name, passed: true, ms: performance.now() - started };
  } catch (error) {
    return {
      name,
      passed: false,
      error: error instanceof Error ? error.name : "Exception",
      message: error instanceof Error ? error.message : String(error),
      at: error?.at ?? AT,
      ms: performance.now() - started,
    };
  }
}
