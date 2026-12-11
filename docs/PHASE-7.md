# Phase 7 — Sending Data

**Status:** complete · **Repo:** `spidder-dev/spidder` (private) · **Branch:** `phase-7`

This document continues [PHASE-6.md](PHASE-6.md), for the same reader: a
co-founder who knows Python well and has not written Rust.

If you read only three sections, read **§2 (the result)**, **§4 (what can go
wrong, handled)** and **§9 (what this does not prove)**.

## 1. What Phase 7 set out to do

Phase 6 let an app **read** from a server. Real apps also **write**: submit a
form, save a setting, delete an item. Phase 7 adds:

1. **Sending data**: `post`, `put`, `patch` and `delete`.
2. **Headers and credentials**, for APIs that need a sign-in token or
   cookies.
3. **A way to use your own backend in development**, where the browser's
   cross-origin rules otherwise get in the way.

## 2. The result

```python
@component
def Todos():
    todos, loading, error, reload = fetch("/api/todos")
    text, set_text = state("")
    create, creating, create_error = post("/api/todos", then=reload)

    return form(
        on_submit=lambda: create({"text": text}),
        children=[
            input(value=text, on_input=lambda t: set_text(t)),
            button("Add", type="submit", disabled=creating),
            ul([TodoRow(t, key=t["id"], on_changed=reload) for t in todos]) if todos else None,
        ],
    )


@component
def TodoRow(todo: dict, on_changed: Callable[[], None]):
    remove, removing, remove_error = delete(f"/api/todos/{todo['id']}", then=on_changed)
    return li(todo["text"], button("x", disabled=removing, on_click=remove))
```

A to-do list that adds and deletes on a real server, with the list
refreshing after each change and the buttons disabled while a request is out.

| | Before | Now |
|---|---|---|
| Rust tests | 155 | **161** |
| Browser checks (both builds) | 413 | **465** |
| Deliberately injected bugs the tests catch | 10 of 10 | **11 of 11** new ones (§8) |

## 3. What you write

`post`, `put`, `patch` and `delete` each give a **function that sends**, and
the values that follow it, the same shape as `fetch`:

| Name | Is |
|---|---|
| `create` (the function) | call it to send, with an optional body: `create({"text": text})` |
| `creating` | `True` while a request is out |
| `create_error` | a message when it fails, e.g. `"500 Internal Server Error"` |
| a fourth name (optional) | the server's answer, e.g. the created item |

| Keyword | Does |
|---|---|
| `then=` | runs after the request succeeds: `reload`, a callback prop, or a lambda that receives the answer |
| `headers=` | a dict of headers to send |
| `credentials=` | `"omit"`, `"same-origin"` or `"include"` (cookies to another origin) |

`fetch` takes `headers=` and `credentials=` too.

**Bodies:** a dict or a list is sent as JSON, with `Content-Type:
application/json`; a string is sent as text. Calling with no body sends none,
as `delete` usually does.

**The URL is read when the function is called.** That is why a list row can
declare its own `delete(f"/api/todos/{todo['id']}")`: each row's function
deletes that row's item.

## 4. What can go wrong, handled

| Problem | What spidder does |
|---|---|
| **Double submit.** Someone double-clicks "Save" and two items are created. | While a request is out, further calls are ignored. `creating` is True meanwhile, to disable the button. |
| **The list is stale after a change.** | `then=reload` fetches the list again once the server has accepted the change. |
| **Failure.** The server rejects the request. | `error` holds the message; `then=` does not run, so nothing pretends it worked. |
| **Leaving mid-save.** The component closes while its request is out. | The request is cancelled, and nothing is written afterwards. |
| **An empty answer.** `DELETE` usually answers `204 No Content`. | An empty answer is `None`, not an error. |
| **A sign-in token changes.** | A `fetch` header that reads the token fetches again with the new one. |

## 5. Your own backend, in development

A Python developer's API runs in FastAPI, Django or Flask, on its own port.
The page `spidder dev` serves is on port 8000, so `fetch("/api/todos")` asks
the dev server, which has no such route. Calling the backend's port directly
is blocked by the browser's cross-origin rules unless the backend is set up
to allow it.

The usual answer, as in Vite or Create React App, is a **proxy**:

```sh
spidder dev --api http://127.0.0.1:5000
```

Every request under `/api/` is forwarded to the backend, with its method,
headers and body, and the backend's answer comes back unchanged. The app
calls `/api/...` and never needs to know where the backend is. To make it the
project's default:

```toml
[tool.spidder]
entry = "app.py"
api = "http://127.0.0.1:5000"
```

If the backend is not running, the request fails with a clear message: "spidder
dev could not reach the API at … Is the backend running?"

