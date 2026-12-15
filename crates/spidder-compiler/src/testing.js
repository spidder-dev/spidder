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

/** Let effects run, then raise what the app reported meanwhile. */
async function settle() {
  await nextTask();
  if (REPORTED.length > 0) {
    const error = REPORTED.shift();
    REPORTED.length = 0;
    if (error.at === undefined) error.at = AT;
    throw error;
  }
}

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
export async function render(build) {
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

/** Whether someone could see it: not hidden, not in a closed dialog. */
function visible(el) {
  return typeof el.checkVisibility === "function" ? el.checkVisibility({ visibilityProperty: true }) : true;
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

/** Every visible element in `scope` that matches every option given. */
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
  let found = elements.filter((el) => visible(el));
  if (options.role !== undefined) found = found.filter((el) => roleOf(el) === options.role);
  if (options.name !== undefined) found = found.filter((el) => nameOf(el) === normal(options.name));
  if (options.label !== undefined) {
    const label = normal(options.label);
    found = found.filter((el) => (CONTROLS.includes(el.tagName.toLowerCase()) || el.isContentEditable) && labelOf(el) === label);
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
  const text = textOf(scope);
  if (text === "") return "The page is empty.";
  return `The page shows: ${rt.pyFormat(text.length > 200 ? text.slice(0, 199) + "…" : text, "", true)}`;
}

/** `screen.find(text="+")`: the one element, waiting up to a second for it. */
export async function find(target, options) {
  const scope = scopeOf(target, "find");
  await settle();
  const until = performance.now() + FIND_WAIT;
  for (;;) {
    const found = matching(scope, options, "find");
    if (found.length === 1) return foundOne(found[0]);
    if (performance.now() >= until) {
      if (found.length === 0) {
        throw failure("LookupError", `find(${described(options)}) found nothing. ${shows(scope, options)}`);
      }
      throw failure(
        "LookupError",
        `find(${described(options)}) found ${found.length} elements: ${found.slice(0, 5).map(foundOne).map(repr).join(", ")}${found.length > 5 ? ", ..." : ""}. Say which, or use find_all()`,
      );
    }
    await new Promise((resolve) => setTimeout(resolve, 10));
    await settle();
  }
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
    throw failure("AttributeError", `the screen has no attribute '${name}'. It has text; find an element on it with find()`);
  }
  if (!(target instanceof Found)) return rt.pyAttr(target, name);
  const el = target[ELEMENT];
  switch (name) {
    case "text":
      return textOf(el);
    case "value":
      return "value" in el ? el.value : null;
    case "checked":
      return el.checked === true;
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
    default:
      throw failure(
        "AttributeError",
        `an element has no attribute '${name}'. It has text, value, checked, disabled, tag, classes, focused and visible, and attr("name") for any other`,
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
  const type = (el.getAttribute("type") || "").toLowerCase();
  if (el.tagName.toLowerCase() !== "input" || (type !== "checkbox" && type !== "radio")) {
    throw failure("TypeError", `check() takes a checkbox or radio button, not ${repr(found(el))}`);
  }
  const wanted = rt.truthy(on);
  if (el.checked === wanted) return;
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
