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

#[test]
fn node_setup_options_and_feature_registration() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let destination = root.path().join("service");
    command(&home)
        .args([
            "create",
            "express-api",
            "service",
            "--offline",
            "--no-interactive",
            "--var",
            "database=postgresql",
            "--var",
            "documentation=postman",
            "--var",
            "docker=false",
            "--var",
            "package_manager=yarn",
            "--output",
        ])
        .arg(&destination)
        .assert()
        .success();
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(destination.join("package.json")).unwrap()).unwrap();
    assert!(manifest["dependencies"]["pg"].is_string());
    assert!(manifest["dependencies"]["mongodb"].is_null());
    assert!(destination.join("postman.json").is_file());
    assert!(!destination.join("openapi.json").exists());
    assert!(!destination.join("Dockerfile").exists());

    let run = |args: &[&str]| command(&home).current_dir(&destination).args(args).assert();
    let original_app = fs::read_to_string(destination.join("src/app.ts")).unwrap();
    for dir in ["controllers", "routes", "middleware", "models", "services"] {
        assert!(!destination.join("src").join(dir).exists());
    }
    run(&["endpoint", "sample"]).failure();
    run(&["generate", "--feature", "../sample"]).failure();
    run(&["generate", "--feature", "live-chat"]).success();
    let module = destination.join("src/modules/live-chat");
    assert_eq!(fs::read_dir(&module).unwrap().count(), 8);
    for kind in [
        "controller",
        "interface",
        "repository",
        "routes",
        "schema",
        "services",
        "types",
        "validation",
    ] {
        assert!(destination
            .join("src/modules/tasks")
            .join(format!("tasks.{kind}.ts"))
            .is_file());
        assert!(module.join(format!("live-chat.{kind}.ts")).is_file());
    }
    let app = fs::read_to_string(destination.join("src/app.ts")).unwrap();
    assert_eq!(app, original_app);
    let index = fs::read_to_string(destination.join("src/modules/index.ts")).unwrap();
    assert!(index.contains("router.use(\"/live-chat\","));
    run(&["generate", "--feature", "live-chat"]).failure();
    assert_eq!(
        app,
        fs::read_to_string(destination.join("src/app.ts")).unwrap()
    );
}

#[test]
fn registers_features_with_each_native_module_system() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("config");
    for (id, registry, suffix) in [
        ("nestjs-api", "src/app.module.ts", "module.ts"),
        ("fastify-api", "src/app.ts", "plugin.ts"),
        ("node-cli", "src/modules/index.js", "command.js"),
    ] {
        let project = root.path().join(id);
        command(&home)
            .args([
                "create",
                id,
                "sample",
                "--offline",
                "--no-interactive",
                "--output",
            ])
            .arg(&project)
            .assert()
            .success();
        let generate = || {
            command(&home)
                .current_dir(&project)
                .args(["generate", "--feature", "daily-report"])
                .assert()
        };
        generate().success();
        assert!(project
            .join(format!("src/modules/daily-report/daily-report.{suffix}"))
            .is_file());
        let registered = fs::read(project.join(registry)).unwrap();
        assert!(String::from_utf8_lossy(&registered).contains("daily-report"));
        generate().failure();
        assert_eq!(registered, fs::read(project.join(registry)).unwrap());
    }
}

