"""Verify the generator in a fresh sample-project before its native build and tests."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def snapshot():
    return {
        p: hashlib.sha256(p.read_bytes()).digest()
        for p in Path(".").rglob("*")
        if p.is_file() and not {"node_modules", "target", ".git"}.intersection(p.parts)
    }


def check(binary, template):
    kind = {"rust-library": "module", "go-service": "service", "tauri-app": "command"}[template]
    command = [binary, "generate", "--" + kind, "daily-report", "--json"]
    before = snapshot()
    plan = json.loads(subprocess.check_output(command + ["--dry-run"]))
    assert snapshot() == before
    registry = Path(plan["edit"][0])
    with registry.open("a", encoding="utf-8") as out:
        out.write("\n// application-owned comment\n")
    result = json.loads(subprocess.check_output(command))
    assert result["create"] == plan["create"] and result["edit"] == plan["edit"]
    assert "// application-owned comment" in registry.read_text()
    after = snapshot()
    assert subprocess.run(command, capture_output=True).returncode != 0
    assert after == snapshot()

    if template == "rust-library":
        Path("tests").mkdir(exist_ok=True)
        Path("tests/public_api.rs").write_text(
            '#[test]\nfn consumer_can_import_generated_module() {\n'
            '    assert_eq!(sample_project::modules::daily_report::greet(" Ada "), "Hello, Ada!");\n'
            '}\n'
        )
    elif template == "go-service":
        Path("generated_service_test.go").write_text('''package main

import (
    "encoding/json"
    "net/http"
    "net/http/httptest"
    "testing"
)

func TestGeneratedService(t *testing.T) {
    server := httptest.NewServer(routes())
    defer server.Close()
    response, err := server.Client().Get(server.URL + "/api/v1/daily-report")
    if err != nil {
        t.Fatal(err)
    }
    defer response.Body.Close()
    var body map[string]string
    if err := json.NewDecoder(response.Body).Decode(&body); err != nil {
        t.Fatal(err)
    }
    if response.StatusCode != http.StatusOK || body["service"] != "daily-report" {
        t.Fatalf("unexpected service response: %v %v", response.StatusCode, body)
    }
}
''')
    # Tauri commands include an IPC round trip in their native Rust tests.


if __name__ == "__main__":
    check(*sys.argv[1:])
