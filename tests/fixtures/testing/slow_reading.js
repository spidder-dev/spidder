// The tests of test_widgets.py again, in a browser that takes 300 ms to read
// an answer or a picked file. Firefox does, on a busy machine: it reads them
// on another thread.

const later = window.setTimeout.bind(window);

for (const kind of [Response, Blob]) {
  for (const read of ["text", "json", "blob", "arrayBuffer"]) {
    const real = kind.prototype[read];
    if (!real) continue;
    kind.prototype[read] = async function () {
      await new Promise((resolve) => later(resolve, 300));
      return real.call(this);
    };
  }
}

export * from "../../../dist/testing/test_widgets.js";
