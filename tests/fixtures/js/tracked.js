// JavaScript that tests/fixtures/leaks.py hands an element through use=.
// It listens on window, as a chart or a resize observer would, and its
// clean-up stops listening. `globalThis.__tracked.live` counts the elements
// still being tracked: 0 once every one has been removed.
export const tracked = (globalThis.__tracked = { live: 0 });

export function track(element, label) {
  const onResize = () => {
    element.dataset.width = String(innerWidth);
  };
  addEventListener("resize", onResize);
  element.dataset.label = label;
  tracked.live++;
  return () => {
    removeEventListener("resize", onResize);
    tracked.live--;
  };
}
