"""Exercise a generated Python starter and its daily-report feature over loopback HTTP."""
import json
import socket
import subprocess
import sys
import time
from urllib.error import HTTPError, URLError
from urllib.request import urlopen


def check(template: str) -> None:
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]

    commands = {
        "django-app": ["manage.py", "runserver", f"127.0.0.1:{port}", "--noreload"],
        "fastapi-api": ["-m", "uvicorn", "app:app", "--host", "127.0.0.1", "--port", str(port)],
        "flask-api": ["-m", "flask", "--app", "app", "run", "--host", "127.0.0.1", "--no-reload", "--port", str(port)],
    }

    def get(path):
        with urlopen(f"http://127.0.0.1:{port}" + path, timeout=3) as response:
            return json.load(response)

    server = subprocess.Popen([sys.executable, *commands[template]])
    try:
        for _ in range(100):
            if server.poll() is not None:
                raise RuntimeError("generated server exited before startup")
            try:
                assert get("/health") == {"status": "ok"}
                break
            except URLError:
                time.sleep(0.1)
        else:
            raise RuntimeError("generated server did not become ready")
        assert get("/quote?hours=2&rate=15") == {"amount": "30.00"}
        path = "/api/v1/daily-report/preview"
        assert get(path + "?title=Weekly+Summary") == {"title": "Weekly Summary", "slug": "weekly-summary"}
        for query in ("", "?title=%20", "?title=" + "x" * 121):
            try:
                get(path + query)
            except HTTPError as error:
                assert error.code == (422 if template == "fastapi-api" else 400)
                error.close()
            else:
                raise AssertionError("invalid input was accepted")
    finally:
        server.terminate()
        try:
            server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()


if __name__ == "__main__":
    check(sys.argv[1])
