// The tests of test_widgets.py again, in a browser that takes 300 ms to read
// an answer or a picked file. Firefox does, on a busy machine: it reads them
// on another thread.
//
// The reading itself goes with a request to the test server. While one is on
// its way, a fast-forwarded Chrome (run-browser.sh) doesn't skip ahead: it
// would skip `spidder test`'s five seconds, and the file is still being read.

const later = window.setTimeout.bind(window);
const ask = window.fetch.bind(window);

for (const kind of [Response, Blob]) {
  for (const read of ["text", "json", "blob", "arrayBuffer"]) {
    const real = kind.prototype[read];
    if (!real) continue;
    kind.prototype[read] = async function () {
      await new Promise((resolve) => later(resolve, 300));
      const [body] = await Promise.all([real.call(this), ask("/api/echo?delay=50")]);
      return body;
    };
  }
}

export * from "../../../dist/testing/test_widgets.js";
