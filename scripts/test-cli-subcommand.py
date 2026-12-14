"""Exercise generation from the root of a freshly scaffolded CLI."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def snapshot():
    return {
        path: hashlib.sha256(path.read_bytes()).digest()
        for path in Path(".").rglob("*")
        if path.is_file()
    }


def run(args):
    return subprocess.check_output(args, text=True).strip()


def check(binary, template):
    generate = [binary, "generate", "--subcommand", "daily-report"]
    before = snapshot()
    plan = json.loads(run([*generate, "--dry-run", "--json"]))
    assert snapshot() == before
    registry = Path(plan["edit"][0])
    comment = "# owner edit" if template == "python-cli" else "// owner edit"
    with registry.open("a", encoding="utf-8") as output:
        output.write("\n" + comment + "\n")
    actual = json.loads(run([*generate, "--json"]))
    assert actual["create"] == plan["create"] and actual["edit"] == plan["edit"]
    assert comment in registry.read_text()
    after = snapshot()
    assert subprocess.run(generate, capture_output=True).returncode != 0
    assert snapshot() == after

    if template == "rust-cli":
        cli, args = ["cargo", "run", "--offline", "--quiet", "--"], ["Ada"]
    elif template == "go-cli":
        cli, args = ["go", "run", "."], ["-name", "Ada"]
    else:
        cli, args = [sys.executable, "main.py"], ["Ada"]
    assert "daily-report" in run([*cli, "--help"])
    assert run(cli) == "Hello, world!"
    assert run([*cli, *args]) == "Hello, Ada!"
    assert run([*cli, "greet", *args]) == "Hello, Ada!"
    assert run([*cli, "daily-report", *args]) == "Hello, Ada!"


if __name__ == "__main__":
    check(*sys.argv[1:])
