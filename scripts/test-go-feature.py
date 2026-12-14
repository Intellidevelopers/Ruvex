"""Run a compiled Gin, Echo or Fiber starter and check its public HTTP routes."""
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
from urllib.error import HTTPError, URLError
from urllib.request import urlopen


def check() -> None:
    with tempfile.TemporaryDirectory() as directory:
        binary = Path(directory) / ("server.exe" if os.name == "nt" else "server")
        subprocess.run(["go", "build", "-o", str(binary), "."], check=True)
        with socket.socket() as reservation:
            reservation.bind(("127.0.0.1", 0))
            port = reservation.getsockname()[1]
        address = f"127.0.0.1:{port}"
        server = subprocess.Popen([str(binary)], env={**os.environ, "LISTEN_ADDR": address})

        def get(path):
            with urlopen(f"http://{address}{path}", timeout=3) as response:
                return json.load(response)

        try:
            for _ in range(100):
                if server.poll() is not None:
                    raise RuntimeError("generated server exited during startup")
                try:
                    assert get("/health") == {"status": "ok"}
                    break
                except URLError:
                    time.sleep(0.1)
            else:
                raise RuntimeError("generated server did not become ready")
            assert get("/slug?title=Fresh+App") == {"slug": "fresh-app"}
            path = "/api/v1/daily-report/preview"
            assert get(path + "?title=Weekly+Summary") == {
                "title": "Weekly Summary",
                "slug": "weekly-summary",
            }
            for query in ("", "?title=%20", "?title=---", "?title=" + "a" * 121):
                try:
                    get(path + query)
                except HTTPError as error:
                    assert error.code == 400
                    error.close()
                else:
                    raise AssertionError("invalid title was accepted")
        finally:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()


if __name__ == "__main__":
    check()
