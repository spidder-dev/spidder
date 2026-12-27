// The tests of test_widgets.py again, on a machine so busy that each turn of
// the page takes 250 ms.

const { postMessage } = MessagePort.prototype;
MessagePort.prototype.postMessage = function (...args) {
  const until = performance.now() + 250;
  while (performance.now() < until);
  postMessage.apply(this, args);
};

export * from "../../../dist/testing/test_widgets.js";
