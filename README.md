# Ruvex

Start building. Skip the boilerplate. Ruvex generates application source, tests and configuration from 20 embedded templates. You can also register a local directory, pin an HTTPS Git template to a commit, or generate from a registry release. Built-in generation works offline and requires no account.

## Install Ruvex 2.0.0

Install the versioned npm package with the following commands:

```sh
npm install --global @intellidevelopers/ruvex@2.0.0
ruvex --version
```

The expected output is `ruvex 2.0.0`. The CLI supports Node.js 18 or newer. Use **Node.js 22 or newer** for the Express project below.

## Built-in templates

Use the template ID with `ruvex create <template-id> <project-name>`. For example, `ruvex create go-cli inventory-tool --offline` generates a Go command-line project. Run `ruvex list --offline` to see the catalog in your terminal.

| Template ID | Language | Project |
| --- | --- | --- |
| `actix-api` | Rust | Actix API |
| `axum-api` | Rust | Axum API |
| `django-app` | Python | Django application |
| `echo-api` | Go | Echo API |
| `express-api` | TypeScript | Express API |
| `fastapi-api` | Python | FastAPI API |
| `fastify-api` | TypeScript | Fastify API |
| `fiber-api` | Go | Fiber API |
| `flask-api` | Python | Flask API |
| `gin-api` | Go | Gin API |
| `go-cli` | Go | Go CLI |
| `go-service` | Go | Go service |
| `nestjs-api` | TypeScript | NestJS API |
| `nextjs-app` | TypeScript | Next.js application |
| `node-cli` | JavaScript | Node.js CLI |
| `python-cli` | Python | Python CLI |
| `react-app` | TypeScript | React application |
| `rust-cli` | Rust | Rust CLI |
| `rust-library` | Rust | Rust library |
| `tauri-app` | Rust | Tauri application |

## Modular monolith projects

Run `ruvex generate --feature reports` from the generated project root. Each backend or CLI feature lives under `src/modules/reports/` and registers with the application in the same command.

| Template | What gets registered | How to use it |
| --- | --- | --- |
| Express | Router, controller, service, repository, interface, types, schema and validation | GET or POST /api/v1/reports |
| NestJS | Feature module with a decorated controller and injectable service | GET or POST /api/v1/reports |
| Fastify | Encapsulated plugin with validation, service and repository | GET or POST /api/v1/reports |
| Node CLI | ES module command in the command dispatcher | node src/index.js reports hello |

The development build also supports frontend features. In a fresh `react-app`, the command adds a component under `src/features/reports/` and renders it on the home screen. In a `nextjs-app`, it creates an App Router page at `/reports` with a colocated interactive client component. These frontend generators are newer than the published 2.0.0 package.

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

## Adopt feature generation in an existing React app

With the development CLI, run these commands from the root of a Vite TypeScript React app, including one created with Ruvex 2.0.0:

```sh
ruvex init --dry-run
ruvex init
ruvex generate --feature reports --dry-run
ruvex generate --feature reports
npm run build
```

Initialization creates `src/features/index.ts` and mounts the registered components inside the existing `src/App.tsx`. It preserves the starter counter, your existing components, and other project files. By default the mount goes before a single standalone `</main>`. For a custom layout, place `{/* ruvex:features */}` on its own JSX line at the desired position before running init. A second initialization recognizes the wiring. If a custom registry conflicts, Ruvex reports it for review.

Feature previews work across all twenty supported templates. They report the framework, files to create and registration files to edit, and surface generation conflicts. Use `--json` for machine-readable paths. Previewing does not write project files.

## Python feature generation

From a fresh Python project created with the development CLI, preview and register a feature:

```sh
ruvex generate --feature daily-report --dry-run
ruvex generate --feature daily-report
```

| Template | Python package | Registration |
| --- | --- | --- |
| FastAPI | `api/routers/daily_report/` | An APIRouter included by the main router |
| Django | `apps/daily_report/` | An installed Django app with its own AppConfig, views and URLconf |
| Flask | `api/blueprints/daily_report/` | A blueprint registered by the application factory |

