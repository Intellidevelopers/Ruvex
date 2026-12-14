#[path = "cli_subcommand.rs"]
mod cli_subcommand;
#[path = "component.rs"]
pub mod component;
#[path = "go_feature.rs"]
mod go;
#[path = "python_feature.rs"]
mod python;
#[path = "rust_feature.rs"]
mod rust;

use anyhow::{bail, Context, Result};
use std::{fs, io::Write, path::Path};

fn project_lock(source: &Path) -> Result<fs::File> {
    ruvex_core::paths::reject_symlink(source)?;
    let path = source.join(".ruvex.lock");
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

pub struct Changes {
    pub framework: &'static str,
    pub path: String,
    pub create: Vec<String>,
    pub edit: Vec<String>,
}

pub fn create_subcommand(root: &Path, name: &str, dry_run: bool) -> Result<Changes> {
    ruvex_core::paths::slug(name)?;
    cli_subcommand::generate(root, name, dry_run)?
        .context("expected a current Ruvex Rust, Go or Python CLI starter with a command registry")
}

pub fn create_feature(root: &Path, name: &str, dry_run: bool) -> Result<Changes> {
    ruvex_core::paths::slug(name)?;
    if let Some(kind) = component::Kind::detect(root) {
        return kind.generate(root, name, dry_run);
    }
    if let Some(changes) = cli_subcommand::generate(root, name, dry_run)? {
        return Ok(changes);
    }
    if root.join("Cargo.toml").is_file() && root.join("src/features/mod.rs").is_file() {
        return rust::generate(root, name, dry_run);
    }
    if root.join("go.mod").is_file() && root.join("internal/api/router.go").is_file() {
        return go::generate(root, name, dry_run);
    }
    if root.join("requirements.txt").is_file() {
        if let Some(changes) = python::detect_and_generate(root, name, dry_run)? {
            return Ok(changes);
        }
        if !root.join("package.json").is_file() {
            bail!("expected a Python feature registry from a current Ruvex FastAPI, Django or Flask starter");
        }
    }
    let package: serde_json::Value = serde_json::from_slice(
        &fs::read(root.join("package.json")).context("run the generator from the project root")?,
    )?;
    let dependencies = &package["dependencies"];
    let class = name
        .split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (first, rest) = part.split_at(1);
            format!("{}{rest}", first.to_ascii_uppercase())
        })
        .collect::<String>();
    if !dependencies["next"].is_null() {
        let app = if root.join("app").is_dir() {
            "app"
        } else {
            "src/app"
        };
        let routes = root.join(app);
        if !routes.is_dir() {
            bail!("expected a Next.js App Router project");
        }
        let _lock = (!dry_run).then(|| project_lock(&routes)).transpose()?;
        return generate_frontend(root, &routes, name, &class, true, dry_run);
    }
    let _lock = (!dry_run)
        .then(|| project_lock(&root.join("src")))
        .transpose()?;
    if !dependencies["react"].is_null()
        && (!package["devDependencies"]["vite"].is_null() || !dependencies["vite"].is_null())
    {
        return generate_frontend(
            root,
            &root.join("src/features"),
            name,
            &class,
            false,
            dry_run,
        );
    }
    let features = root.join("src/modules");
    ruvex_core::paths::reject_symlink(&features)?;
    let destination = features.join(name);
    ruvex_core::paths::reject_symlink(&destination)?;
    if destination.exists() {
        bail!("feature {name} already exists");
    }
    let router = format!("feature_{}", name.replace('-', "_"));
    let index = features.join("index.ts");
    ruvex_core::paths::reject_symlink(&index)?;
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
        bail!("unsupported project layout for feature generation");
    };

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
    let path = format!("src/modules/{name}");
    let changes = Changes {
        framework: if nest {
            "NestJS"
        } else if fastify {
            "Fastify"
        } else if node_cli {
            "Node CLI"
        } else {
            "Express"
        },
        create: files
            .iter()
            .map(|(suffix, _)| format!("{path}/{name}.{suffix}"))
            .collect(),
        edit: vec![relative(root, &registry)?],
        path,
    };
    if dry_run {
        return Ok(changes);
    }
    directory(&features)?;
    let update = write_registration(&registry, &update)?;
    let staged = tempfile::tempdir_in(&features)?;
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
    Ok(changes)
}