#[test]
fn frontend_features_use_native_layouts_and_preserve_existing_files() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("config");
    for (template, component) in [
        (
            "react-app",
            "src/features/daily-report/DailyReportFeature.tsx",
        ),
        (
            "nextjs-app",
            "app/daily-report/_components/DailyReportFeature.tsx",
        ),
    ] {
        let project = root.path().join(template);
        command(&home)
            .args([
                "create",
                template,
                "sample",
                "--offline",
                "--no-interactive",
                "--output",
            ])
            .arg(&project)
            .assert()
            .success();
        let generate = |name: &str| {
            command(&home)
                .current_dir(&project)
                .args(["generate", "--feature", name])
                .assert()
        };
        generate("daily-report").success();
        generate("weekly-report").success();
        fs::write(project.join(component), "custom implementation").unwrap();
        generate("daily-report").failure();
        assert_eq!(
            fs::read_to_string(project.join(component)).unwrap(),
            "custom implementation"
        );
        assert!(!project.join("src/modules").exists());
        if template == "react-app" {
            let registry = fs::read_to_string(project.join("src/features/index.ts")).unwrap();
            assert_eq!(registry.matches("id: \"daily-report\"").count(), 1);
        } else {
            assert!(project.join("app/daily-report/page.tsx").is_file());
        }
    }
}

#[test]
fn preview_feature_changes_without_project_writes() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("config");
    for id in [
        "express-api",
        "nestjs-api",
        "fastify-api",
        "node-cli",
        "react-app",
        "nextjs-app",
        "fastapi-api",
        "django-app",
        "flask-api",
        "gin-api",
        "echo-api",
        "fiber-api",
        "rust-library",
        "go-service",
        "tauri-app",
        "rust-cli",
        "go-cli",
        "python-cli",
        "axum-api",
        "actix-api",
    ] {
        let project = root.path().join(id);
        command(&home)
            .args([
                "create",
                id,
                "sample",
                "--offline",
                "--no-interactive",
                "--output",
            ])
            .arg(&project)
            .assert()
            .success();
        let run = |args: &[&str]| command(&home).current_dir(&project).args(args).assert();
        let preview = run(&["generate", "--feature", "reports", "--dry-run", "--json"]).success();
        let plan: serde_json::Value = serde_json::from_slice(&preview.get_output().stdout).unwrap();
        assert_eq!(plan["dry_run"], true);
        assert!(!project.join(".ruvex.lock").exists());
        assert!(!project.join("src/.ruvex.lock").exists());
        assert!(!project.join("app/.ruvex.lock").exists());
        let files = plan["create"].as_array().unwrap();
        assert!(!files.is_empty());
        for file in files {
            assert!(!project.join(file.as_str().unwrap()).exists());
        }
        run(&["generate", "--feature", "reports"]).success();
        for file in files {
            assert!(project.join(file.as_str().unwrap()).is_file());
        }
        run(&["generate", "--feature", "reports", "--dry-run"]).failure();
    }
}

#[test]
fn react_init_preserves_custom_layout_and_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("legacy");
    let home = root.path().join("home");
    let src = project.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        project.join("package.json"),
        r#"{"dependencies":{"react":"18"},"devDependencies":{"vite":"6"}}"#,
    )
    .unwrap();
    let app = src.join("App.tsx");
    fs::write(
        &app,
        "export default function App() { return <h1>Keep</h1>; }",
    )
    .unwrap();
    let run = |args: &[&str]| command(&home).current_dir(&project).args(args).assert();
    run(&["init", "--dry-run"]).failure();
    assert!(!src.join(".ruvex.lock").exists());
    let edited = "export default function App() {\r\n  return <section>\r\n    <h1>Keep</h1>\r\n    {/* ruvex:features */}\r\n  </section>;\r\n}\r\n";
    fs::write(&app, edited).unwrap();
    run(&["init", "--dry-run"]).success();
    assert_eq!(fs::read_to_string(&app).unwrap(), edited);
    assert!(!src.join("features").exists());
    fs::create_dir(src.join("features")).unwrap();
    let index = src.join("features/index.ts");
    fs::write(&index, "export const custom = true;").unwrap();
    run(&["init"]).failure();
    assert_eq!(
        fs::read_to_string(&index).unwrap(),
        "export const custom = true;"
    );
    assert_eq!(fs::read_to_string(&app).unwrap(), edited);
    fs::remove_file(&index).unwrap();
    run(&["init"]).success();
    let wired = fs::read_to_string(&app).unwrap();
    assert!(wired.contains("<h1>Keep</h1>\r\n"));
    run(&["init"]).success();
    assert_eq!(fs::read_to_string(app).unwrap(), wired);
}