Start the server with the command in its README. Request `GET /api/v1/daily-report/preview?title=Weekly+Summary` for a JSON title and slug. The preview is stateless. Dashes remain in the URL and become underscores in the Python import path. Each feature owns its request handler and service. The starter health and quote endpoints stay available. The generator requires the registry in the updated starter and rejects existing feature directories. Use `--dry-run --json` to inspect its file changes.

## Go API features

From a fresh `gin-api`, `echo-api`, or `fiber-api` project created with the development CLI:

```sh
ruvex generate --feature daily-report --dry-run
ruvex generate --feature daily-report
go test ./...
go run .
```

Each starter registers its health and slug handlers from `internal/features/core/`. A new feature gets its own Go package with route handlers, a service and a service test. For `daily-report`, the package is `internal/features/dailyreport/`. Ruvex reads the import path from your project's `go.mod` and registers the package in `internal/api/router.go` using a Gin router group, Echo v4 group, or Fiber v2 router.

Request `GET /api/v1/daily-report/preview?title=Weekly+Summary` on the running server. The example returns `{"title":"Weekly Summary","slug":"weekly-summary"}` without storing data. Dashes are preserved in URLs and removed from package names. A conflicting package name stops generation. Use `--dry-run --json` to preview created and edited files. The updated starter registry is required.

## Rust API features

Inside an Axum or Actix Web app created with the development CLI, preview and register a feature:

```sh
ruvex generate --feature daily-report --dry-run
ruvex generate --feature daily-report
cargo test
cargo run
```

In a second terminal, run `curl "http://127.0.0.1:3000/api/v1/daily-report/preview?title=Weekly+Summary"`. Expect `{"title":"Weekly Summary","slug":"weekly-summary"}`. The starter also provides `/api/v1/example/preview` with the same query.

Edit `src/features/feature_daily_report.rs` to implement your domain handlers. Axum nests a `Router` under the feature prefix. Actix Web mounts a `web::scope` and configures it with `web::ServiceConfig`. Both register modules in `src/features/mod.rs`. Keep the two Ruvex marker comments there for future generation. Older starters without this registry require manual integration.

## Generate CLI subcommands

From the root of a fresh `rust-cli`, `go-cli`, or `python-cli` app built with the development CLI, preview a change and then apply it:

```sh
ruvex generate --subcommand daily-report --dry-run --json
ruvex generate --subcommand daily-report
```

The command creates a handler and registers it in the starter's command list. Run it with the native toolchain:

| Starter | Try the new command | Handler to customize |
| --- | --- | --- |
| Rust | `cargo run -- daily-report Ada` | `src/commands/cmd_daily_report.rs` |
| Go | `go run . daily-report -name Ada` | `cmd_daily_report_command.go` |
| Python | `python main.py daily-report Ada` | `commands/cmd_daily_report.py` |

The generated handler prints `Hello, Ada!` until you replace its greeting with your command logic. Run the app with `--help` to list registered commands. Keep the registration markers when editing the starter. Projects generated before the command registry was introduced require manual integration.

## Library modules, Go services and Tauri commands

Run the generator from the root of an app created with the development CLI. Each command accepts `--dry-run --json` to preview the handler and registry paths before writing.

| Starter | Generate | Use the result |
| --- | --- | --- |
| `rust-library` | `ruvex generate --module daily-report` | Call `modules::daily_report::greet("Ada")` via the library crate. |
| `go-service` | `ruvex generate --service daily-report` | Run `go run .` and request `GET /api/v1/daily-report`. |
| `tauri-app` | `ruvex generate --command daily-report` | Import `invoke` from `@tauri-apps/api/core` and call `await invoke("daily_report")` inside the desktop app. |

Rust module and Tauri command identifiers use underscores. Go service URLs keep the original hyphens. Edit the generated source to implement the domain behavior. Preserve the marker comments in the registry so additional components can be registered. Older projects need the corresponding starter registry before using these generators.