fn generate_frontend(
    root: &Path,
    parent: &Path,
    name: &str,
    class: &str,
    next: bool,
    dry_run: bool,
) -> Result<Changes> {
    ruvex_core::paths::reject_symlink(parent)?;
    let dest = parent.join(name);
    ruvex_core::paths::reject_symlink(&dest)?;
    if dest.try_exists()? {
        bail!("feature {name} already exists");
    }
    let index = parent.join("index.ts");
    let update = if next {
        None
    } else {
        if !index.is_file() {
            bail!("React feature registry missing; run ruvex init from the project root");
        }
        let alias = format!("Feature_{}", name.replace('-', "_"));
        Some(insert_module(
            &index,
            &format!("import {alias} from \"./{name}/{class}Feature\";"),
            &format!("{{ id: \"{name}\", Component: {alias} }},"),
        )?)
    };
    let path = relative(root, &dest)?;
    let changes = Changes {
        framework: if next { "Next.js" } else { "React" },
        create: if next {
            vec![
                format!("{path}/page.tsx"),
                format!("{path}/_components/{class}Feature.tsx"),
            ]
        } else {
            vec![format!("{path}/{class}Feature.tsx")]
        },
        edit: if next {
            vec![]
        } else {
            vec![relative(root, &index)?]
        },
        path,
    };
    if dry_run {
        return Ok(changes);
    }
    let update = update
        .map(|contents| write_registration(&index, &contents))
        .transpose()?;
    let staged = tempfile::tempdir_in(parent)?;
    let component_dir = if next {
        fs::write(
            staged.path().join("page.tsx"),
            include_str!("frontend_feature/page.tsx").replace("__Class__", class),
        )?;
        let dir = staged.path().join("_components");
        fs::create_dir(&dir)?;
        dir
    } else {
        staged.path().to_path_buf()
    };
    let title = name.replace('-', " ");
    let template = include_str!("frontend_feature/Feature.tsx")
        .replace("__Class__", class)
        .replace("__Title__", &title);
    let directive = if next { "\"use client\";\n\n" } else { "" };
    fs::write(
        component_dir.join(format!("{class}Feature.tsx")),
        format!("{directive}{template}"),
    )?;
    fs::rename(staged.path(), &dest)?;
    if let Some(update) = update {
        if let Err(error) = update.persist(index) {
            fs::remove_dir_all(dest)?;
            return Err(error.error.into());
        }
    }
    Ok(changes)
}

fn relative(root: &Path, file: &Path) -> Result<String> {
    Ok(file
        .strip_prefix(root)?
        .to_string_lossy()
        .replace('\\', "/"))
}

fn registration(
    file: &Path,
    receiver: &str,
    path: &str,
    symbol: &str,
    import: &str,
) -> Result<String> {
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
    Ok(format!(
        "import {{ createRouter as {symbol} }} from \"{import}\";{nl}{updated}"
    ))
}

fn insert_module(file: &Path, import: &str, statement: &str) -> Result<String> {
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
    Ok(format!("{import}{nl}{updated}"))
}

