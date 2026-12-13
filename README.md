# Ruvex

Start building. Skip the boilerplate. Ruvex generates application source, tests and configuration from 20 embedded templates. You can also register a local directory, pin an HTTPS Git template to a commit, or generate from a registry release. Built-in generation works offline and requires no account.

## Install and verify

From a source checkout with Rust and the platform linker installed:

```sh
cargo install --locked --path crates/ruvex-cli
ruvex --version
ruvex list --offline
```

For a published binary, download the archive and matching SHA-256 file for your operating system and CPU from [GitHub Releases](https://github.com/Intellidevelopers/Ruvex/releases). Compare the digest before extracting the executable into a directory on PATH. Windows archives use ZIP, macOS and glibc Linux archives use tar.gz. Both x64 and ARM64 are release targets.

Once version 1.0.0 is published on npm, users with Node.js 18 or later can install the same CLI with the following commands. The npm distribution bundles the native executables. It runs without Rust or a separate binary download.

```sh
npm install --global @intellidevelopers/ruvex@1.0.0
ruvex --version
```

## Generate your first project

Run `ruvex` in an interactive terminal. Choose a template, give the project a name, answer the template-specific questions and choose whether to install dependencies. For example, this creates an Express application and installs its Node.js dependencies:

```sh
ruvex create express-api inventory-api --install
cd inventory-api
npm test
```

Use the generated README and the CLI's next commands to start the application. If dependency setup fails after generation, the files remain at the reported path. Install the missing language runtime, change to that directory and finish setup there. Python templates use a project-local virtual environment. Tauri requires Node.js, Rust and the platform's desktop build prerequisites.

## Use in CI and production

Pin the Ruvex version in CI. Choose an explicit template ID, project name and output directory. Use JSON for machine-readable output and check the process exit status before reading generated files.

```sh
ruvex create rust-cli inventory-tool --output inventory-tool --offline --no-interactive --json
cd inventory-tool
cargo test
cargo build --release
```

Offline generation writes the project before any ecosystem dependency installation. Populate package caches separately when builds must also run without a network. Commit generated source and applicable lockfiles to the application's repository. Configure application secrets, database connections and deployment settings in that application's environment. Its runtime does not need Ruvex.

For third-party templates, review the template source and pin a Git commit or registry version. The registry checks an artifact's SHA-256 when publishing and the client verifies it at download. Hooks require interactive approval and execute with the current user's permissions. A generated app can be deployed independently of the optional MongoDB-backed template registry.

## Operator and maintainer documentation

- [CLI reference](docs/cli-reference.md) covers creation, configuration, template management and output modes.
- [Installation](docs/installation.md) and [troubleshooting](docs/troubleshooting.md) cover platform setup and recovery.
- [Template authoring](docs/template-authoring.md) and the [manifest specification](docs/manifest-specification.md) describe reusable templates.
- [Registry operations](docs/registry.md), [deployment](docs/deployment.md) and [MongoDB migration](docs/mongodb-migration.md) cover the optional registry service.
- [Publishing to GitHub and npm](docs/npm-release.md) covers release preparation, installation checks and recovery.
- [Requirements and verification](docs/requirements-gap-audit.md) tracks remaining production acceptance work.
- [Contributing](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [changelog](CHANGELOG.md) and [MIT license](LICENSE-MIT) apply to this project.
