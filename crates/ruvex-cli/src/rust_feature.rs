use super::{insert_registration, project_lock, write_registration, Changes};
use anyhow::{bail, Context, Result};
use std::{fs, io::Write, path::Path};

pub(super) fn generate(root: &Path, name: &str, dry_run: bool) -> Result<Changes> {
    const REGISTRY: &str = "src/features/mod.rs";
    let file = root.join(REGISTRY);
    let manifest = root.join("Cargo.toml");
    ruvex_core::paths::reject_symlink(&manifest)?;
    ruvex_core::paths::reject_symlink(&file)?;
    let manifest: toml::Value = toml::from_str(&fs::read_to_string(manifest)?)?;
    let deps = manifest
        .get("dependencies")
        .context("missing Rust dependencies")?;
    let module = format!("feature_{}", name.replace('-', "_"));
    let path = format!("src/features/{module}.rs");
    let dest = root.join(&path);
    let _lock = (!dry_run).then(|| project_lock(root)).transpose()?;
    ruvex_core::paths::reject_symlink(&dest)?;
    if dest.try_exists()? || dest.with_extension("").is_dir() {
        bail!("feature module {module} already exists");
    }
    let (framework, source, registration) = match (deps.get("axum"), deps.get("actix-web")) {
        (Some(_), None) => (
            "Axum",
            include_str!(concat!(
                env!("RUVEX_BUILTIN_DIR"),
                "/axum-api/src/features/feature_example.rs"
            )),
            format!("let router = router.nest(\"/api/v1/{name}\", {module}::router());"),
        ),
        (None, Some(_)) => (
            "Actix Web",
            include_str!(concat!(
                env!("RUVEX_BUILTIN_DIR"),
                "/actix-api/src/features/feature_example.rs"
            )),
            format!("cfg.service(web::scope(\"/api/v1/{name}\").configure({module}::configure));"),
        ),
        _ => bail!("expected a Ruvex Axum or Actix Web project"),
    };
    let original = fs::read_to_string(&file)?;
    let updated = insert_registration(&original, "// ruvex:modules", &format!("mod {module};"))?;
    let updated = insert_registration(&updated, "// ruvex:features", &registration)?;
    let changes = Changes {
        framework,
        create: vec![path.clone()],
        edit: vec![REGISTRY.into()],
        path,
    };
    if dry_run {
        return Ok(changes);
    }
    let replacement = write_registration(&file, &updated)?;
    let mut handler = tempfile::NamedTempFile::new_in(root.join("src/features"))?;
    handler.write_all(source.as_bytes())?;
    if fs::read_to_string(&file)? != original {
        bail!("feature registry changed; retry generation");
    }
    handler.persist_noclobber(&dest)?;
    if let Err(error) = replacement.persist(file) {
        fs::remove_file(dest)?;
        return Err(error.error.into());
    }
    Ok(changes)
}
