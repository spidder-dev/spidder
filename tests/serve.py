"""A local HTTP server for the browser tests (tests/run-browser.sh).

Serves the repository's files, so test pages load over http:// as an app
would, and a few endpoints the `fetch` tests need:

    /api/echo?value=X&delay=MS   {"value": "X"}, after MS milliseconds
    /api/count                   {"count": N}, N going up by one per request
    /api/status?code=404&delay=MS&say=TEXT&as=KIND
                                 that status, after MS milliseconds (any
                                 method). Its body is the status's reason
                                 phrase, as plain text, or TEXT: as plain text,
                                 or as={"detail": TEXT} (as=detail), FastAPI's
                                 validation list (as=list) or an HTML page
                                 (as=html)
    /api/text                    a plain-text body
    /api/todos                   a to-do list in memory: GET it, POST {"text"} to
                                 add, PATCH /api/todos/ID to change, DELETE
                                 /api/todos/ID (204), POST /api/todos/reset
    /api/inspect                 echoes what it received: method, body, headers
                                 (any method)
    /api/flaky?key=K&fail=N&code=503&after=S
                                 answers the first N requests for K with that
                                 status (and Retry-After: S, if given), then
                                 {"tries": T}, T counting every request for K
                                 (any method)
    /api/upload?delay=MS         the parts of a multipart body: each field's
                                 text, each file's name, type and size; or a
                                 raw body's type and size (any method)

Listens on 127.0.0.1 only, on a free port, which it prints first.
"""

import json
from http import HTTPStatus
import sys
from email.parser import BytesParser
from email.policy import HTTP
import threading
import time
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent.parent
count = 0
count_lock = threading.Lock()
tries = {}
FIRST_TODOS = [{"id": 1, "text": "milk", "done": False}, {"id": 2, "text": "eggs", "done": False}]
todos = [dict(todo) for todo in FIRST_TODOS]
next_id = 3


