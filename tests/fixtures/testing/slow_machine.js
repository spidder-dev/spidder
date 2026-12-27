// The tests of test_widgets.py again, on a machine so busy that each turn of
// the page takes 250 ms. A timer, not a loop that watches the clock: the
// clock of a fast-forwarded Chrome (run-browser.sh) stands still in a loop.

const later = window.setTimeout.bind(window);
const { postMessage } = MessagePort.prototype;
MessagePort.prototype.postMessage = function (...args) {
  later(() => postMessage.apply(this, args), 250);
};

export * from "../../../dist/testing/test_widgets.js";