fn write_registration(file: &Path, contents: &str) -> Result<tempfile::NamedTempFile> {
    let mut temp = tempfile::NamedTempFile::new_in(file.parent().unwrap())?;
    temp.as_file()
        .set_permissions(fs::metadata(file)?.permissions())?;
    temp.write_all(contents.as_bytes())?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

/// Add the React registry beside existing features and a mount inside App's JSX.
pub fn init_react(root: &Path, dry_run: bool) -> Result<Changes> {
    const MOUNT: &str = "{/* ruvex:features */}";
    const IMPORT: &str = "import { features as ruvexFeatures } from \"./features/index\";";
    let package: serde_json::Value = serde_json::from_slice(
        &fs::read(root.join("package.json"))
            .context("run ruvex init from the React project root")?,
    )?;
    if package["dependencies"]["react"].is_null()
        || !package["dependencies"]["next"].is_null()
        || (package["devDependencies"]["vite"].is_null()
            && package["dependencies"]["vite"].is_null())
    {
        bail!("ruvex init supports React Vite TypeScript apps containing src/App.tsx");
    }
    let src = root.join("src");
    let app = src.join("App.tsx");
    let parent = src.join("features");
    let index = parent.join("index.ts");
    ruvex_core::paths::reject_symlink(&app)?;
    ruvex_core::paths::reject_symlink(&index)?;
    let _lock = (!dry_run).then(|| project_lock(&src)).transpose()?;
    let original =
        fs::read_to_string(&app).context("expected src/App.tsx in this React project")?;
    let mut changes = Changes {
        framework: "React",
        path: "src/features".into(),
        create: vec![],
        edit: vec![],
    };
    for alternate in ["index.tsx", "index.js", "index.jsx"] {
        let alternate = parent.join(alternate);
        ruvex_core::paths::reject_symlink(&alternate)?;
        if alternate.try_exists()? {
            bail!(
                "existing feature registry at {}; reconcile it before initialization",
                alternate.display()
            );
        }
    }
    if index.try_exists()? {
        let registry = fs::read_to_string(&index)?;
        let wired = (original.contains(IMPORT) && original.contains("{ruvexFeatures.map("))
            || (original.contains("import { features } from \"./features\";")
                && original.contains("{features.map("));
        if wired
            && registry
                .lines()
                .filter(|line| line.trim() == "// ruvex:modules")
                .count()
                == 1
        {
            return Ok(changes);
        }
        bail!("src/features/index.ts already exists; inspect its exports and App.tsx wiring before initializing");
    }
    if original.contains("ruvexFeatures") {
        bail!("src/App.tsx already uses ruvexFeatures; resolve the name conflict first");
    }
    let explicit = original.lines().any(|line| line.trim() == MOUNT);
    let anchor = if explicit { MOUNT } else { "</main>" };
    let mut matches = original.match_indices(anchor).filter(|(start, _)| {
        let before = &original[..*start];
        let after = &original[*start + anchor.len()..];
        before.rsplit('\n').next().unwrap_or("").trim().is_empty()
            && after.split('\n').next().unwrap_or("").trim().is_empty()
    });
    let (offset, _) = matches
        .next()
        .context("add {/* ruvex:features */} on its own JSX line inside src/App.tsx, then retry")?;
    if matches.next().is_some() {
        bail!("ambiguous mount; place one {{/* ruvex:features */}} JSX marker where features should appear");
    }
    let nl = if original.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let indent = original[..offset].rsplit('\n').next().unwrap_or("");
    let pad = if explicit { "" } else { "  " };
    let mut updated = original.clone();
    let render = format!("{pad}{{ruvexFeatures.map(({{ id, Component }}) => ({nl}{indent}{pad}  <Component key={{id}} />{nl}{indent}{pad}))}}");
    if explicit {
        updated.replace_range(offset..offset + anchor.len(), &render);
    } else {
        updated.insert_str(offset, &format!("{render}{nl}{indent}"));
    }
    // Keep user directives, comments, and imports in their original order.
    if let Some((offset, _)) = updated
        .match_indices("import ")
        .find(|(pos, _)| *pos == 0 || updated[..*pos].ends_with('\n'))
    {
        updated.insert_str(offset, &format!("{IMPORT}{nl}"));
    } else {
        updated.push_str(&format!("{nl}{IMPORT}{nl}"));
    }
    changes.create.push("src/features/index.ts".into());
    changes.edit.push("src/App.tsx".into());
    if dry_run {
        return Ok(changes);
    }
    let replacement = write_registration(&app, &updated)?;
    directory(&parent)?;
    let mut registry = tempfile::NamedTempFile::new_in(&parent)?;
    registry.write_all(b"import type { ComponentType } from \"react\";\n\nexport const features: { id: string; Component: ComponentType }[] = [\n  // ruvex:modules\n];\n")?;
    registry.as_file().sync_all()?;
    if fs::read_to_string(&app)? != original {
        bail!("App.tsx changed during initialization; retry");
    }
    registry.persist_noclobber(&index)?;
    if let Err(error) = replacement.persist(&app) {
        fs::remove_file(index)?;
        return Err(error.error.into());
    }
    Ok(changes)
}

fn insert_registration(source: &str, marker: &str, statement: &str) -> Result<String> {
    let mut lines = source.lines().filter(|line| line.trim() == marker);
    let line = lines
        .next()
        .with_context(|| format!("missing {marker} in feature registry"))?;
    if lines.next().is_some() || source.lines().any(|line| line.trim() == statement) {
        bail!("duplicate registration or ambiguous {marker} in feature registry");
    }
    let nl = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let indent = &line[..line.len() - line.trim_start().len()];
    // Match a complete line so a marker mentioned in a comment or docstring is left alone.
    let mut updated =
        String::with_capacity(source.len() + statement.len() + indent.len() + nl.len());
    for original in source.split_inclusive('\n') {
        if original.trim_end_matches(['\r', '\n']) == line {
            updated.push_str(indent);
            updated.push_str(statement);
            updated.push_str(nl);
        }
        updated.push_str(original);
    }
    Ok(updated)
}

fn install_handler(
    file: &Path,
    original: &str,
    updated: &str,
    dest: &Path,
    source: &str,
) -> Result<()> {
    let replacement = write_registration(file, updated)?;
    let mut handler =
        tempfile::NamedTempFile::new_in(dest.parent().context("missing handler directory")?)?;
    handler.write_all(source.as_bytes())?;
    if fs::read_to_string(file)? != original {
        bail!("feature registry changed; retry generation");
    }
    handler.persist_noclobber(dest)?;
    if let Err(error) = replacement.persist(file) {
        fs::remove_file(dest)?;
        return Err(error.error.into());
    }
    Ok(())
}
