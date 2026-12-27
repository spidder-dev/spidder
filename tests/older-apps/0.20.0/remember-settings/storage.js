// Reads and writes JSON in the browser's local storage, for remember-settings/app.py.
// Every call fails quietly: storage can be full, switched off or blocked (some
// private windows), and the app then carries on with what it has in memory.

export function loadJson(key) {
  try {
    const raw = localStorage.getItem(key);
    return raw === null ? null : JSON.parse(raw);
  } catch {
    return null;
  }
}

export function saveJson(key, value) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}

export function forget(key) {
  try {
    localStorage.removeItem(key);
  } catch {
    // Nothing to forget.
  }
}
