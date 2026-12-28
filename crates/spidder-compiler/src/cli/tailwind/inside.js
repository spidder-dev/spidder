// Runs Tailwind's in-browser compiler (vendor/tailwindcss-browser.js) with no
// browser, for inside.rs. That file reads `<style type="text/tailwindcss">`
// and every element's classes from the page, and writes the CSS into a
// `<style>` it adds. This is a page with just those: one style holding
// `input`, one element with every class name in `names`. The CSS ends up in
// `result.css`, and what went wrong, if anything did, in `result.error`.
//
// Every name it takes from outside has to be here or in the engine: where one
// is missing, it leaves the class out and doesn't say so. Two are missing on
// purpose, `console` and `Intl`: it only uses them to explain a mistake in a
// plugin, an `@utility` or an `@apply`, and spidder's stylesheet has none.
(names, input) => {
  const result = { css: "", error: "" };
  const page = {
    // It copies one object with this, of nothing but lists and objects.
    structuredClone: (value) => JSON.parse(JSON.stringify(value)),
    document: {
      documentElement: {},
      head: { append() {} },
      createElement: () => ({
        set textContent(css) {
          result.css = css;
        },
      }),
      querySelectorAll: (selector) => (selector === "[class]" ? [{ classList: names }] : [{ textContent: input }]),
    },
    // Nothing on this page changes, so there is nothing to observe.
    MutationObserver: class {
      observe() {}
    },
    // It times its steps here, and reports an error here too.
    performance: {
      mark(name, options) {
        if (name === "(error)") result.error = options.detail.error;
      },
      measure() {},
    },
  };
  for (const [name, value] of Object.entries(page)) Object.defineProperty(globalThis, name, { value });
  return result;
};
