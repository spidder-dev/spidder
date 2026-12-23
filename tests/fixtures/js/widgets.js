// JavaScript that tests/fixtures/scripted.py calls through @js. Every call
// is recorded in `globalThis.__widgets`, for tests/browser/scripted.html.
import { bars } from "./draw.js";

export const log = (globalThis.__widgets = { runs: 0, cleanups: 0, clicks: [], mounted: 0, notes: [] });

export function drawBars(element, values) {
  log.runs++;
  element.textContent = bars(values);
  return () => {
    log.cleanups++;
    element.textContent = "";
  };
}

export default function shout(text) {
  return text.toUpperCase() + "!";
}

export function recordClick(count) {
  log.clicks.push(count);
}

export function started() {
  log.mounted++;
}

// Answers later, the way a browser API or a library does.
export function later(report) {
  setTimeout(() => report("from JavaScript"), 0);
}

export function note(text) {
  log.notes.push(text);
}

// A class, as many libraries export one (Chart.js's `Chart`): calling it
// from Python makes one with `new`.
export class Tally {
  constructor(count) {
    this.count = count;
  }

  describe() {
    return `tally of ${this.count}`;
  }
}

export function describe(tally) {
  return tally.describe();
}
