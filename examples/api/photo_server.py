"""The server examples/uploads.py sends to: it reads the photos and says
what it received. Nothing is written to disk.

    python3 examples/api/photo_server.py      # then, in another terminal:
    spidder dev examples/uploads.py --api http://127.0.0.1:5000

Standard library only. A real app would use its framework's own parsing,
such as Flask's request.files or FastAPI's UploadFile.
"""

import json
from email.parser import BytesParser
from email.policy import HTTP
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = 5000


class Photos(BaseHTTPRequestHandler):
    def do_POST(self):
        if self.path != "/api/photos":
            return self.answer(404, {"error": "not found"})
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        # multipart/form-data parses as a MIME message with one part per field.
        head = f"Content-Type: {self.headers.get('Content-Type', '')}\r\n\r\n".encode()
        form = BytesParser(policy=HTTP).parsebytes(head + body)
        if not form.is_multipart():
            return self.answer(400, {"error": "expected a form"})
        album, saved = "", []
        for part in form.iter_parts():
            name = part.get_param("name", header="content-disposition")
            data = part.get_payload(decode=True) or b""
            if part.get_filename():
                saved.append({"name": part.get_filename(), "type": part.get_content_type(), "size": len(data)})
            elif name == "album":
                album = data.decode(errors="replace")
        print(f"{album}: {', '.join(photo['name'] for photo in saved)}")
        self.answer(200, {"album": album, "saved": saved})

    def answer(self, status, value):
        data = json.dumps(value).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


if __name__ == "__main__":
    print(f"Receiving photos on http://127.0.0.1:{PORT}/api/photos")
    ThreadingHTTPServer(("127.0.0.1", PORT), Photos).serve_forever()