In production, serve the built `dist/` and the API from the same origin, or
allow the site's origin in the backend.

## 6. `spidder explain` knows about it

Values a request sets are labelled **set by a request**. A `fetch` header that
reads state shows as a wire, `token → the headers todos fetches with`, so it
is visible what makes it fetch again.

## 7. Problems found along the way

- **A name collision broke `fetch`.** The new helper that builds a request
  was called `request`, but inside the existing fetch code a variable called
  `request` (the counter that decides which answer is newest) hid it, so
  every fetch threw before sending anything. The Phase 6 fetch tests caught
  it straight away: ten checks failed. The helper is now `requestInit`.
- **The less useful error won again.** `fetch(url, then=None)` was reported
  as "`then=` takes a function", when the real mistake is that `fetch` takes
  no `then=` at all. Keywords that do not apply are now rejected before their
  values are checked.

## 8. How we know it works

- `tests/browser/sending.html` (26 checks per build) runs a to-do
  list against `tests/serve.py`, which now keeps an in-memory list and can
  echo back exactly what it received. It checks: nothing sent until a
  function is called; JSON and text bodies; a double submit sending once;
  `then=` refreshing the list and receiving the answer; `patch` and `delete`
  from a row, to that row's URL; an empty `204` answer; headers and
  credentials; failure leaving `then=` unrun; a new token fetching again; and
  cancelling on unmount.
- `tests/dev_server.rs` checks the proxy against a stand-in backend that
  answers with what it received: method, path, query string, headers and body
  all arrive, the backend's status comes back, and an unreachable backend is
  reported.
- Compiler tests cover the generated code and every new error message.

Bugs introduced on purpose:

| Bug introduced on purpose | Caught by |
|---|---|
| A double submit sends twice | sending page |
| `then=` never runs | sending page |
| `then=` runs even when the request fails | sending page |
| A dict body is not sent as JSON | sending page |
| A text body is sent as JSON | sending page |
| `headers=` are not sent | sending page |
| `credentials=` are ignored | sending page |
| A new header value does not fetch again | sending page |
| Leaving the page does not cancel a send | sending page |
| The proxy drops the request body | dev-server test |
| The proxy drops the query string | dev-server test |

A twelfth, "an empty 204 answer is an error", changed nothing when
introduced, and that was correct: the check it removed was **redundant**,
because an empty answer is already turned into `None` one line later. The
redundant line was deleted.

**One unexplained failure.** During the injected-bug run, the Phase 6
fetching page failed once, in the release build, for a bug that does not
touch `fetch`. It did not happen again in 27 runs of that page (6 in each
build on their own, then 3 runs of the whole suite), so it is recorded here
as a possible rare timing flake, not explained away.

## 9. What this does not prove

**No retries or offline queue.** A failed request stays failed; the user
tries again.

**No optimistic updates built in.** The list changes after the server
answers (via `then=reload`), not before. A `then=` lambda can update local
state from the answer instead of reloading, but nothing undoes a change that
was shown early and then failed.

**No file uploads.** Bodies are JSON or text; form data and files are not
supported.

**The proxy is for development.** It speaks plain HTTP to a backend on your
machine and forwards one path prefix, `/api/`.

The earlier gaps still stand: only components cross files, the dev server
needs a connection for Tailwind, and no speed comparison against React has
been run.

## 10. Next

| # | Milestone | Why |
|---|---|---|
| 1 | Release 0.3.0 | Puts sending data in developers' hands. |
| 2 | More of the library: dialog, menu, table | The components people look for next. |
| 3 | Importing constants and helpers | Real apps share more than components. |
| 4 | File uploads and form data | Profile pictures, attachments. |

## 11. Quick reference

```python
create, creating, error = post(url, then=reload)
create, creating, error, created = post(url)          # with the answer
remove, removing, error = delete(f"/api/todos/{todo['id']}", then=on_changed)
edit, editing, error = put(url, headers={"Authorization": f"Bearer {token}"})
data, loading, error = fetch(url, headers={...}, credentials="include")
```

```sh
spidder dev --api http://127.0.0.1:5000       # forward /api/ to your backend
```

New terms in this phase:

| Term | Plain English |
|---|---|
| **POST, PUT, PATCH, DELETE** | Ways to send a change to a server: create, replace, update part of, remove. |
| **Headers** | Extra information sent with a request, such as a sign-in token. |
| **Credentials** | Cookies, which browsers send to another origin only when asked. |
| **Cross-origin** | A page talking to a server on a different address or port, which browsers restrict. |
| **Proxy** | A server in the middle that forwards requests, here from the dev server to your backend. |
