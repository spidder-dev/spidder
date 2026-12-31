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
    /api/file?said=HEADER&delay=MS
                                 a CSV that starts with a byte-order mark and
                                 holds the Authorization header it was sent,
                                 with Content-Disposition: HEADER, if given
    /api/flaky?key=K&fail=N&code=503&after=S
                                 answers the first N requests for K with that
                                 status (and Retry-After: S, if given), then
                                 {"tries": T}, T counting every request for K
                                 (any method)
    /api/stream?key=K            a plain-text answer (any method) whose pieces a
                                 test sends when it is ready, so that nothing
                                 depends on a clock: POST /api/stream/send?key=K
                                 sends its body, a list of byte values, then
                                 POST /api/stream/end?key=K ends it, or
                                 /api/stream/drop?key=K closes the connection
                                 with the answer unfinished. Each POST answers
                                 when it is done; /api/stream/gone?key=K, when
                                 the page has closed the connection itself
    /api/upload?delay=MS         the parts of a multipart body: each field's
                                 text, each file's name, type and size; or a
                                 raw body's type and size (any method)
    /api/tone.wav                one second of silence, for the media tests
    /api/image.png               a 3 by 2 picture, for an image's size

Listens on 127.0.0.1 only, on a free port, which it prints first.
"""

import json
import queue
import select
from http import HTTPStatus
import sys
from email.parser import BytesParser
from email.policy import HTTP
import struct
import threading
import time
import zlib
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent.parent
count = 0
count_lock = threading.Lock()
tries = {}
streams = {}
FIRST_TODOS = [{"id": 1, "text": "milk", "done": False}, {"id": 2, "text": "eggs", "done": False}]
todos = [dict(todo) for todo in FIRST_TODOS]
next_id = 3


def tone():
    """One second of silence as a WAV file: 8000 samples a second, 8 bits, one channel."""
    samples = bytes([128]) * 8000
    header = b"RIFF" + struct.pack("<I", 36 + len(samples)) + b"WAVEfmt "
    header += struct.pack("<IHHIIHH", 16, 1, 1, 8000, 8000, 1, 8) + b"data" + struct.pack("<I", len(samples))
    return header + samples


def picture():
    """A 3 by 2 PNG, grey."""
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\x00" + b"\x80" * 3 for _ in range(2))
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", 3, 2, 8, 0, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(rows))
        + chunk(b"IEND", b"")
    )


def stream_of(key):
    """The steps a test sends the stream `key`, and what has been done of them."""
    with count_lock:
        return streams.setdefault(key, (queue.Queue(), queue.Queue()))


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
        if url.path.startswith("/api/stream"):
            return self.stream(url.path, query)
        if url.path == "/api/file" or url.path.startswith("/files/"):
            time.sleep(int(query.get("delay", "0")) / 1000)
            data = f"\ufeffname,sent\nAda,{self.headers.get('Authorization')}\n".encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/csv; charset=utf-8")
            if "said" in query:
                self.send_header("Content-Disposition", query["said"])
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return None
        if url.path == "/api/tone.wav":
            return self.send_bytes("audio/wav", tone())
        if url.path == "/api/image.png":
            return self.send_bytes("image/png", picture())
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

    def stream(self, path, query):
        """An answer in pieces, each sent when the test says so."""
        steps, done = stream_of(query.get("key", ""))
        step = path.removeprefix("/api/stream").strip("/")
        body = self.body()
        if step:
            steps.put((step, bytes(json.loads(body or "[]"))))
            return self.send(200, "text/plain", done.get(timeout=20))
        # Chunked, as uvicorn sends one: the browser can tell an answer that
        # ended from one that was cut short.
        self.protocol_version = "HTTP/1.1"
        self.close_connection = True
        self.send_response(200)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Transfer-Encoding", "chunked")
        self.send_header("Connection", "close")
        self.end_headers()
        while True:
            step, data = steps.get(timeout=20)
            if step == "send":
                self.wfile.write(b"%x\r\n%s\r\n" % (len(data), data))
                done.put("sent")
                continue
            if step == "end":
                self.wfile.write(b"0\r\n\r\n")
            if step == "gone":
                # Readable, with nothing to read: the page closed it.
                closed = select.select([self.connection], [], [], 10)[0] and not self.connection.recv(1)
                done.put("closed" if closed else "still open")
            else:
                done.put(step)
            return None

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
        if url.path.startswith("/api/stream"):
            return self.stream(url.path, query)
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

    def send_bytes(self, kind, data):
        """Send a file made here, in parts if asked: a browser seeks in a video or an audio only
        when its server can send part of it (`Range: bytes=START-END`)."""
        asked = self.headers.get("Range", "")
        size = len(data)
        if asked.startswith("bytes="):
            start, _, end = asked[len("bytes="):].partition("-")
            start, end = int(start or 0), min(int(end) if end else size - 1, size - 1)
            self.send_response(206)
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
            data = data[start : end + 1]
        else:
            self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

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
