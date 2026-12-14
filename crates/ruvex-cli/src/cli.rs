use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "ruvex",
    version,
    about = "Start building. Skip the boilerplate."
)]
pub struct Cli {
    #[arg(long, global = true, conflicts_with = "verbose")]
    pub quiet: bool,
    #[arg(long, global = true)]
    pub verbose: bool,
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(long, global = true)]
    pub no_interactive: bool,
    #[arg(long, global = true)]
    pub offline: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Generate and register a component in a supported Ruvex project.
    #[command(group(clap::ArgGroup::new("generator").required(true).args(["feature", "subcommand", "module", "service", "command"])))]
    Generate {
        /// Export a public module from a Rust library.
        #[arg(long, value_name = "NAME")]
        module: Option<String>,
        /// Register an HTTP service in a Go service project.
        #[arg(long, value_name = "NAME")]
        service: Option<String>,
        /// Register an IPC command in a Tauri application.
        #[arg(long, value_name = "NAME")]
        command: Option<String>,
        #[arg(long, value_name = "NAME")]
        feature: Option<String>,
        /// Register a subcommand in a Rust, Go or Python CLI starter.
        #[arg(long, value_name = "NAME")]
        subcommand: Option<String>,
        /// Preview file changes without writing them.
        #[arg(long)]
        dry_run: bool,
    },
    /// Initialize feature generation in an existing React Vite TypeScript project.
    Init {
        #[arg(long)]
        dry_run: bool,
    },
    /// Generate a project from an embedded or registered template.
    Create {
        template: Option<String>,
        name: Option<String>,
        #[arg(long, short)]
        output: Option<PathBuf>,
        /// Set up dependencies using the embedded template's native package manager.
        #[arg(long)]
        install: bool,
        /// Replace an existing directory after preserving it in a sibling backup.
        #[arg(long)]
        force: bool,
        /// Fetch a specific public registry template as a verified ZIP.
        #[arg(long, requires = "version")]
        registry: Option<String>,
        #[arg(long, requires = "registry")]
        version: Option<String>,
        /// Pin the expected artifact SHA-256 from an independent trusted source.
        #[arg(long, requires = "registry")]
        sha256: Option<String>,
        /// Verify a local signed template manifest against RUVEX_TEMPLATE_PUBLIC_KEY.
        #[arg(long, requires = "registry")]
        provenance: Option<PathBuf>,
        #[arg(long = "var", visible_alias = "variable", value_name = "KEY=VALUE")]
        vars: Vec<String>,
        /// Ask for individual approval before running each declared hook.
        #[arg(long, conflicts_with = "skip_hooks")]
        run_hooks: bool,
        #[arg(long)]
        skip_hooks: bool,
    },
    /// List built-in and registered templates.
    List,
    /// Search locally, or use --registry for a public registry.
    Search {
        query: String,
        #[arg(long)]
        registry: Option<String>,
    },
    /// Show a template manifest.
    Info { template: String },
    /// Manage local templates.
    Template {
        #[command(subcommand)]
        command: TemplateCommand,
    },
    /// Manage registry connections.
    Registry {
        #[command(subcommand)]
        command: RegistryCommand,
    },
    /// Inspect or reset configuration.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Show installation diagnostics.
    Doctor,
    /// Check a configured update feed without modifying the installation.
    Update {
        /// Install a newer release verified against the locally pinned Ed25519 key.
        #[arg(long, conflicts_with_all = ["download", "sha256"])]
        install: bool,
        /// Save a verified release artifact; never replaces the running executable.
        #[arg(long, requires = "sha256")]
        download: Option<PathBuf>,
        /// Independently obtained SHA-256 for the release artifact.
        #[arg(long, requires = "download")]
        sha256: Option<String>,
    },
    /// Generate shell completions.
    Completion { shell: clap_complete::Shell },
}
#[derive(Subcommand)]
pub enum TemplateCommand {
    Add {
        path: String,
        #[arg(long)]
        reference: Option<String>,
        #[arg(long)]
        pinned: bool,
    },
    List,
    Remove {
        name: String,
    },
    Validate {
        path: PathBuf,
        /// Render into a temporary directory using the template defaults.
        #[arg(long)]
        render: bool,
    },
    Update {
        name: String,
    },
}
#[derive(Subcommand)]
pub enum RegistryCommand {
    /// Register a registry account; password is prompted or read from RUVEX_REGISTRY_PASSWORD.
    Register {
        name: String,
        username: String,
    },
    /// Sign in and print an ephemeral bearer token; credentials are never stored.
    Login {
        name: String,
        username: String,
    },
    /// Revoke the token in RUVEX_REGISTRY_TOKEN.
    Logout {
        name: String,
    },
    List,
    Add {
        name: String,
        url: String,
    },
    Remove {
        name: String,
    },
    Browse {
        name: String,
        #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(1..=100))]
        limit: u32,
        #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u32).range(0..=100_000))]
        offset: u32,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        tag: Option<String>,
    },
    /// Show public registry template metadata.
    Info {
        name: String,
        template: String,
    },
    /// List public versions for a registry template.
    Versions {
        name: String,
        template: String,
        #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(1..=100))]
        limit: u32,
        #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u32).range(0..=100_000))]
        offset: u32,
    },
    /// List categories published by a registry.
    Categories {
        name: String,
    },
    /// Download and verify a registry version as an archive, without extracting it.
    Download {
        name: String,
        template: String,
        version: String,
        #[arg(long)]
        output: PathBuf,
    },
    /// Publish metadata from a JSON file using RUVEX_REGISTRY_TOKEN.
    Publish {
        name: String,
        #[arg(long)]
        file: PathBuf,
    },
    /// Publish a version for an existing template.
    PublishVersion {
        name: String,
        template: String,
        #[arg(long)]
        file: PathBuf,
    },
    /// Report a public template to registry operators.
    Report {
        name: String,
        template: String,
        #[arg(long)]
        file: PathBuf,
    },
}
#[derive(Subcommand)]
pub enum ConfigCommand {
    Show,
    Reset {
        #[arg(long)]
        yes: bool,
    },
}
