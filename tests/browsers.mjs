// The browsers the tests open, through Playwright: today's, or older ones
// with OLDER=1 in the environment. Each Playwright brings its own three, so
// tests/older-browsers pins an older Playwright. What works in both works in
// the versions between them, the previous one among those.
//
//     npm ci --prefix tests/older-browsers
//     npx --prefix tests/older-browsers playwright install firefox
//     OLDER=1 ./tests/run-browser.sh firefox
//
// When Safari has a new major version, or about twice a year, pin a newer
// Playwright in tests/older-browsers: one whose WebKit is the Safari before.

import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const today = new URL("./", import.meta.url);
const older = new URL("./older-browsers/", import.meta.url);
const ENGINES = { chrome: "chromium", firefox: "firefox", webkit: "webkit" };

export const names = Object.keys(ENGINES);

/** The version of `engine` that the Playwright in `folder` brings, as [159, 0]. */
function version(folder, engine) {
  const list = new URL("node_modules/playwright-core/browsers.json", folder);
  const { browserVersion } = JSON.parse(readFileSync(list, "utf8")).browsers.find(({ name }) => name === engine);
  return browserVersion.split(".").map(Number);
}

/** Open `chrome`, `firefox` or `webkit`. */
export async function open(name) {
  const engine = ENGINES[name];
  if (!engine) throw new Error(`there is no browser called ${name}: use ${names.join(", ")}`);
  if (process.env.OLDER) {
    const [now, then] = [version(today, engine), version(older, engine)];
    if (then[0] >= now[0]) {
      throw new Error(`OLDER=1 brings ${name} ${then.join(".")}, which is no older than today's ${now.join(".")}: pin an older Playwright in tests/older-browsers`);
    }
    const browser = await createRequire(older)("playwright")[engine].launch();
    console.log(`${name} ${browser.version()}; today's is ${now.join(".")}`);
    return browser;
  }
  const options = {};
  if (name === "chrome") {
    // The Chrome that is installed, or the one named.
    options.channel = process.env.BREAKPOINTS_CHROME_PATH ? undefined : "chrome";
    options.executablePath = process.env.BREAKPOINTS_CHROME_PATH;
  }
  return createRequire(today)("playwright")[engine].launch(options);
}
