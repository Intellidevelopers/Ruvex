use crate::{
    cli::{Cli, Command, ConfigCommand, RegistryCommand, TemplateCommand},
    terminal,
};
use anyhow::{bail, Context, Result};
use clap::CommandFactory;
use include_dir::{include_dir, Dir};
use ruvex_core::config::{Config, Registration, Store};
use ruvex_template::{Kind, Manifest};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Duration,
};

static BUILTINS: Dir<'_> = include_dir!("$RUVEX_BUILTIN_DIR");

struct Source {
    root: PathBuf,
    _temp: Option<tempfile::TempDir>,
}
fn source(name: &str, config: &Config) -> Result<Source> {
    if let Some(registration) = config.templates.get(name) {
        return Ok(Source {
            root: registration.path.clone(),
            _temp: None,
        });
    }
    ruvex_core::paths::slug(name)?;
    let dir = BUILTINS
        .get_dir(name)
        .with_context(|| format!("template '{name}' not found; run `ruvex list`"))?;
    let temp = tempfile::tempdir()?;
    std::fs::create_dir_all(temp.path().join(dir.path()))?;
    dir.extract(temp.path())?;
    let root = temp.path().join(dir.path());
    Ok(Source {
        root,
        _temp: Some(temp),
    })
}
fn catalog(config: &Config) -> Result<Vec<Value>> {
    let mut result = Vec::new();
    for dir in BUILTINS.dirs() {
        let manifest = dir
            .get_file(dir.path().join("ruvex.toml"))
            .context("built-in manifest missing")?;
        let m = Manifest::parse(manifest.contents_utf8().context("invalid UTF-8")?)?;
        result.push(json!({"id":m.template.id,"name":m.template.name,"description":m.template.description,"source":"built-in"}));
    }
    for (id, registration) in &config.templates {
        let m = Manifest::load(&registration.path)?;
        result.push(json!({"id":id,"name":m.template.name,"description":m.template.description,"source":"local"}));
    }
    Ok(result)
}
fn print_catalog(items: &[Value], json_output: bool) -> Result<()> {
    if json_output {
        println!("{}", serde_json::to_string(items)?);
    } else {
        for item in items {
            println!(
                "  {:20} {}",
                item["id"].as_str().unwrap_or(""),
                item["description"].as_str().unwrap_or("")
            );
        }
    }
    Ok(())
}
async fn registry(config: &Config, name: &str, path: &str, query: Option<&str>) -> Result<Value> {
    let params = query.map(|q| ("q", q));
    registry_params(config, name, path, params.as_slice()).await
}
async fn registry_params(
    config: &Config,
    name: &str,
    path: &str,
    params: &[(&str, &str)],
) -> Result<Value> {
    if config.offline {
        bail!("offline mode is enabled; disable it before browsing a registry");
    }
    let base = config.registries.get(name).with_context(|| {
        format!("registry '{name}' is not configured; use `ruvex registry add NAME URL`")
    })?;
    ruvex_registry::public_get_with_params(base, path, params).await
}
async fn registry_post(config: &Config, name: &str, path: &str, file: &Path) -> Result<Value> {
    if config.offline {
        bail!("offline mode prevents registry requests");
    }
    let base = config
        .registries
        .get(name)
        .context("registry not configured; use `ruvex registry add NAME URL`")?;
    ruvex_core::paths::reject_symlink(file)?;
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(file)?
        .take(32 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 32 * 1024 {
        bail!("request JSON exceeds 32 KiB");
    }
    let payload: Value = serde_json::from_slice(&bytes).context("invalid request JSON")?;
    let token = std::env::var("RUVEX_REGISTRY_TOKEN")
        .context("set RUVEX_REGISTRY_TOKEN for authenticated requests")?;
    ruvex_registry::authenticated_post(base, path, &token, &payload).await
}
async fn registry_account(
    config: &Config,
    name: &str,
    username: &str,
    action: &str,
    interactive: bool,
) -> Result<Value> {
    if config.offline {
        bail!("offline mode prevents registry authentication");
    }
    let base = config
        .registries
        .get(name)
        .context("registry not configured")?;
    let password = match std::env::var("RUVEX_REGISTRY_PASSWORD") {
        Ok(password) => password,
        Err(_) if interactive => dialoguer::Password::new()
            .with_prompt("Registry password")
            .interact()?,
        Err(_) => bail!("set RUVEX_REGISTRY_PASSWORD or use an interactive terminal"),
    };
    ruvex_registry::account(base, action, username, &password).await
}
fn show_json_or_text(value: &Value, json_output: bool) -> Result<()> {
    if json_output {
        println!("{}", serde_json::to_string(value)?);
    } else {
        println!("{}", serde_json::to_string_pretty(value)?);
    }
    Ok(())
}
#[derive(Default)]
struct CreateOptions {
    template: Option<String>,
    name: Option<String>,
    output: Option<PathBuf>,
    args: Vec<String>,
    interactive: bool,
    quiet: bool,
    json_output: bool,
    run_hooks: bool,
    install: bool,
    force: bool,
    remote_source: Option<Source>,
}

fn generate(config: &Config, options: CreateOptions) -> Result<()> {
    let CreateOptions {
        template,
        name,
        output,
        args,
        interactive,
        quiet,
        json_output,
        run_hooks,
        force,
        remote_source,
        install,
    } = options;
    let name = if interactive && name.is_none() && template.is_none() {
        Some(terminal::input("What is your project name?", "my-project")?)
    } else {
        name
    };
    let template = match template {
        Some(v) => v,
        None if interactive => {
            let options = catalog(config)?;
            let labels: Vec<String> = options
                .iter()
                .filter_map(|v| v["id"].as_str().map(str::to_owned))
                .collect();
            if labels.is_empty() {
                bail!("no templates available");
            }
            let theme = terminal::theme();
            let titles: Vec<_> = options
                .iter()
                .map(|item| {
                    format!(
                        "{}  ·  {}",
                        item["name"].as_str().unwrap_or_default(),
                        item["id"].as_str().unwrap_or_default()
                    )
                })
                .collect();
            let index = dialoguer::Select::with_theme(&theme)
                .with_prompt("Choose a template")
                .items(&titles)
                .max_length(8)
                .default(
                    labels
                        .iter()
                        .position(|id| id == &config.default_template)
                        .unwrap_or(0),
                )
                .interact()?;
            labels[index].clone()
        }
        None => bail!("provide a template name; run `ruvex list`"),
    };
    let builtin = remote_source.is_none() && !config.templates.contains_key(&template);
    let source = match remote_source {
        Some(source) => source,
        None => source(&template, config)?,
    };
    let manifest = Manifest::load(&source.root)?;
    if manifest.template.id != template {
        bail!("selected template does not match manifest ID");
    }
    if run_hooks && !manifest.hooks.is_empty() && !interactive {
        bail!("hooks require an interactive terminal and individual approval; omit --run-hooks to generate without hooks");
    }
    let name = match name {
        Some(v) => v,
        None if interactive => terminal::input(
            "What is your project name?",
            &manifest.template.default_project_name,
        )?,
        None => bail!("provide a project name"),
    };
    let mut supplied = BTreeMap::new();
    for arg in args {
        let (key, raw) = arg
            .split_once('=')
            .context("variables must use --var KEY=VALUE")?;
        let variable = manifest
            .variables
            .iter()
            .find(|v| v.name == key)
            .with_context(|| format!("unknown variable: {key}"))?;
        if supplied
            .insert(
                key.to_owned(),
                ruvex_template::variables::parse_input(variable, raw)?,
            )
            .is_some()
        {
            bail!("duplicate variable: {key}");
        }
    }
    // CLI overrides win over environment overrides, which win over manifest defaults.
    for variable in &manifest.variables {
        if supplied.contains_key(&variable.name) {
            continue;
        }
        let key = format!("RUVEX_VAR_{}", variable.name.to_ascii_uppercase());
        if let Some(raw) = std::env::var_os(&key) {
            let raw = raw
                .to_str()
                .with_context(|| format!("{key} is not valid Unicode"))?;
            supplied.insert(
                variable.name.clone(),
                ruvex_template::variables::parse_input(variable, raw)
                    .with_context(|| format!("invalid value supplied through {key}"))?,
            );
        }
    }
    if interactive {
        let mut known = BTreeMap::from([("project_name".to_string(), json!(name))]);
        for var in &manifest.variables {
            if !ruvex_template::variables::active(var, &known) {
                continue;
            }
            if !supplied.contains_key(&var.name) {
                let prompt = if var.description.is_empty() {
                    &var.name
                } else {
                    &var.description
                };
                let value = match var.kind {
                    Kind::Boolean | Kind::Confirmation => json!(terminal::confirm(
                        prompt,
                        var.default
                            .as_ref()
                            .and_then(Value::as_bool)
                            .unwrap_or(false)
                    )?),
                    Kind::Select => {
                        let default = var
                            .default
                            .as_ref()
                            .and_then(Value::as_str)
                            .and_then(|v| var.choices.iter().position(|c| c == v))
                            .unwrap_or(0);
                        let selected = dialoguer::Select::with_theme(&terminal::theme())
                            .with_prompt(prompt)
                            .items(&var.choices)
                            .default(default)
                            .interact()?;
                        json!(var.choices[selected])
                    }
                    Kind::Multiselect => {
                        let defaults: Vec<bool> = var
                            .choices
                            .iter()
                            .map(|choice| {
                                var.default.as_ref().and_then(Value::as_array).is_some_and(
                                    |values| {
                                        values
                                            .iter()
                                            .any(|value| value.as_str() == Some(choice.as_str()))
                                    },
                                )
                            })
                            .collect();
                        let selected = dialoguer::MultiSelect::with_theme(&terminal::theme())
                            .with_prompt(prompt)
                            .items(&var.choices)
                            .defaults(&defaults)
                            .interact()?;
                        json!(selected
                            .into_iter()
                            .map(|i| var.choices[i].clone())
                            .collect::<Vec<_>>())
                    }
                    Kind::Password => {
                        json!(dialoguer::Password::new().with_prompt(prompt).interact()?)
                    }
                    _ => {
                        let default = var
                            .default
                            .as_ref()
                            .map(|v| {
                                v.as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| v.to_string())
                            })
                            .unwrap_or_default();
                        let raw = terminal::input(prompt, &default)?;
                        ruvex_template::variables::parse_input(var, &raw)?
                    }
                };
                supplied.insert(var.name.clone(), value);
            }
            if let Some(value) = supplied.get(&var.name).or(var.default.as_ref()) {
                known.insert(var.name.clone(), value.clone());
            }
        }
    }
    let values = ruvex_template::resolve(&manifest, &name, &supplied)?;
    // Validate instructions before committing so a broken instruction cannot report
    // generation failure after a project has already been created.
    let mut steps: Vec<String> = manifest
        .next_steps
        .iter()
        .map(|s| ruvex_template::render(s, &values))
        .collect::<Result<_>>()?;
    let manager = values
        .get("package_manager")
        .and_then(Value::as_str)
        .unwrap_or("npm");
    let setup = if builtin {
        Setup::detect(&source.root)
    } else {
        None
    };
    if install && (setup.is_none() || config.offline) {
        bail!("--install requires an embedded template and online mode");
    }
    let install = install
        || (interactive
            && !config.offline
            && setup.is_some()
            && terminal::confirm("Set up project dependencies now?", true)?);
    let destination = output.unwrap_or_else(|| PathBuf::from(&name));
    let force = if !force && interactive && destination.is_dir() {
        ruvex_core::paths::reject_symlink(&destination)?;
        if !terminal::confirm(
            &format!("Replace {} and retain a backup?", destination.display()),
            false,
        )? {
            bail!("project creation cancelled; existing directory preserved");
        }
        true
    } else {
        force
    };
    let show_stages = interactive && !quiet && !json_output;
    if show_stages {
        eprintln!(
            "\n{} Scaffolding your project…",
            console::style("◇").for_stderr().cyan()
        );
    }
    let result = ruvex_generator::generate_with_options(
        &source.root,
        &destination,
        &values,
        force,
        |stage| {
            if show_stages {
                eprintln!("{} {stage}…", console::style("◇").for_stderr().cyan());
            }
        },
    );
    let generated = result.context("generation failed; check template variables, destination permissions and existing files, then retry")?;
    let absolute = std::fs::canonicalize(&generated.destination)?;
    let display_path = absolute.display().to_string();
    #[cfg(windows)]
    let display_path = if let Some(path) = display_path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{path}")
    } else {
        display_path
            .strip_prefix(r"\\?\")
            .unwrap_or(&display_path)
            .to_owned()
    };
    if install {
        let setup = setup.context("missing setup method")?;
        let label = if matches!(setup, Setup::Npm) {
            manager
        } else {
            setup.label()
        };
        let message = format!("Resolving versions and installing dependencies with {label}…");
        if show_stages {
            eprintln!("{} {message}", console::style("◇").for_stderr().cyan());
        }
        let progress = if show_stages && config.animations {
            let spinner = indicatif::ProgressBar::new_spinner();
            spinner.set_message("Installing dependencies");
            spinner.enable_steady_tick(Duration::from_millis(100));
            Some(spinner)
        } else {
            if !show_stages && !quiet && !json_output {
                eprintln!("{message}");
            }
            None
        };
        let result = setup.run(&absolute, manager);
        if let Some(spinner) = progress {
            spinner.finish_and_clear();
        }
        result.with_context(|| {
            format!(
                "Project created at {display_path}. Dependency setup is incomplete.\nTo finish setup, cd \"{display_path}\" and follow the project README"
            )
        })?;
        steps.retain(|step| {
            !matches!(
                step.as_str(),
                "npm install"
                    | "yarn install"
                    | "go mod tidy"
                    | "python -m pip install -r requirements.txt"
            )
        });
        if matches!(setup, Setup::Python) {
            for step in &mut steps {
                if let Some(args) = step.strip_prefix("python ") {
                    *step = format!("{} {args}", python_path());
                } else if step.starts_with("flask ") || step.starts_with("uvicorn ") {
                    *step = format!("{} -m {step}", python_path());
                }
            }
        }
    }
    if json_output {
        show_json_or_text(
            &json!({"directory":absolute,"backup":generated.backup,"next_steps":steps}),
            true,
        )?;
    } else if !quiet {
        println!(
            "\nProject created: {}\n\nNext steps:\n  cd \"{}\"",
            display_path, display_path
        );
        for step in steps {
            println!("  {step}");
        }
        if let Some(backup) = &generated.backup {
            println!("\nPrevious directory saved at: {}", backup.display());
        }
    }
    if run_hooks && !manifest.hooks.is_empty() {
        for hook in &manifest.hooks {
            println!(
                "\nRequested hook: executable {:?}, arguments {:?}",
                hook.command, hook.args
            );
            let approved = terminal::confirm("Run this hook?", false)?;
            if approved {
                ruvex_hooks::execute(hook, &absolute, true)?;
            }
        }
    }
    Ok(())
}

