use anyhow::{bail, Context, Result};
use std::{fs, io::Write, path::Path};

fn project_lock(root: &Path) -> Result<fs::File> {
    ruvex_core::paths::reject_symlink(&root.join("src"))?;
    let path = root.join("src/.ruvex.lock");
    ruvex_core::paths::reject_symlink(&path)?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    lock.try_lock()
        .context("another generator is editing this project")?;
    Ok(lock)
}

fn directory(path: &Path) -> Result<()> {
    ruvex_core::paths::reject_symlink(path)?;
    fs::create_dir_all(path)?;
    Ok(())
}

pub fn create_feature(root: &Path, name: &str) -> Result<()> {
    ruvex_core::paths::slug(name)?;
    let _lock = project_lock(root)?;
    let package: serde_json::Value = serde_json::from_slice(
        &fs::read(root.join("package.json")).context("run the generator from the project root")?,
    )?;
    let dependencies = &package["dependencies"];
    let features = root.join("src/modules");
    directory(&features)?;
    let destination = features.join(name);
    ruvex_core::paths::reject_symlink(&destination)?;
    if destination.exists() {
        bail!("feature {name} already exists");
    }
    let router = format!("feature_{}", name.replace('-', "_"));
    let index = features.join("index.ts");
    ruvex_core::paths::reject_symlink(&index)?;
    let class = name
        .split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (first, rest) = part.split_at(1);
            format!("{}{rest}", first.to_ascii_uppercase())
        })
        .collect::<String>();
    let nest = !dependencies["@nestjs/core"].is_null();
    let fastify = !dependencies["fastify"].is_null();
    let node_cli = package["type"] == "module" && !package["bin"].is_null();
    let (registry, update) = if nest {
        let registry = root.join("src/app.module.ts");
        let import = format!(
            "import {{ {class}Module as {router} }} from \"./modules/{name}/{name}.module\";"
        );
        let update = insert_module(&registry, &import, &format!("{router},"))?;
        (registry, update)
    } else if fastify {
        let registry = root.join("src/app.ts");
        let import =
            format!("import {{ plugin as {router} }} from \"./modules/{name}/{name}.plugin.js\";");
        let update = insert_module(
            &registry,
            &import,
            &format!("app.register({router}, {{ prefix: \"/api/v1/{name}\" }});"),
        )?;
        (registry, update)
    } else if node_cli {
        let registry = features.join("index.js");
        let import = format!("import {{ run as {router} }} from \"./{name}/{name}.command.js\";");
        let update = insert_module(&registry, &import, &format!("[\"{name}\", {router}],"))?;
        (registry, update)
    } else if !dependencies["express"].is_null() {
        let (registry, receiver, path, import) = if index.try_exists()? {
            (
                index,
                "router",
                format!("/{name}"),
                format!("./{name}/{name}.routes.js"),
            )
        } else {
            // Earlier Express projects register modules directly in createApp.
            (
                root.join("src/app.ts"),
                "app",
                format!("/api/v1/{name}"),
                format!("./modules/{name}/{name}.routes.js"),
            )
        };
        let update = registration(&registry, receiver, &path, &router, &import)?;
        (registry, update)
    } else {
        bail!("expected a Ruvex NestJS, Fastify, Express, or Node CLI project");
    };
    let staged = tempfile::tempdir_in(&features)?;
    let files: &[(&str, &str)] = if nest {
        &[
            ("module.ts", include_str!("nest_feature/module.ts")),
            ("controller.ts", include_str!("nest_feature/controller.ts")),
            ("service.ts", include_str!("nest_feature/service.ts")),
        ]
    } else if node_cli && !fastify {
        &[("command.js", include_str!("node_feature/command.js"))]
    } else if fastify {
        &[
            ("plugin.ts", include_str!("fastify_feature/plugin.ts")),
            ("interface.ts", include_str!("feature/interface.ts")),
            ("repository.ts", include_str!("feature/repository.ts")),
            ("schema.ts", include_str!("feature/schema.ts")),
            ("services.ts", include_str!("feature/services.ts")),
            ("types.ts", include_str!("feature/types.ts")),
            ("validation.ts", include_str!("feature/validation.ts")),
        ]
    } else {
        &[
            ("controller.ts", include_str!("feature/controller.ts")),
            ("interface.ts", include_str!("feature/interface.ts")),
            ("repository.ts", include_str!("feature/repository.ts")),
            ("routes.ts", include_str!("feature/routes.ts")),
            ("schema.ts", include_str!("feature/schema.ts")),
            ("services.ts", include_str!("feature/services.ts")),
            ("types.ts", include_str!("feature/types.ts")),
            ("validation.ts", include_str!("feature/validation.ts")),
        ]
    };
    for (kind, template) in files {
        fs::write(
            staged.path().join(format!("{name}.{kind}")),
            template
                .replace("__module__", name)
                .replace("__Class__", &class),
        )?;
    }
    fs::rename(staged.path(), &destination)?;
    if let Err(error) = update.persist(&registry) {
        fs::remove_dir_all(destination)?;
        return Err(error.error.into());
    }
    Ok(())
}

