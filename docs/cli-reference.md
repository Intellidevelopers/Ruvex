# CLI reference

Run `ruvex --help` and `ruvex COMMAND --help` for argument details. `--offline`, `--no-interactive`, `--json`, `--quiet`, and `--verbose` are global flags. Quiet and verbose conflict. Not every combination has been integration-tested.

`ruvex` opens onboarding in an interactive terminal and prints brief usage otherwise. `ruvex list`, `ruvex search QUERY`, and `ruvex info TEMPLATE` inspect local and embedded templates. `ruvex create TEMPLATE PROJECT --output PATH` generates a project; use `--install` to set up dependencies for embedded projects, or use `--var KEY=VALUE`, `--force`, and `--run-hooks` as needed. `--force` preserves the previous directory in a backup. Hooks are individually approved, and `--skip-hooks` explicitly disables them. See [getting started](getting-started.md) for registry creation.

`ruvex template add PATH`, `list`, `validate PATH`, `remove NAME`, and `update NAME` manage registrations. Git sources require HTTPS; `--reference` selects a revision and `--pinned` prevents updates. Removal unregisters the template and does not delete the original source.

`ruvex registry add NAME URL`, `remove`, `list`, `browse`, `search` through the top-level command, `info`, `versions`, `categories`, and `download` support discovery. `register`, `login`, `logout`, `publish`, `publish-version`, and `report` use the account workflow described in [registry](registry.md). Credentials are never stored by the CLI.

`ruvex config show` displays preferences; `ruvex config reset` prompts, while `--yes` confirms reset non-interactively. `ruvex doctor` provides limited diagnostics. `ruvex update` checks a configured feed, and `ruvex update --install` installs a newer verified release. `ruvex completion SHELL` prints completions for supported Clap shells.


Use `ruvex registry browse NAME --limit 20 --offset 20 --category api --tag rust` to page through a filtered public catalog. Limit accepts 1–100 and offset accepts 0–100000. Doctor reports registry health by configured name and skips connectivity probes in offline mode.

The optional config.toml keys `cache_dir` and `template_dir` accept absolute directories. Git registrations and updates store new managed snapshots in template_dir, which defaults to the git subdirectory of the effective cache directory. Existing registrations keep their recorded paths. The interactive template chooser initially selects default_template when it is available.
Version history is newest first. Use `ruvex registry versions NAME TEMPLATE --limit 10 --offset 10` for subsequent pages. Creation and download request the exact pinned version.

## Node.js project setup (source build)

After selecting Express, Fastify or NestJS, answer the project name, package manager, database, Docker and documentation questions. Choose npm or Yarn, MongoDB or PostgreSQL (or none), and Swagger UI or a Postman collection (or none). Generate offline to defer installation. Online installation resolves compatible versions from the manifest and creates the selected manager's lockfile. Configure your own database credentials through DATABASE_URL.

```sh
ruvex create express-api inventory --no-interactive --install --var package_manager=npm --var database=mongodb --var docker=true --var documentation=swagger
cd inventory
npm test
npm run docs
```

Docker-enabled projects include a multi-stage Dockerfile and compose.yaml for the API and selected database. For PostgreSQL, set a URL-safe POSTGRES_PASSWORD in .env before starting Compose. Run `docker compose up --build` from the generated directory. Swagger UI runs on http://127.0.0.1:8081. With Postman selected, import the generated postman.json instead. Run the API in another terminal after configuring the database. Express stores tasks in the selected database. NestJS and Fastify verify database connectivity during startup. The standalone Node CLI offers the package manager choice.

## Generate an Express feature

From the project directory containing `src/app.ts`, run:

```sh
ruvex generate --feature reports
```

This creates eight TypeScript files in `src/modules/reports/`. The routes connect the controller to HTTP. Validation checks request bodies against the schema constraints. The service uses the repository interface, and the types file defines the input and entity shapes. Edit these files together as the feature grows.

After rebuilding and starting the app, send a JSON body such as `{"name":"Weekly summary"}` to `POST /api/v1/reports`. A valid request returns 201 with the new record. Use `GET /api/v1/reports` to list records and `GET /health` to check the server. The generated repository stores records for the lifetime of the app instance. Supply a persistent repository for durable data.

Existing module directories are protected. Fresh Express projects register the starter module and new features together in `src/modules/index.ts`. In an older Express app without that registry, place a single `// ruvex:routes` marker inside `createApp` before the fallback handler.

## NestJS, Fastify and Node CLI features

Use `ruvex generate --feature reports` in a project created with the corresponding template. NestJS registers a feature module with its controller and service in AppModule. Fastify registers a prefixed plugin. Both HTTP features serve GET and POST at `/api/v1/reports` using in-memory storage. In a Node CLI project, the same command adds an ES module to the command registry. Run it with `node src/index.js reports hello`. These generators use the registration markers included in the fresh templates.

## React and Next.js features

With the development CLI, run `ruvex generate --feature daily-report` from the frontend project root.

| Template | Generated files | Where to try it |
| --- | --- | --- |
| React with Vite | `src/features/daily-report/DailyReportFeature.tsx`, registered in `src/features/index.ts` | Home screen |
| Next.js App Router | `app/daily-report/page.tsx` and `_components/DailyReportFeature.tsx` inside that route | `/daily-report` |

React uses the registry provided by the updated starter. Next.js discovers the page from the filesystem and also supports projects using `src/app/`. State lives in the interactive component. Generate a second feature by choosing another name. An existing feature directory is protected from overwrite.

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
