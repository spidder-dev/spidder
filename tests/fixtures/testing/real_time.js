// testing.js, for tests/browser/testing.html: the browser reads an answer or a
// picked file in real time, whatever clock the page is on.
//
// Chrome reads them outside the page, and run-browser.sh fast-forwards its
// clock meanwhile: past the five seconds a test waits for a reading, which is
// then given up on. A request on its way holds that clock, so one goes with
// each reading, until it is done. `spidder test` itself runs in real time.

const ask = window.fetch.bind(window);

for (const kind of [Response, Blob]) {
  for (const read of ["text", "json", "blob", "arrayBuffer"]) {
    const real = kind.prototype[read];
    if (!real) continue;
    kind.prototype[read] = async function () {
      const held = new AbortController();
      ask("/api/echo?delay=10000", { signal: held.signal }).catch(() => {});
      try {
        return await real.call(this);
      } finally {
        held.abort();
      }
    };
  }
}

export * from "../../../dist/testing/testing.js";