#[test]
fn python_features_preserve_registry_edits_and_detect_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("config");
    for (id, registry, parent) in [
        ("fastapi-api", "api/routers/__init__.py", "api/routers"),
        ("flask-api", "api/blueprints/__init__.py", "api/blueprints"),
        ("django-app", "config/features.py", "apps"),
    ] {
        let project = root.path().join(id);
        command(&home)
            .args([
                "create",
                id,
                "sample",
                "--offline",
                "--no-interactive",
                "--output",
            ])
            .arg(&project)
            .assert()
            .success();
        let file = project.join(registry);
        let customized = format!(
            "# retained user edit\n{}",
            fs::read_to_string(&file).unwrap()
        );
        fs::write(&file, &customized).unwrap();
        let run = |args: &[&str]| command(&home).current_dir(&project).args(args).assert();
        run(&["generate", "--feature", "class", "--dry-run"]).failure();
        run(&["generate", "--feature", "daily-report", "--dry-run"]).success();
        assert_eq!(fs::read_to_string(&file).unwrap(), customized);
        run(&["generate", "--feature", "daily-report"]).success();
        let registered = fs::read_to_string(&file).unwrap();
        assert!(registered.starts_with("# retained user edit\n"));
        assert!(registered.contains("daily-report"));
        assert!(project
            .join(parent)
            .join("daily_report/service.py")
            .exists());
        run(&["generate", "--feature", "daily-report"]).failure();
        assert_eq!(fs::read_to_string(&file).unwrap(), registered);
        fs::write(
            &file,
            registered.replace("# ruvex:features", "# custom registration"),
        )
        .unwrap();
        run(&["generate", "--feature", "new-item", "--dry-run"]).failure();
        run(&["generate", "--feature", "new-item"]).failure();
        assert!(!project.join(parent).join("new_item").exists());
    }
}

#[test]
fn go_feature_registration_uses_module_path_and_preserves_edits() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("config");
    for template in ["gin-api", "echo-api", "fiber-api"] {
        let project = root.path().join(template);
        command(&home)
            .args([
                "create",
                template,
                "sample",
                "--offline",
                "--no-interactive",
                "--output",
            ])
            .arg(&project)
            .assert()
            .success();
        let manifest = project.join("go.mod");
        let module = "corp.example/team/sample/v2";
        fs::write(
            &manifest,
            fs::read_to_string(&manifest)
                .unwrap()
                .replace("example.com/sample", module),
        )
        .unwrap();
        let registry = project.join("internal/api/router.go");
        let original = format!(
            "// user comment\n{}",
            fs::read_to_string(&registry)
                .unwrap()
                .replace("example.com/sample", module)
        );
        fs::write(&registry, &original).unwrap();
        let run = |args: &[&str]| command(&home).current_dir(&project).args(args).assert();
        run(&["generate", "--feature", "daily-report", "--dry-run"]).success();
        assert_eq!(fs::read_to_string(&registry).unwrap(), original);
        assert!(!project.join(".ruvex.lock").exists());
        for name in ["go", "main", "vendor", "internal", "testdata"] {
            run(&["generate", "--feature", name, "--dry-run"]).failure();
        }
        run(&["generate", "--feature", "daily-report"]).success();
        let registered = fs::read_to_string(&registry).unwrap();
        assert!(registered.starts_with("// user comment\n"));
        assert!(registered.contains("corp.example/team/sample/v2/internal/features/dailyreport"));
        run(&["generate", "--feature", "dailyreport"]).failure();
        assert_eq!(registered, fs::read_to_string(&registry).unwrap());
        fs::write(
            &registry,
            registered.replace("// ruvex:features", "// custom registry"),
        )
        .unwrap();
        run(&["generate", "--feature", "new-item"]).failure();
        assert!(!project.join("internal/features/newitem").exists());
    }
}
