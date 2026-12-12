use assert_cmd::Command;
use std::fs;

#[test]
fn built_in_templates_pass_full_render_validation() {
    let home = tempfile::tempdir().unwrap();
    let templates = std::path::Path::new(env!("RUVEX_BUILTIN_DIR"));
    for template in fs::read_dir(templates).unwrap() {
        let path = template.unwrap().path();
        if path.is_dir() {
            command(home.path())
                .args(["template", "validate", "--render", "--offline"])
                .arg(&path)
                .assert()
                .success();
        }
    }
}

fn command(home: &std::path::Path) -> Command {
    let mut command = Command::cargo_bin("ruvex").unwrap();
    command.env("RUVEX_HOME", home);
    command
}

#[test]
fn no_arguments_in_noninteractive_mode_reports_usage() {
    let home = tempfile::tempdir().unwrap();
    let output = command(home.path()).output().unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout).unwrap().contains("Usage:"));
    assert!(!home.path().join("config.toml").exists());
}

#[test]
fn embedded_generation_is_offline_and_does_not_overwrite() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let destination = root.path().join("generated");
    let run = || {
        command(&home)
            .args([
                "create",
                "rust-cli",
                "example",
                "--no-interactive",
                "--offline",
                "--json",
                "--output",
            ])
            .arg(&destination)
            .output()
            .unwrap()
    };
    let output = run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["directory"].as_str().is_some());
    assert!(fs::read_to_string(destination.join("Cargo.toml"))
        .unwrap()
        .contains("example"));
    fs::write(destination.join("marker"), "preserve").unwrap();
    assert!(!run().status.success());
    assert_eq!(
        fs::read_to_string(destination.join("marker")).unwrap(),
        "preserve"
    );
}

#[test]
fn every_embedded_template_generates_without_network() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let listing = command(&home)
        .args(["list", "--json", "--offline"])
        .output()
        .unwrap();
    assert!(listing.status.success());
    let templates: Vec<serde_json::Value> = serde_json::from_slice(&listing.stdout).unwrap();
    assert_eq!(templates.len(), 20);
    for template in templates {
        let id = template["id"].as_str().unwrap();
        let destination = root.path().join(id);
        let output = command(&home)
            .args([
                "create",
                id,
                "sample-project",
                "--no-interactive",
                "--offline",
                "--output",
            ])
            .arg(&destination)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{id}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(destination.join("README.md").is_file(), "{id}");
    }
}

#[test]
fn offline_publishing_stops_before_reading_credentials_or_network() {
    let root = tempfile::tempdir().unwrap();
    let request = root.path().join("publication.json");
    fs::write(&request, "{}").unwrap();
    let output = command(root.path())
        .args(["registry", "publish", "missing", "--offline", "--file"])
        .arg(request)
        .env_remove("RUVEX_REGISTRY_TOKEN")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("offline"));
}

#[test]
fn public_registry_commands_respect_offline_mode() {
    let root = tempfile::tempdir().unwrap();
    for args in [
        vec!["registry", "info", "default", "rust-cli", "--offline"],
        vec!["registry", "versions", "default", "rust-cli", "--offline"],
        vec!["registry", "categories", "default", "--offline"],
    ] {
        let output = command(root.path()).args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("offline"));
    }
}

#[test]
fn variable_alias_overrides_environment_and_default() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let template = root.path().join("template");
    fs::create_dir(&template).unwrap();
    fs::write(template.join("ruvex.toml"), "manifest_version = 1\n[template]\nid = 'custom'\nname = 'Custom'\ndescription = 'A custom template'\nversion = '1.0.0'\nlanguage = 'test'\n[[variables]]\nname = 'greeting'\ntype = 'string'\ndefault = 'default'\n").unwrap();
    fs::write(template.join("output.txt"), "{{ greeting }}").unwrap();
    let registration = command(&home)
        .args(["template", "add"])
        .arg(&template)
        .output()
        .unwrap();
    assert!(
        registration.status.success(),
        "{}",
        String::from_utf8_lossy(&registration.stderr)
    );
    let destination = root.path().join("project");
    let result = command(&home)
        .args([
            "create",
            "custom",
            "project",
            "--no-interactive",
            "--variable",
            "greeting=cli",
            "--output",
        ])
        .arg(&destination)
        .env("RUVEX_VAR_GREETING", "environment")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(destination.join("output.txt")).unwrap(),
        "cli"
    );
}

#[test]
fn force_keeps_a_backup_and_reports_it_as_json() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let destination = root.path().join("project");
    fs::create_dir(&destination).unwrap();
    fs::write(destination.join("original.txt"), "keep me").unwrap();
    let output = command(&home)
        .args([
            "create",
            "rust-cli",
            "project",
            "--force",
            "--offline",
            "--no-interactive",
            "--json",
            "--output",
        ])
        .arg(&destination)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let backup = std::path::Path::new(json["backup"].as_str().unwrap());
    assert_eq!(
        fs::read_to_string(backup.join("original.txt")).unwrap(),
        "keep me"
    );
    assert!(destination.join("Cargo.toml").is_file());
}

#[test]
fn registry_login_rejects_offline_without_reading_password() {
    let home = tempfile::tempdir().unwrap();
    let output = command(home.path())
        .args([
            "registry",
            "login",
            "test",
            "person",
            "--offline",
            "--no-interactive",
        ])
        .env_remove("RUVEX_REGISTRY_PASSWORD")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("offline"));
}

#[test]
fn update_never_downloads_in_offline_mode() {
    let root = tempfile::tempdir().unwrap();
    let artifact = root.path().join("release.zip");
    let output = command(root.path())
        .args(["update", "--offline", "--download"])
        .arg(&artifact)
        .args(["--sha256", &"a".repeat(64)])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!artifact.exists());
    assert!(String::from_utf8_lossy(&output.stderr).contains("offline"));
}

#[test]
fn setup_cannot_contact_package_managers_in_offline_mode() {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("project");
    command(&root.path().join("config"))
        .args([
            "create",
            "python-cli",
            "example",
            "--offline",
            "--install",
            "--output",
        ])
        .arg(&destination)
        .assert()
        .failure();
    assert!(!destination.exists());
}

#[test]
fn generated_ci_honors_the_selected_trigger() {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("project");
    command(&root.path().join("config"))
        .args([
            "create",
            "go-cli",
            "example",
            "--offline",
            "--no-interactive",
            "--var",
            "ci_trigger=pull request only",
            "--output",
        ])
        .arg(&destination)
        .assert()
        .success();
    let workflow = fs::read_to_string(destination.join(".github/workflows/test.yml")).unwrap();
    assert!(workflow.contains("on: [pull_request]"));
}

#[test]
fn catalog_pagination_is_validated_before_a_request() {
    let root = tempfile::tempdir().unwrap();
    for args in [["--limit", "0"], ["--limit", "101"], ["--offset", "100001"]] {
        command(root.path())
            .args(["registry", "browse", "local"])
            .args(args)
            .assert()
            .code(2);
    }
}

#[test]
fn doctor_skips_network_and_supports_quiet_output() {
    let home = tempfile::tempdir().unwrap();
    command(home.path())
        .args(["registry", "add", "local", "http://127.0.0.1:1"])
        .assert()
        .success();
    let output = command(home.path())
        .args(["doctor", "--offline", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let diagnostics: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(diagnostics["registry_health"]["local"], "skipped_offline");
    command(home.path())
        .args(["doctor", "--offline", "--quiet"])
        .assert()
        .success()
        .stdout("");
}