enum Setup {
    Npm,
    Tauri,
    Cargo,
    Go,
    Python,
}

fn python_path() -> &'static str {
    if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    }
}

impl Setup {
    fn detect(root: &Path) -> Option<Self> {
        if root.join("src-tauri/Cargo.toml").is_file() {
            Some(Self::Tauri)
        } else if root.join("package.json").is_file() {
            Some(Self::Npm)
        } else if root.join("go.mod").is_file() {
            Some(Self::Go)
        } else if root.join("Cargo.toml").is_file() {
            Some(Self::Cargo)
        } else if root.join("requirements.txt").is_file() || root.join("main.py").is_file() {
            Some(Self::Python)
        } else {
            None
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Cargo => "Cargo",
            Self::Go => "Go",
            Self::Python => "venv",
            Self::Tauri => "npm and Cargo",
        }
    }

    fn run(&self, directory: &Path, manager: &str) -> Result<()> {
        let invoke = |program: &Path, args: &[&str]| -> Result<()> {
            let output = std::process::Command::new(program)
                .args(args)
                .current_dir(directory)
                .output()
                .with_context(|| format!("could not run {}", program.display()))?;
            if !output.status.success() {
                bail!(
                    "{} {} failed: {}",
                    program.display(),
                    args.join(" "),
                    String::from_utf8_lossy(&output.stderr).trim()
                );
            }
            Ok(())
        };
        match self {
            Self::Npm if manager == "yarn" => install_yarn(directory),
            Self::Npm => install_dependencies(directory),
            Self::Tauri => {
                install_dependencies(directory)?;
                invoke(
                    Path::new("cargo"),
                    &["fetch", "--manifest-path", "src-tauri/Cargo.toml"],
                )
            }
            Self::Go => invoke(Path::new("go"), &["mod", "tidy"]),
            Self::Cargo => invoke(Path::new("cargo"), &["fetch"]),
            Self::Python => {
                let candidates: &[(&str, &[&str])] = if cfg!(windows) {
                    &[("py", &["-3"]), ("python", &[]), ("python3", &[])]
                } else {
                    &[("python3", &[]), ("python", &[])]
                };
                let (program, prefix) = candidates.iter().find(|(program, prefix)| {
                    std::process::Command::new(program).args(*prefix)
                        .args(["-I", "-c", "import sys, venv; sys.exit(sys.version_info.major != 3)"])
                        .output().is_ok_and(|output| output.status.success())
                }).context("Install Python 3 with venv support, then run python -m venv .venv inside the generated project")?;
                let mut args = prefix.to_vec();
                args.extend(["-m", "venv", ".venv"]);
                invoke(Path::new(program), &args)?;
                if directory.join("requirements.txt").is_file() {
                    invoke(
                        &directory.join(python_path()),
                        &["-m", "pip", "install", "-r", "requirements.txt"],
                    )?;
                }
                Ok(())
            }
        }
    }
}

