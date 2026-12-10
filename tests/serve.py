"""A local HTTP server for the browser tests (tests/run-browser.sh).

Serves the repository's files, so test pages load over http:// as an app
would, and a few endpoints the `fetch` tests need:

    /api/echo?value=X&delay=MS   {"value": "X"}, after MS milliseconds
    /api/count                   {"count": N}, N going up by one per request
    /api/status?code=404         that status, with a short text body
    /api/text                    a plain-text body

Listens on 127.0.0.1 only, on a free port, which it prints first.
"""

import json
import sys
import threading
import time
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent.parent
count = 0
count_lock = threading.Lock()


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
            code = int(query.get("code", "500"))
            return self.send(code, "text/plain", f"status {code}")
        if url.path == "/api/text":
            return self.send(200, "text/plain; charset=utf-8", "hello, text")
        return super().do_GET()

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


if __name__ == "__main__":
    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=str(ROOT)))
    print(server.server_address[1], flush=True)
    sys.stdout.close()
    server.serve_forever()
