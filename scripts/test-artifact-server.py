# Test-only HTTPS artifact fixture. All keys and archives are generated in its isolated working directory.
import http.server
import pathlib
import ssl
from urllib.parse import urlsplit

root = pathlib.Path.cwd()
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), http.server.BaseHTTPRequestHandler)

class ArtifactHandler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path = urlsplit(self.path).path
        if path == "/sample.zip":
            target = root / "sample.zip"
        elif path.startswith("/fixture.git/"):
            repository = root / "fixture.git"
            target = (repository / path.removeprefix("/fixture.git/")).resolve()
            if not target.is_relative_to(repository):
                self.send_error(404)
                return
        else:
            self.send_error(404)
            return
        if not target.is_file():
            self.send_error(404)
            return
        archive = target.read_bytes()
        self.send_response(200)
        self.send_header("Content-Length", str(len(archive)))
        self.end_headers()
        self.wfile.write(archive)

context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(root / "server.pem", root / "server.key")
server.RequestHandlerClass = ArtifactHandler
server.socket = context.wrap_socket(server.socket, server_side=True)
(root / "port").write_text(str(server.server_port))
server.serve_forever()