fn registration(
    file: &Path,
    receiver: &str,
    path: &str,
    symbol: &str,
    import: &str,
) -> Result<tempfile::NamedTempFile> {
    ruvex_core::paths::reject_symlink(file)?;
    let source = fs::read_to_string(file).context("could not read the route registration file")?;
    if source.contains(&format!("\"{path}\"")) || source.contains(&format!("'{path}'")) {
        bail!("route {path} already exists");
    }
    let anchor = source
        .lines()
        .filter(|line| line.trim() == "// ruvex:routes")
        .collect::<Vec<_>>();
    let anchor = match anchor.as_slice() {
        [line] => *line,
        [] if receiver == "app"
            && source
                .lines()
                .filter(|line| *line == "  app.use(\"/api/tasks\", createTaskRouter());")
                .count()
                == 1 =>
        {
            "  app.use(\"/api/tasks\", createTaskRouter());"
        }
        _ => bail!("expected one // ruvex:routes marker in {}", file.display()),
    };
    let indent = &anchor[..anchor.len() - anchor.trim_start().len()];
    let nl = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let updated = source.replacen(
        anchor,
        &format!("{anchor}{nl}{indent}{receiver}.use(\"{path}\", {symbol}());"),
        1,
    );
    write_registration(
        file,
        &format!("import {{ createRouter as {symbol} }} from \"{import}\";{nl}{updated}"),
    )
}

fn insert_module(file: &Path, import: &str, statement: &str) -> Result<tempfile::NamedTempFile> {
    ruvex_core::paths::reject_symlink(file)?;
    let source = fs::read_to_string(file)
        .with_context(|| format!("missing module registry {}", file.display()))?;
    let mut markers = source
        .lines()
        .filter(|line| line.trim() == "// ruvex:modules");
    let anchor = markers
        .next()
        .context("expected // ruvex:modules in the module registry")?;
    if markers.next().is_some() || source.contains(import) || source.contains(statement) {
        bail!("ambiguous or duplicate module registration");
    }
    let indent = &anchor[..anchor.len() - anchor.trim_start().len()];
    let nl = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let updated = source.replacen(anchor, &format!("{indent}{statement}{nl}{anchor}"), 1);
    write_registration(file, &format!("{import}{nl}{updated}"))
}

fn write_registration(file: &Path, contents: &str) -> Result<tempfile::NamedTempFile> {
    let mut temp = tempfile::NamedTempFile::new_in(file.parent().unwrap())?;
    temp.as_file()
        .set_permissions(fs::metadata(file)?.permissions())?;
    temp.write_all(contents.as_bytes())?;
    temp.as_file().sync_all()?;
    Ok(temp)
}
