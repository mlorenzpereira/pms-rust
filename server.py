#!/usr/bin/env python3
"""SNSoft Rust Playground: offline Rust practice server. Usage: python3 server.py [port]"""
import json, os, sys
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

ROOT = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(ROOT, "tools"))
from runner import run_tests, load_problems  # noqa: E402

PUBLIC = ("id", "slug", "title", "track", "difficulty", "concepts", "description", "notes", "hints", "starter", "tests")


class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass

    def send(self, code, body, ctype="application/json"):
        data = body if isinstance(body, bytes) else body.encode()
        self.send_response(code)
        self.send_header("Content-Type", ctype + "; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)

    def problem(self, pid):
        for p in load_problems():
            if p["id"] == pid:
                return p
        return None

    def do_GET(self):
        path = self.path.split("?")[0]
        if path in ("/", "/index.html"):
            return self.send(200, open(os.path.join(ROOT, "docs", "index.html"), "rb").read(), "text/html")
        if path == "/problems.json":
            return self.send(200, open(os.path.join(ROOT, "docs", "problems.json"), "rb").read())
        if path == "/api/problems":
            items = [{k: p[k] for k in PUBLIC} for p in load_problems()]
            return self.send(200, json.dumps(items))
        if path.startswith("/api/solution/"):
            p = self.problem(int(path.rsplit("/", 1)[1]))
            if not p:
                return self.send(404, '{"error":"not found"}')
            return self.send(200, json.dumps({"solution": p["solution"]}))
        self.send(404, '{"error":"not found"}')

    def do_POST(self):
        if self.path != "/api/run":
            return self.send(404, '{"error":"not found"}')
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        p = self.problem(int(body.get("id", 0)))
        if not p:
            return self.send(404, '{"error":"not found"}')
        result = run_tests(body.get("code", ""), p["tests"], sandbox="web", track=p["track"])
        self.send(200, json.dumps(result))


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8787
    print("SNSoft Rust Playground on http://127.0.0.1:%d" % port, flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
