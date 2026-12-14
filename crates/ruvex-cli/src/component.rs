use super::{insert_registration, install_handler, project_lock, Changes};
use anyhow::{bail, Result};
use std::{fs, path::Path};

#[derive(Clone, Copy)]
pub enum Kind {
    Module,
    Service,
    Command,
}

impl Kind {
    fn registry(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Module => ("Rust library", "src/lib.rs", "src/modules/mod.rs"),
            Self::Service => ("Go service", "go.mod", "internal/services/registry.go"),
            Self::Command => (
                "Tauri",
                "src-tauri/Cargo.toml",
                "src-tauri/src/commands/mod.rs",
            ),
        }
    }

    pub fn detect(root: &Path) -> Option<Self> {
        [Self::Command, Self::Service, Self::Module]
            .into_iter()
            .find(|kind| {
                let (_, entry, registry) = kind.registry();
                root.join(entry).is_file() && root.join(registry).is_file()
            })
    }

    pub fn generate(self, root: &Path, name: &str, dry_run: bool) -> Result<Changes> {
        ruvex_core::paths::slug(name)?;
        let (framework, entry, registry) = self.registry();
        let file = root.join(registry);
        ruvex_core::paths::reject_symlink(&file)?;
        if !root.join(entry).is_file() || !file.is_file() {
            bail!("expected a current {framework} starter with {registry}");
        }
        let _lock = (!dry_run).then(|| project_lock(root)).transpose()?;
        let original = fs::read_to_string(&file)?;
        let ident = name.replace('-', "_");
        let (filename, source, updated) = match self {
            Self::Module | Self::Command => {
                const RESERVED: &str = "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self static struct super trait true type unsafe use where while abstract become box do final macro override priv typeof unsized virtual yield try gen";
                if RESERVED.split_whitespace().any(|word| word == ident) {
                    bail!("choose a name that is a valid Rust identifier");
                }
                let (source, updated) = if matches!(self, Self::Module) {
                    (
                        include_str!(concat!(
                            env!("RUVEX_BUILTIN_DIR"),
                            "/rust-library/src/modules/example.rs"
                        ))
                        .to_owned(),
                        insert_registration(
                            &original,
                            "// ruvex:modules",
                            &format!("pub mod {ident};"),
                        )?,
                    )
                } else {
                    let updated = insert_registration(
                        &original,
                        "// ruvex:modules",
                        &format!("mod {ident};"),
                    )?;
                    (
                        include_str!(concat!(
                            env!("RUVEX_BUILTIN_DIR"),
                            "/tauri-app/src-tauri/src/commands/example.rs"
                        ))
                        .replace("example", &ident),
                        insert_registration(
                            &updated,
                            "// ruvex:commands",
                            &format!("{ident}::{ident},"),
                        )?,
                    )
                };
                (format!("{ident}.rs"), source, updated)
            }
            Self::Service => {
                let mut words = name.split('-');
                let mut symbol = words.next().unwrap_or_default().to_owned();
                for word in words.filter(|word| !word.is_empty()) {
                    symbol.push_str(&word[..1].to_ascii_uppercase());
                    symbol.push_str(&word[1..]);
                }
                symbol.push_str("Service");
                if original.contains(&format!(", {symbol})")) {
                    bail!("Go service handler {symbol} already exists");
                }
                let updated = insert_registration(
                    &original,
                    "// ruvex:services",
                    &format!("mux.HandleFunc(\"GET /api/v1/{name}\", {symbol})"),
                )?;
                let source = include_str!(concat!(
                    env!("RUVEX_BUILTIN_DIR"),
                    "/go-service/internal/services/example_service.go"
                ))
                .replace("exampleService", &symbol)
                .replace("\"example\"", &format!("\"{name}\""));
                (format!("{ident}_service.go"), source, updated)
            }
        };
        let directory = registry.rsplit_once('/').unwrap().0;
        let path = format!("{directory}/{filename}");
        let destination = root.join(&path);
        ruvex_core::paths::reject_symlink(&destination)?;
        if destination.try_exists()? || destination.with_extension("").is_dir() {
            bail!("{path} already exists");
        }
        if !dry_run {
            install_handler(&file, &original, &updated, &destination, &source)?;
        }
        Ok(Changes {
            framework,
            create: vec![path.clone()],
            edit: vec![registry.into()],
            path,
        })
    }
}
