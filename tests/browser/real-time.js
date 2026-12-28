// For a page that waits on a file the browser loads by itself, such as an audio's.
//
// run-browser.sh fast-forwards Chrome's timers, and a loading video or audio doesn't hold that
// clock back: on a busy machine the page's whole time can run out before its file has loaded. A
// request that waits on the server does hold it, so these waits are made of those, and take real
// time in every browser.

/** Wait `ms` of real time. */
export const pause = (ms) => fetch(`/api/echo?value=waited&delay=${ms}`);

/** Wait for `promise`, for 20 seconds of real time or a little more. Then throw, naming what never came. */
export async function inRealTime(promise, what) {
  let done = false;
  const settled = () => (done = true);
  promise.then(settled, settled);
  // Many short requests, not one long one: loading needs timers of its own, which run in between.
  for (let i = 0; i < 400 && !done; i++) await pause(50);
  if (!done) throw new Error(`waited 20 seconds for ${what}`);
  return promise;
}
