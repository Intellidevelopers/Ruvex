# Ruvex

Start building. Skip the boilerplate. Ruvex generates application source, tests and configuration from 20 embedded templates. You can also register a local directory, pin an HTTPS Git template to a commit, or generate from a registry release. Built-in generation works offline and requires no account.

## Install Ruvex 2.0.0

Install the versioned npm package with the following commands:

```sh
npm install --global @intellidevelopers/ruvex@2.0.0
ruvex --version
```

The expected output is `ruvex 2.0.0`. The CLI supports Node.js 18 or newer. Use **Node.js 22 or newer** for the Express project below.

## Modular monolith projects

Run `ruvex generate --feature reports` from the generated project root. Each feature lives under `src/modules/reports/` and registers with the application in the same command.

| Template | What gets registered | How to use it |
| --- | --- | --- |
| Express | Router, controller, service, repository, interface, types, schema and validation | GET or POST /api/v1/reports |
| NestJS | Feature module with a decorated controller and injectable service | GET or POST /api/v1/reports |
| Fastify | Encapsulated plugin with validation, service and repository | GET or POST /api/v1/reports |
| Node CLI | ES module command in the command dispatcher | node src/index.js reports hello |

The generated API collection accepts a JSON object such as `{"name":"Weekly summary"}`. POST returns the record with its ID. GET lists the records created during that app instance. Connect a persistent repository before using these sample collections for durable data.

Use a fresh v2 template for the matching module registry. Existing v1 projects keep their current source layout when the CLI is upgraded. Feature generation refuses to overwrite an existing module.

## Launch the interactive menu

Open a terminal in the directory where you keep your projects and run:

```sh
ruvex
```

Choose **Create a project**, select a template, enter a project name and choose whether to install its dependencies. Choose **Explore local templates** to browse the 20 built-in templates offline. In CI or a redirected terminal, use an explicit command such as the example below.

## Example: generate, test and run an Express API

Start in a directory where `inventory-api` does not already exist. After installing Ruvex, run these commands in your first terminal:

```sh
ruvex create express-api inventory-api --install --no-interactive
cd inventory-api
ruvex generate --feature reports
npm test
npm start
```

Ruvex creates the TypeScript application and installs its dependencies. The test command builds the app and exercises task validation, creation and listing over HTTP. The start command serves the compiled application on port 3000 by default.

Leave the server running. In a second terminal, check the health endpoint:

```sh
node -e "fetch('http://localhost:3000/health').then(r => r.json()).then(console.log)"
```

Expect `{ status: 'ok' }`. You can also open `http://localhost:3000/health` in a browser. Press **Ctrl+C** in the first terminal to stop the server. To continue development, run `npm run dev` inside `inventory-api`.

## Other installation options

Standalone archives include the native executable for Windows, macOS or glibc Linux on x64 and ARM64. Download the archive and matching SHA-256 file for your platform from [GitHub Releases](https://github.com/Intellidevelopers/Ruvex/releases/tag/v2.0.0), verify the digest, extract the executable and add its directory to PATH.

From a source checkout with Rust and the platform linker installed, use `cargo install --locked --path crates/ruvex-cli`. Run `ruvex list --offline` to check the embedded catalog.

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
