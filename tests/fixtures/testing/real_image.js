// What a test file compiles to, written by hand: it lets real time pass,
// which a test can't, so that the browser loads an image during the test.
// The names say what the page of a test must do: hear neither.

// The browser's own clock, before `run` puts the test's in its place.
const later = window.setTimeout.bind(window);
const sleep = (ms) => new Promise((resolve) => later(resolve, ms));

/** Show an image until the browser is done with it. Gives what it said. */
async function show(src) {
  const heard = [];
  const image = document.createElement("img");
  for (const type of ["load", "error"]) image.addEventListener(type, () => heard.push(type));
  document.body.append(image);
  image.src = src;
  while (!image.complete) await sleep(5);
  // Done, and time for the event that follows.
  await sleep(50);
  return heard;
}

function nothing(heard) {
  if (heard.length > 0) throw new Error(`the app heard ${heard.join(", ")}`);
}

export async function test_an_image_that_really_loads_is_not_heard() {
  nothing(await show("data:image/gif;base64,R0lGODlhAQABAAAAACwAAAAAAQABAAA="));
}

export async function test_an_image_that_really_fails_is_not_heard() {
  nothing(await show("data:image/gif;base64,AAAA"));
}
