use super::{insert_registration, install_handler, project_lock, Changes};
use anyhow::{bail, Result};
use std::{fs, path::Path};

pub(super) fn generate(root: &Path, name: &str, dry_run: bool) -> Result<Option<Changes>> {
    let module = format!("cmd_{}", name.replace('-', "_"));
    let (framework, registry, path, source, import, registration) =
        if root.join("Cargo.toml").is_file() && root.join("src/commands/mod.rs").is_file() {
            (
                "Rust CLI",
                "src/commands/mod.rs",
                format!("src/commands/{module}.rs"),
                include_str!(concat!(
                    env!("RUVEX_BUILTIN_DIR"),
                    "/rust-cli/src/commands/cmd_greet.rs"
                ))
                .to_owned(),
                Some(("// ruvex:modules", format!("mod {module};"))),
                format!("(\"{name}\", {module}::run),"),
            )
        } else if root.join("go.mod").is_file() && root.join("commands.go").is_file() {
            let mut function = String::from("cmd");
            for word in name.split('-').filter(|s| !s.is_empty()) {
                function.push_str(&word[..1].to_ascii_uppercase());
                function.push_str(&word[1..]);
            }
            (
                "Go CLI",
                "commands.go",
                format!("{module}_command.go"),
                include_str!(concat!(env!("RUVEX_BUILTIN_DIR"), "/go-cli/cmd_greet.go"))
                    .replace("cmdGreet", &function)
                    .replace("\"greet\"", &format!("\"{name}\"")),
                None,
                format!("\"{name}\": {function},"),
            )
        } else if root.join("main.py").is_file() && root.join("commands/__init__.py").is_file() {
            (
                "Python CLI",
                "commands/__init__.py",
                format!("commands/{module}.py"),
                include_str!(concat!(
                    env!("RUVEX_BUILTIN_DIR"),
                    "/python-cli/commands/cmd_greet.py"
                ))
                .to_owned(),
                Some(("# ruvex:modules", format!("from . import {module}"))),
                format!("\"{name}\": {module},"),
            )
        } else {
            return Ok(None);
        };
    let file = root.join(registry);
    let dest = root.join(&path);
    let _lock = (!dry_run).then(|| project_lock(root)).transpose()?;
    ruvex_core::paths::reject_symlink(&file)?;
    ruvex_core::paths::reject_symlink(&dest)?;
    let original = fs::read_to_string(&file)?;
    if dest.try_exists()?
        || dest.with_extension("").is_dir()
        || original.contains(&format!("\"{name}\""))
    {
        bail!("subcommand {name} already exists");
    }
    if framework == "Go CLI" {
        let symbol = registration.split_whitespace().last().unwrap_or_default();
        if original
            .lines()
            .any(|line| line.split_whitespace().last() == Some(symbol))
        {
            bail!("subcommand {name} conflicts with a registered Go handler");
        }
    }
    let updated = match import {
        Some((marker, statement)) => insert_registration(&original, marker, &statement)?,
        None => original.clone(),
    };
    let marker = if framework == "Python CLI" {
        "# ruvex:commands"
    } else {
        "// ruvex:commands"
    };
    let updated = insert_registration(&updated, marker, &registration)?;
    if !dry_run {
        install_handler(&file, &original, &updated, &dest, &source)?;
    }
    Ok(Some(Changes {
        framework,
        create: vec![path.clone()],
        edit: vec![registry.into()],
        path,
    }))
}
