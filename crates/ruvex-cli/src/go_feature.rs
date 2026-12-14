use super::{insert_registration, project_lock, write_registration, Changes};
use anyhow::{bail, Context, Result};
use std::{fs, path::Path};

const REGISTRY: &str = "internal/api/router.go";

/// Only a module directive goes into generated Go string literals. Validate it
/// before interpolation, including for projects whose owners edited go.mod.
fn module_path(manifest: &str) -> Result<&str> {
    let mut modules = manifest.lines().filter_map(|line| {
        let line = line.split("//").next()?.trim();
        let mut words = line.split_whitespace();
        if words.next()? != "module" {
            return None;
        }
        let value = words.next()?;
        if words.next().is_some() {
            return Some("");
        }
        Some(
            value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(value),
        )
    });
    let path = modules
        .next()
        .context("expected a module directive in go.mod")?;
    if modules.next().is_some()
        || path.split('/').any(|part| {
            part.is_empty()
                || part == "."
                || part == ".."
                || !part.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'+')
                })
        })
    {
        bail!("unsupported module path in go.mod");
    }
    Ok(path)
}

pub(super) fn generate(root: &Path, name: &str, dry_run: bool) -> Result<Changes> {
    let manifest = root.join("go.mod");
    ruvex_core::paths::reject_symlink(&manifest)?;
    let manifest = fs::read_to_string(manifest)?;
    let module = module_path(&manifest)?;
    let package = name.replace('-', "");
    ruvex_core::paths::slug(&package)?;
    if matches!(
        package.as_str(),
        "internal"
            | "vendor"
            | "testdata"
            | "main"
            | "break"
            | "default"
            | "func"
            | "interface"
            | "select"
            | "case"
            | "defer"
            | "go"
            | "map"
            | "struct"
            | "chan"
            | "else"
            | "goto"
            | "package"
            | "switch"
            | "const"
            | "fallthrough"
            | "if"
            | "range"
            | "type"
            | "continue"
            | "for"
            | "import"
            | "return"
            | "var"
    ) {
        bail!("choose a feature name that can be imported as a Go package");
    }

    let file = root.join(REGISTRY);
    ruvex_core::paths::reject_symlink(&file)?;
    let _lock = (!dry_run).then(|| project_lock(root)).transpose()?;
    let original = fs::read_to_string(&file)
        .context("expected the router registry from a Ruvex Gin, Echo or Fiber starter")?;
    let mut frameworks = [
        (
            "Gin",
            "\"github.com/gin-gonic/gin\"",
            include_str!("go_feature/gin.go"),
        ),
        (
            "Echo",
            "\"github.com/labstack/echo/v4\"",
            include_str!("go_feature/echo.go"),
        ),
        (
            "Fiber",
            "\"github.com/gofiber/fiber/v2\"",
            include_str!("go_feature/fiber.go"),
        ),
    ]
    .into_iter()
    .filter(|(_, import, _)| original.lines().any(|line| line.trim() == *import));
    let (framework, _, handler) = frameworks.next().context("unsupported Go router imports")?;
    if frameworks.next().is_some() {
        bail!("ambiguous Go router imports");
    }

    let parent = root.join("internal/features");
    let path = format!("internal/features/{package}");
    let dest = root.join(&path);
    ruvex_core::paths::reject_symlink(&dest)?;
    if dest.try_exists()? {
        bail!("Go feature package {path} already exists");
    }
    let alias = format!("{package}Feature");
    let import = format!("{alias} \"{module}/{path}\"");
    let statement = format!("{alias}.Register(router.Group(\"/api/v1/{name}\"))");
    let updated = insert_registration(&original, "// ruvex:imports", &import)?;
    let updated = insert_registration(&updated, "// ruvex:features", &statement)?;
    if !parent.is_dir() {
        bail!("missing internal/features in Go project");
    }
    let files = [
        ("routes.go", handler),
        ("service.go", include_str!("go_feature/service.go")),
        (
            "service_test.go",
            include_str!("go_feature/service_test.go"),
        ),
    ];
    let changes = Changes {
        framework,
        create: files.iter().map(|(f, _)| format!("{path}/{f}")).collect(),
        edit: vec![REGISTRY.to_owned()],
        path,
    };
    if dry_run {
        return Ok(changes);
    }
    let staged = tempfile::tempdir_in(parent)?;
    for (file, source) in files {
        fs::write(
            staged.path().join(file),
            source
                .replace("__package__", &package)
                .replace("__module__", module),
        )?;
    }
    let replacement = write_registration(&file, &updated)?;
    if fs::read_to_string(&file)? != original {
        bail!("router registry changed; retry generation");
    }
    fs::rename(staged.path(), &dest)?;
    if let Err(error) = replacement.persist(&file) {
        fs::remove_dir_all(dest)?;
        return Err(error.error.into());
    }
    Ok(changes)
}