class Handler(SimpleHTTPRequestHandler):
    def do_GET(self):
        url = urlparse(self.path)
        query = {key: values[0] for key, values in parse_qs(url.query).items()}
        if url.path == "/api/echo":
            time.sleep(int(query.get("delay", "0")) / 1000)
            return self.send(200, "application/json", json.dumps({"value": query.get("value")}))
        if url.path == "/api/count":
            global count
            with count_lock:
                count += 1
                value = count
            return self.send(200, "application/json", json.dumps({"count": value}))
        if url.path == "/api/status":
            return self.status(query)
        if url.path == "/api/text":
            return self.send(200, "text/plain; charset=utf-8", "hello, text")
        if url.path == "/api/todos":
            with count_lock:
                return self.send(200, "application/json", json.dumps(todos))
        if url.path == "/api/inspect":
            return self.inspect()
        if url.path == "/api/flaky":
            return self.flaky(query)
        return super().do_GET()

    def flaky(self, query):
        """Fail the first `fail` requests for `key`, then answer."""
        self.body()
        key = query.get("key", "")
        with count_lock:
            tries[key] = tries.get(key, 0) + 1
            tried = tries[key]
        if tried <= int(query.get("fail", "0")):
            code = int(query.get("code", "503"))
            data = HTTPStatus(code).phrase.encode()
            self.send_response(code)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", str(len(data)))
            if "after" in query:
                self.send_header("Retry-After", query["after"])
            self.end_headers()
            self.wfile.write(data)
            return None
        return self.send(200, "application/json", json.dumps({"tries": tried}))

    # --- Requests that send data -------------------------------------------

    def body(self):
        length = int(self.headers.get("Content-Length") or 0)
        return self.rfile.read(length).decode(errors="replace") if length else ""

    def inspect(self):
        """Answer with what was received, for the tests to check."""
        body = self.body()
        return self.send(200, "application/json", json.dumps({
            "method": self.command,
            "body": body,
            "content_type": self.headers.get("Content-Type"),
            "authorization": self.headers.get("Authorization"),
            "x_test": self.headers.get("X-Test"),
        }))

    def upload(self, delay):
        """Answer with what a file upload sent, for the tests to check."""
        length = int(self.headers.get("Content-Length") or 0)
        raw = self.rfile.read(length) if length else b""
        kind = self.headers.get("Content-Type") or ""
        if kind.startswith("multipart/form-data"):
            message = BytesParser(policy=HTTP).parsebytes(b"Content-Type: " + kind.encode() + b"\r\n\r\n" + raw)
            parts = []
            for part in message.iter_parts():
                name = part.get_param("name", header="content-disposition")
                data = part.get_payload(decode=True) or b""
                if part.get_filename() is not None:
                    parts.append({"name": name, "file": part.get_filename(), "type": part.get_content_type(),
                                  "size": len(data), "text": data[:32].decode(errors="replace")})
                else:
                    parts.append({"name": name, "value": data.decode()})
            answer = {"kind": "multipart", "parts": parts}
        else:
            answer = {"kind": kind, "size": len(raw), "text": raw[:32].decode(errors="replace")}
        time.sleep(delay / 1000)
        return self.send(200, "application/json", json.dumps(answer))

    def sending(self):
        global next_id, todos
        url = urlparse(self.path)
        query = {key: values[0] for key, values in parse_qs(url.query).items()}
        if url.path == "/api/inspect":
            return self.inspect()
        if url.path == "/api/upload":
            return self.upload(int(query.get("delay", "0")))
        if url.path == "/api/status":
            self.body()
            time.sleep(int(query.get("delay", "0")) / 1000)
            return self.status(query)
        if url.path == "/api/flaky":
            return self.flaky(query)
        if url.path == "/api/echo":
            self.body()
            time.sleep(int(query.get("delay", "0")) / 1000)
            return self.send(200, "application/json", json.dumps({"value": query.get("value")}))
        if url.path == "/api/todos/reset" and self.command == "POST":
            with count_lock:
                todos = [dict(todo) for todo in FIRST_TODOS]
                next_id = 3
            return self.send(200, "application/json", json.dumps(todos))
        if url.path == "/api/todos" and self.command == "POST":
            data = json.loads(self.body() or "{}")
            time.sleep(int(query.get("delay", "0")) / 1000)
            with count_lock:
                todo = {"id": next_id, "text": data.get("text", ""), "done": False}
                next_id += 1
                todos.append(todo)
            return self.send(201, "application/json", json.dumps(todo))
        if url.path.startswith("/api/todos/"):
            todo_id = int(url.path.rsplit("/", 1)[1])
            data = json.loads(self.body() or "{}")
            with count_lock:
                found = [todo for todo in todos if todo["id"] == todo_id]
                if not found:
                    return self.send(404, "text/plain", "no such todo")
                if self.command == "DELETE":
                    todos = [todo for todo in todos if todo["id"] != todo_id]
                    self.send_response(204)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                found[0].update(data)
                return self.send(200, "application/json", json.dumps(found[0]))
        return self.send(404, "text/plain", "not found")

    do_POST = sending
    do_PUT = sending
    do_PATCH = sending
    do_DELETE = sending

    def status(self, query):
        """An error answer, the way servers write them (see /api/status above)."""
        code = int(query.get("code", "500"))
        say = query.get("say", HTTPStatus(code).phrase)
        kind = query.get("as", "text")
        if kind == "detail":
            return self.send(code, "application/json", json.dumps({"detail": say}))
        if kind == "list":
            problem = {"type": "value_error", "loc": ["body", "email"], "msg": say, "input": "ada"}
            return self.send(code, "application/json", json.dumps({"detail": [problem]}))
        if kind == "html":
            return self.send(code, "text/html", f"<html><body><h1>{say}</h1></body></html>")
        return self.send(code, "text/plain", say)

    def send(self, code, kind, body):
        data = body.encode()
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)

    def end_headers(self):
        # Every file fresh: the tests rebuild dist/ between runs.
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def log_message(self, *args):
        pass

    def handle(self):
        # A test that cancels a slow request on purpose closes the connection
        # before the answer is written; that is expected, not an error.
        try:
            super().handle()
        except (BrokenPipeError, ConnectionResetError):
            pass


if __name__ == "__main__":
    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=str(ROOT)))
    print(server.server_address[1], flush=True)
    sys.stdout.close()
    server.serve_forever()