fn install_yarn(directory: &Path) -> Result<()> {
    #[cfg(windows)]
    let mut command = {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let entry = std::env::split_paths(&path)
            .filter(|dir| dir.is_absolute())
            .flat_map(|dir| {
                [
                    dir.join("node_modules/yarn/bin/yarn.js"),
                    dir.join("node_modules/corepack/dist/yarn.js"),
                ]
            })
            .find(|path| path.is_file())
            .context("install Yarn or enable Corepack, then run yarn install in the project")?;
        let mut cmd = std::process::Command::new("node");
        cmd.arg(entry);
        cmd
    };
    #[cfg(not(windows))]
    let mut command = std::process::Command::new("yarn");
    let output = command
        .arg("install")
        .current_dir(directory)
        .output()
        .context("cannot start Yarn; install it and run yarn install in the generated project")?;
    if !output.status.success() {
        bail!(
            "yarn install failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

fn install_dependencies(directory: &Path) -> Result<()> {
    #[cfg(windows)]
    let mut npm = {
        // Invoke npm through Node directly to avoid shell interpretation on Windows.
        let path = std::env::var_os("PATH").unwrap_or_default();
        let node = std::env::split_paths(&path)
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join("node.exe"))
            .find(|p| {
                p.is_file()
                    && p.parent()
                        .unwrap_or(Path::new(""))
                        .join("node_modules/npm/bin/npm-cli.js")
                        .is_file()
            })
            .context("install Node.js with npm and add it to PATH")?;
        let mut cmd = std::process::Command::new(&node);
        cmd.arg(
            node.parent()
                .context("invalid node path")?
                .join("node_modules/npm/bin/npm-cli.js"),
        );
        cmd
    };
    #[cfg(not(windows))]
    let mut npm = std::process::Command::new("npm");
    let output = npm
        .current_dir(directory)
        .args(["install", "--no-audit", "--no-fund"])
        .output()
        .context("could not start npm")?;
    if !output.status.success() {
        bail!(
            "npm install failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

pub async fn run(args: Cli) -> Result<()> {
    let store = Store::discover()?;
    let mut config = store.load()?;
    let cache_dir = config
        .cache_dir
        .clone()
        .unwrap_or_else(|| store.cache_dir.clone());
    let snapshot_dir = config
        .template_dir
        .clone()
        .unwrap_or_else(|| cache_dir.join("git"));
    if args.offline {
        config.offline = true;
    }
    console::set_colors_enabled(
        config.color && !args.json && std::env::var_os("NO_COLOR").is_none(),
    );
    let interactive = terminal::interactive(args.no_interactive || args.json || args.quiet);
    match args.command {
        None if interactive => {
            terminal::banner(!config.onboarding_complete);
            if !config.onboarding_complete {
                store.update(|c| {
                    c.onboarding_complete = true;
                    Ok(())
                })?;
            }
            match terminal::menu(&[
                "Create a project",
                "Explore local templates",
                "Search templates",
                "Browse a public registry",
                "Configure Ruvex",
                "Exit",
            ])? {
                0 => {
                    generate(
                        &config,
                        CreateOptions {
                            interactive: true,
                            ..Default::default()
                        },
                    )?;
                }
                1 => print_catalog(&catalog(&config)?, false)?,
                2 => {
                    let query = terminal::input("Search", "")?.to_lowercase();
                    let items: Vec<_> = catalog(&config)?
                        .into_iter()
                        .filter(|v| v.to_string().to_lowercase().contains(&query))
                        .collect();
                    print_catalog(&items, false)?;
                }
                3 => {
                    let name = terminal::input(
                        "Registry name (configure with ruvex registry add)",
                        "default",
                    )?;
                    match registry(&config, &name, "api/v1/templates", None).await {
                        Ok(v) => show_json_or_text(&v, false)?,
                        Err(e) => eprintln!("{e:#}"),
                    }
                }
                4 => {
                    let offline = terminal::confirm("Work offline by default?", config.offline)?;
                    let color = terminal::confirm("Enable terminal colors?", config.color)?;
                    let animations =
                        terminal::confirm("Enable progress animation?", config.animations)?;
                    store.update(|c| {
                        c.offline = offline;
                        c.color = color;
                        c.animations = animations;
                        Ok(())
                    })?;
                }
                _ => (),
            }
        }
        None => {
            if args.json {
                println!(
                    "{}",
                    json!({"usage":"ruvex <COMMAND>","help":"ruvex --help","quick_start":["ruvex list","ruvex create rust-cli my-project"]})
                );
            } else if !args.quiet {
                println!("RUVEX {} — Start building. Skip the boilerplate.\nUsage: ruvex <COMMAND>\nQuick start: ruvex list | ruvex create rust-cli my-project\nRun ruvex --help for all commands.", env!("CARGO_PKG_VERSION"));
            }
        }
        Some(command @ (Command::Generate { .. } | Command::Init { .. })) => {
            let root = std::env::current_dir()?;
            let (changes, dry_run, feature) = match command {
                Command::Generate {
                    module: Some(name),
                    dry_run,
                    ..
                } => (
                    crate::feature::component::Kind::Module.generate(&root, &name, dry_run)?,
                    dry_run,
                    Some(name),
                ),
                Command::Generate {
                    service: Some(name),
                    dry_run,
                    ..
                } => (
                    crate::feature::component::Kind::Service.generate(&root, &name, dry_run)?,
                    dry_run,
                    Some(name),
                ),
                Command::Generate {
                    command: Some(name),
                    dry_run,
                    ..
                } => (
                    crate::feature::component::Kind::Command.generate(&root, &name, dry_run)?,
                    dry_run,
                    Some(name),
                ),
                Command::Generate {
                    subcommand: Some(name),
                    dry_run,
                    ..
                } => (
                    crate::feature::create_subcommand(&root, &name, dry_run)?,
                    dry_run,
                    Some(name),
                ),
                Command::Generate {
                    feature: Some(feature),
                    dry_run,
                    ..
                } => (
                    crate::feature::create_feature(&root, &feature, dry_run)?,
                    dry_run,
                    Some(feature),
                ),
                Command::Init { dry_run } => {
                    (crate::feature::init_react(&root, dry_run)?, dry_run, None)
                }
                _ => unreachable!(),
            };
            if args.json {
                let mut output = json!({"framework":changes.framework, "path":changes.path, "create":changes.create, "edit":changes.edit});
                output["dry_run"] = json!(dry_run);
                if let Some(name) = feature {
                    output["feature"] = json!(name);
                }
                println!("{output}");
            } else if !args.quiet {
                if dry_run {
                    println!("{} preview", changes.framework);
                    for file in &changes.create {
                        println!("Create {file}");
                    }
                    for file in &changes.edit {
                        println!("Edit   {file}");
                    }
                } else if feature.is_some() {
                    println!("Created {}", changes.path);
                } else if !changes.create.is_empty() {
                    println!("Initialized React feature generation");
                }
                if changes.create.is_empty() && changes.edit.is_empty() {
                    println!("Already initialized");
                }
            }
        }
        Some(Command::List)
        | Some(Command::Template {
            command: TemplateCommand::List,
        }) => print_catalog(&catalog(&config)?, args.json)?,
        Some(Command::Create {
            template,
            name,
            output,
            force,
            install,
            registry: registry_name,
            version,
            sha256,
            provenance,
            vars,
            run_hooks,
            skip_hooks: _,
        }) => {
            let remote = if let Some(registry_name) = registry_name {
                let id = template
                    .as_deref()
                    .context("registry creation requires a template ID")?;
                ruvex_core::paths::slug(id)?;
                let version = version
                    .as_deref()
                    .context("registry creation requires --version")?;
                let versions = registry_params(
                    &config,
                    &registry_name,
                    &format!("api/v1/templates/{id}/versions"),
                    &[("version", version)],
                )
                .await?;
                let entry = versions
                    .as_array()
                    .context("invalid registry version response")?
                    .iter()
                    .find(|v| v["version"].as_str() == Some(version))
                    .context("registry version not found")?;
                let url = entry["source_url"]
                    .as_str()
                    .context("registry version lacks source URL")?;
                let checksum = entry["checksum"]
                    .as_str()
                    .context("registry version lacks checksum")?;
                if let Some(path) = provenance {
                    use std::io::Read;
                    ruvex_core::paths::reject_symlink(&path)?;
                    let mut bytes = Vec::new();
                    std::fs::File::open(path)?
                        .take(32_769)
                        .read_to_end(&mut bytes)?;
                    if bytes.len() > 32_768 {
                        bail!("template provenance envelope is too large");
                    }
                    let key = std::env::var("RUVEX_TEMPLATE_PUBLIC_KEY")
                        .context("set RUVEX_TEMPLATE_PUBLIC_KEY to the trusted publisher key")?;
                    let artifact =
                        ruvex_registry::provenance::verify(serde_json::from_slice(&bytes)?, &key)?;
                    if artifact.purpose != "ruvex-template-v1"
                        || artifact.identity != id
                        || artifact.version != version
                        || artifact.target != "template-zip"
                        || artifact.url != url
                        || artifact.sha256 != checksum
                    {
                        bail!("signed template provenance does not match registry metadata");
                    }
                }
                if let Some(expected) = sha256.as_deref() {
                    if expected.len() != 64
                        || !expected
                            .bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    {
                        bail!("--sha256 must be a lowercase SHA-256 digest");
                    }
                    if expected != checksum {
                        bail!("registry artifact checksum does not match the independently supplied --sha256; download cancelled");
                    }
                }
                let temp = tempfile::tempdir()?;
                let archive = temp.path().join("artifact.zip");
                ruvex_registry::download(url, checksum, &archive).await?;
                let root = temp.path().join("template");
                std::fs::create_dir(&root)?;
                ruvex_registry::extract_zip(&archive, &root)?;
                Some(Source {
                    root,
                    _temp: Some(temp),
                })
            } else {
                None
            };
            generate(
                &config,
                CreateOptions {
                    template,
                    name,
                    output,
                    args: vars,
                    interactive,
                    quiet: args.quiet,
                    json_output: args.json,
                    run_hooks,
                    force,
                    remote_source: remote,
                    install,
                },
            )?;
        }
        Some(Command::Info { template }) => {
            let src = source(&template, &config)?;
            show_json_or_text(
                &serde_json::to_value(Manifest::load(&src.root)?)?,
                args.json,
            )?;
        }
        Some(Command::Search {
            query,
            registry: target,
        }) => {
            if let Some(target) = target {
                let value = registry(&config, &target, "api/v1/search", Some(&query)).await?;
                show_json_or_text(&value, args.json)?;
            } else {
                let items: Vec<_> = catalog(&config)?
                    .into_iter()
                    .filter(|v| v.to_string().to_lowercase().contains(&query.to_lowercase()))
                    .collect();
                print_catalog(&items, args.json)?;
            }
        }
        Some(Command::Template { command }) => match command {
            TemplateCommand::Validate { path, render } => {
                let m = Manifest::load(&path)?;
                if render {
                    let values = ruvex_template::resolve(
                        &m,
                        &m.template.default_project_name,
                        &BTreeMap::new(),
                    )?;
                    for step in &m.next_steps {
                        ruvex_template::render(step, &values)?;
                    }
                    let scratch = tempfile::tempdir()?;
                    ruvex_generator::generate(&path, &scratch.path().join("project"), &values)?;
                }
                if !args.quiet {
                    show_json_or_text(
                        &json!({"valid":true,"id":m.template.id,"rendered":render}),
                        args.json,
                    )?;
                }
            }
            TemplateCommand::Add {
                path,
                reference,
                pinned,
            } => {
                let (path, remote, revision) = if path.starts_with("https://") {
                    if config.offline {
                        bail!("offline mode prevents cloning remote templates");
                    }
                    let snapshot =
                        ruvex_git::clone_snapshot(&path, reference.as_deref(), &snapshot_dir)?;
                    (snapshot.root, Some(path), Some(snapshot.revision))
                } else {
                    if reference.is_some() || pinned {
                        bail!("--reference and --pinned apply only to Git templates");
                    }
                    (std::fs::canonicalize(path)?, None, None)
                };
                let m = Manifest::load(&path)?;
                let id = m.template.id;
                if BUILTINS.get_dir(&id).is_some() {
                    bail!("cannot shadow a built-in template");
                }
                store.update(|c| {
                    if c.templates.contains_key(&id) {
                        return Err(ruvex_core::invalid("template already registered"));
                    }
                    c.templates.insert(
                        id.clone(),
                        Registration {
                            path,
                            source: remote,
                            reference,
                            pinned,
                            revision,
                        },
                    );
                    Ok(())
                })?;
                if !args.quiet {
                    show_json_or_text(&json!({"registered":id}), args.json)?;
                }
            }
            TemplateCommand::Remove { name } => {
                store.update(|c| {
                    if c.templates.remove(&name).is_none() {
                        return Err(ruvex_core::invalid("template not registered"));
                    }
                    Ok(())
                })?;
                if !args.quiet {
                    show_json_or_text(&json!({"removed":name}), args.json)?;
                }
            }
            TemplateCommand::Update { name } => {
                if config.offline {
                    bail!("offline mode prevents updating remote templates");
                }
                let registration = config
                    .templates
                    .get(&name)
                    .context("template not registered")?;
                if registration.pinned {
                    bail!("pinned templates are not updated; add a new registration to change the revision");
                }
                let remote = registration
                    .source
                    .as_ref()
                    .context("local templates do not need Git updates")?;
                let snapshot = ruvex_git::clone_snapshot(
                    remote,
                    registration.reference.as_deref(),
                    &snapshot_dir,
                )?;
                let m = Manifest::load(&snapshot.root)?;
                if m.template.id != name {
                    bail!("updated template ID changed; existing registration preserved");
                }
                let old_revision = registration.revision.clone();
                store.update(|c| {
                    let entry = c
                        .templates
                        .get_mut(&name)
                        .ok_or_else(|| ruvex_core::invalid("registration no longer exists"))?;
                    if entry.revision != old_revision || entry.pinned {
                        return Err(ruvex_core::invalid(
                            "registration changed concurrently; retry",
                        ));
                    }
                    entry.path = snapshot.root;
                    entry.revision = Some(snapshot.revision);
                    Ok(())
                })?;
                if !args.quiet {
                    show_json_or_text(&json!({"updated":name}), args.json)?;
                }
            }
            TemplateCommand::List => unreachable!(),
        },
        Some(Command::Registry { command }) => match command {
            RegistryCommand::Register { name, username } => {
                let result =
                    registry_account(&config, &name, &username, "register", interactive).await?;
                if !args.quiet {
                    show_json_or_text(&result, args.json)?;
                }
            }
            RegistryCommand::Login { name, username } => {
                let result =
                    registry_account(&config, &name, &username, "login", interactive).await?;
                // The token is returned to the caller and is never stored.
                show_json_or_text(&result, args.json)?;
            }
            RegistryCommand::Logout { name } => {
                if config.offline {
                    bail!("offline mode prevents registry logout");
                }
                let base = config
                    .registries
                    .get(&name)
                    .context("registry not configured")?;
                let token =
                    std::env::var("RUVEX_REGISTRY_TOKEN").context("set RUVEX_REGISTRY_TOKEN")?;
                let result = ruvex_registry::authenticated_post(
                    base,
                    "api/v1/auth/logout",
                    &token,
                    &json!({}),
                )
                .await?;
                if !args.quiet {
                    show_json_or_text(&result, args.json)?;
                }
            }
            RegistryCommand::List => {
                show_json_or_text(&serde_json::to_value(&config.registries)?, args.json)?
            }
            RegistryCommand::Add { name, url } => {
                ruvex_core::paths::slug(&name)?;
                ruvex_core::paths::registry_url(&url)?;
                store.update(|c| {
                    c.registries.insert(name.clone(), url);
                    Ok(())
                })?;
                if !args.quiet {
                    show_json_or_text(&json!({"added":name}), args.json)?;
                }
            }
            RegistryCommand::Remove { name } => {
                store.update(|c| {
                    if c.registries.remove(&name).is_none() {
                        return Err(ruvex_core::invalid("registry not found"));
                    }
                    Ok(())
                })?;
                if !args.quiet {
                    show_json_or_text(&json!({"removed":name}), args.json)?;
                }
            }
            RegistryCommand::Browse {
                name,
                limit,
                offset,
                category,
                tag,
            } => {
                if config.offline {
                    bail!("offline mode prevents registry requests");
                }
                let base = config
                    .registries
                    .get(&name)
                    .context("registry not configured; use ruvex registry add")?;
                let limit = limit.to_string();
                let offset = offset.to_string();
                let mut params = vec![("limit", limit.as_str()), ("offset", offset.as_str())];
                if let Some(category) = category.as_deref() {
                    params.push(("category", category));
                }
                if let Some(tag) = tag.as_deref() {
                    params.push(("tag", tag));
                }
                let result =
                    ruvex_registry::public_get_with_params(base, "api/v1/templates", &params)
                        .await?;
                if !args.quiet {
                    show_json_or_text(&result, args.json)?;
                }
            }
            RegistryCommand::Info { name, template } => {
                ruvex_core::paths::slug(&template)?;
                show_json_or_text(
                    &registry(
                        &config,
                        &name,
                        &format!("api/v1/templates/{template}"),
                        None,
                    )
                    .await?,
                    args.json,
                )?;
            }
            RegistryCommand::Versions {
                name,
                template,
                limit,
                offset,
            } => {
                ruvex_core::paths::slug(&template)?;
                show_json_or_text(
                    &registry_params(
                        &config,
                        &name,
                        &format!("api/v1/templates/{template}/versions"),
                        &[
                            ("limit", &limit.to_string()),
                            ("offset", &offset.to_string()),
                        ],
                    )
                    .await?,
                    args.json,
                )?;
            }
            RegistryCommand::Categories { name } => show_json_or_text(
                &registry(&config, &name, "api/v1/categories", None).await?,
                args.json,
            )?,
            RegistryCommand::Download {
                name,
                template,
                version,
                output,
            } => {
                ruvex_core::paths::slug(&template)?;
                let versions = registry_params(
                    &config,
                    &name,
                    &format!("api/v1/templates/{template}/versions"),
                    &[("version", &version)],
                )
                .await?;
                let entry = versions
                    .as_array()
                    .context("invalid registry versions response")?
                    .iter()
                    .find(|item| item["version"].as_str() == Some(&version))
                    .context("version not found in registry")?;
                let url = entry["source_url"]
                    .as_str()
                    .context("registry version lacks source URL")?;
                let checksum = entry["checksum"]
                    .as_str()
                    .context("registry version lacks checksum")?;
                let size = ruvex_registry::download(url, checksum, &output).await?;
                if !args.quiet {
                    show_json_or_text(
                        &json!({"verified":true,"path":output,"bytes":size,"sha256":checksum}),
                        args.json,
                    )?;
                }
            }
            RegistryCommand::Publish { name, file } => {
                let result = registry_post(&config, &name, "api/v1/templates", &file).await?;
                if !args.quiet {
                    show_json_or_text(&result, args.json)?;
                }
            }
            RegistryCommand::PublishVersion {
                name,
                template,
                file,
            } => {
                ruvex_core::paths::slug(&template)?;
                let result = registry_post(
                    &config,
                    &name,
                    &format!("api/v1/templates/{template}/versions"),
                    &file,
                )
                .await?;
                if !args.quiet {
                    show_json_or_text(&result, args.json)?;
                }
            }
            RegistryCommand::Report {
                name,
                template,
                file,
            } => {
                ruvex_core::paths::slug(&template)?;
                let result = registry_post(
                    &config,
                    &name,
                    &format!("api/v1/templates/{template}/report"),
                    &file,
                )
                .await?;
                if !args.quiet {
                    show_json_or_text(&result, args.json)?;
                }
            }
        },
        Some(Command::Config { command }) => match command {
            ConfigCommand::Show => show_json_or_text(&serde_json::to_value(config)?, args.json)?,
            ConfigCommand::Reset { yes } => {
                if !yes
                    && (!interactive
                        || !terminal::confirm(
                            "Reset all Ruvex preferences and registrations?",
                            false,
                        )?)
                {
                    bail!("configuration reset cancelled; use --yes for non-interactive reset");
                }
                store.update(|c| {
                    *c = Config::default();
                    Ok(())
                })?;
                if !args.quiet {
                    show_json_or_text(&json!({"reset":true}), args.json)?;
                }
            }
        },
        Some(Command::Doctor) => {
            let mut probes = tokio::task::JoinSet::new();
            for tool in ["git", "cargo", "node", "python", "go"] {
                probes.spawn(async move {
                    let mut command = tokio::process::Command::new(tool);
                    command
                        .arg(if tool == "go" { "version" } else { "--version" })
                        .kill_on_drop(true);
                    let available = tokio::time::timeout(Duration::from_secs(3), command.output())
                        .await
                        .is_ok_and(|result| result.is_ok_and(|output| output.status.success()));
                    (tool, available)
                });
            }
            let mut tools = BTreeMap::new();
            while let Some(probe) = probes.join_next().await {
                let (tool, available) = probe?;
                tools.insert(tool, available);
            }
            let cache_status = match std::fs::symlink_metadata(&cache_dir) {
                Ok(metadata)
                    if metadata.is_dir()
                        && ruvex_core::paths::reject_symlink(&cache_dir).is_ok() =>
                {
                    "directory"
                }
                Ok(_) => "invalid",
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => "not_created",
                Err(_) => "unreadable",
            };
            let mut registry_health = BTreeMap::new();
            for (name, base) in &config.registries {
                let status = if config.offline {
                    "skipped_offline"
                } else {
                    match tokio::time::timeout(
                        Duration::from_secs(3),
                        ruvex_registry::public_get(base, "api/v1/health", None),
                    )
                    .await
                    {
                        Ok(Ok(body)) if body["status"] == "ok" => "healthy",
                        Ok(Ok(_)) => "unexpected_response",
                        Ok(Err(_)) => "unavailable",
                        Err(_) => "timeout",
                    }
                };
                registry_health.insert(name, status);
            }
            if !args.quiet {
                show_json_or_text(
                    &json!({"version":env!("CARGO_PKG_VERSION"),"config":store.file(),"config_valid":true,"git_available":tools["git"],"toolchains":tools,"cache":cache_dir,"template_directory":snapshot_dir,"cache_status":cache_status,"registries":config.registries.len(),"registry_health":registry_health,"offline":config.offline}),
                    args.json,
                )?;
            }
        }
        Some(Command::Update {
            download,
            sha256,
            install,
        }) => {
            if config.offline {
                bail!("offline mode prevents update checks");
            }
            let base = config
                .update_url
                .as_deref()
                .context("no update feed configured; set update_url in config.toml")?;
            let current = semver::Version::parse(env!("CARGO_PKG_VERSION"))?;
            if install {
                let (version, backup) = crate::updater::install(base, &current).await?;
                if !args.quiet || args.json {
                    show_json_or_text(
                        &json!({"installed":true,"version":version.to_string(),"backup":backup}),
                        args.json,
                    )?;
                }
                return Ok(());
            }
            let feed = ruvex_registry::public_get(base, "latest.json", None)
                .await
                .context("update check failed")?;
            let latest = feed
                .get("version")
                .and_then(Value::as_str)
                .context("update feed requires a version string")?;
            let latest = semver::Version::parse(latest).context("invalid update feed version")?;
            if let Some(path) = download {
                let url = feed
                    .get("artifact_url")
                    .and_then(Value::as_str)
                    .context("update feed requires artifact_url for downloads")?;
                let expected = sha256
                    .as_deref()
                    .context("an independent SHA-256 is required")?;
                let bytes = ruvex_registry::download(url, expected, &path).await?;
                if !args.quiet {
                    show_json_or_text(
                        &json!({"current":current.to_string(),"latest":latest.to_string(),"downloaded":path,"bytes":bytes,"sha256":expected,"installed":false}),
                        args.json,
                    )?;
                }
            } else if !args.quiet {
                show_json_or_text(
                    &json!({"current":current.to_string(),"latest":latest.to_string(),"update_available":latest > current}),
                    args.json,
                )?;
            }
        }
        Some(Command::Completion { shell }) => {
            clap_complete::generate(shell, &mut Cli::command(), "ruvex", &mut std::io::stdout())
        }
    }
    Ok(())
}
