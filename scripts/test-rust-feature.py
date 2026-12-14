"""Run a compiled Axum or Actix Web starter and check its public HTTP routes."""
import json
import os
from pathlib import Path
import socket
import subprocess

import time
from urllib.error import HTTPError, URLError
from urllib.request import urlopen


def check() -> None:
    metadata = subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"])
    target = Path(json.loads(metadata)["target_directory"])
    binary = target / "debug" / ("sample-project.exe" if os.name == "nt" else "sample-project")
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    address = f"127.0.0.1:{port}"
    server = subprocess.Popen([str(binary)], env={**os.environ, "LISTEN_ADDR": address})

    def get(path):
        with urlopen(f"http://{address}{path}", timeout=3) as response:
            return response.read()

    try:
        for _ in range(100):
            if server.poll() is not None:
                raise RuntimeError("generated server exited during startup")
            try:
                assert get("/health") == b"ok"
                break
            except URLError:
                time.sleep(0.1)
        else:
            raise RuntimeError("generated server did not become ready")
        assert get("/slug/Fresh%20App") == b"fresh-app"
        assert json.loads(get("/api/v1/example/preview?title=Example"))["slug"] == "example"
        path = "/api/v1/daily-report/preview"
        assert json.loads(get(path + "?title=Weekly+Summary")) == {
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
