// Copies text for copy-to-clipboard/app.py. The clipboard answers later, and it can say no (the page
// isn't focused, or the browser allows it only in a click), so the answer goes to `report`, a spidder
// setter: the `tag` the app passed in, with `ok` added.
export function copyText(text, tag, report) {
  if (!navigator.clipboard) {
    report({ ...tag, ok: false });
    return;
  }
  navigator.clipboard.writeText(text).then(
    () => report({ ...tag, ok: true }),
    () => report({ ...tag, ok: false }),
  );
}
