"""Read-only HTTPS companion. Run locally alongside the loopback gateway."""
import argparse
import http.client
import ipaddress
import json
import secrets
import ssl
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

WEB = Path(__file__).with_name("web")
TYPES = {"index.html": "text/html", "app.js": "text/javascript", "sw.js": "text/javascript",
         "manifest.webmanifest": "application/manifest+json", "app.css": "text/css",
         "logo-mark-192.png": "image/png", "logo-mark-512.png": "image/png"}


def local(address):
    ip = ipaddress.IPv4Address(address)
    if not any(ip in ipaddress.ip_network(net) for net in
               ("127.0.0.1/32", "10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16")):
        raise ValueError("use a private IPv4 address")
    return str(ip)


class Pairing:
    def __init__(self):
        self.lock = threading.Lock()
        self.token = secrets.token_urlsafe(32)
        self.deadline = time.monotonic() + 120
        self.session = None

    def exchange(self, token):
        with self.lock:
            if self.token and time.monotonic() < self.deadline and secrets.compare_digest(
                    token, self.token.encode()):
                self.token = None
                self.session = secrets.token_urlsafe(32)
                self.deadline = time.monotonic() + 86400
                return self.session

    def valid(self, cookie, revoke=False):
        with self.lock:
            if self.session and time.monotonic() < self.deadline and secrets.compare_digest(
                    cookie.encode(), ("__Host-kestrel=" + self.session).encode()):
                if revoke:
                    self.session = None
                return True
            return False


def snapshot(port):
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=3)
    try:
        conn.request("GET", "/kestrel/status")
        response = conn.getresponse()
        if response.status != 200:
            raise ValueError()
        status = json.loads(response.read(2097152))
        url = status["current_upstream"]
        return json.dumps({"host": urlsplit(url).hostname if url else None,
                           "uptime": int(status["uptime_s"]),
                           "failovers": int(status["failover_count"])}).encode()
    finally:
        conn.close()


class Handler(BaseHTTPRequestHandler):
    timeout = 5

    def log_message(self, *args):
        pass

    def reply(self, code, data=b"", kind="application/json", session=None):
        self.send_response(code)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Security-Policy", "default-src 'self'; frame-ancestors 'none'; base-uri 'none'")
        self.send_header("X-Content-Type-Options", "nosniff")
        if session:
            self.send_header("Set-Cookie", f"__Host-kestrel={session}; Path=/; Max-Age=86400; Secure; HttpOnly; SameSite=Strict")
        self.end_headers()
        self.wfile.write(data)

    def do_POST(self):
        if self.headers.get("Origin") != self.server.origin:
            return self.reply(403)
        if self.path == "/pair" and self.headers.get("Content-Length") == "43":
            session = self.server.pair.exchange(self.rfile.read(43))
            if session:
                return self.reply(204, session=session)
        if self.path == "/revoke" and self.server.pair.valid(self.headers.get("Cookie", ""), True):
            return self.reply(204)
        self.reply(403)

    def do_GET(self):
        name = self.path[1:] or "index.html"
        if name in TYPES:
            return self.reply(200, (WEB / name).read_bytes(), TYPES[name])
        if self.path != "/status" or not self.server.pair.valid(self.headers.get("Cookie", "")):
            return self.reply(403)
        try:
            data = snapshot(self.server.gateway)
        except (OSError, http.client.HTTPException, ValueError, TypeError, KeyError):
            return self.reply(503)
        self.reply(200, data)


if __name__ == "__main__":
    import qrcode
    parser = argparse.ArgumentParser()
    parser.add_argument("--bind", type=local, default="127.0.0.1")
    parser.add_argument("--port", type=int, default=9443)
    parser.add_argument("--gateway", type=int, default=8787)
    parser.add_argument("--cert", required=True)
    parser.add_argument("--key", required=True)
    args = parser.parse_args()
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(args.cert, args.key)
    with ThreadingHTTPServer((args.bind, args.port), Handler) as server:
        server.socket = ctx.wrap_socket(server.socket, server_side=True, do_handshake_on_connect=False)
        server.socket.settimeout(5)
        server.gateway = args.gateway
        server.origin = f"https://{args.bind}:{server.server_port}"
        server.pair = Pairing()
        qr = qrcode.QRCode()
        qr.add_data(server.origin + "/#" + server.pair.token)
        print(server.origin, "• scan within 120 seconds • Ctrl+C revokes access")
        qr.print_ascii(invert=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
