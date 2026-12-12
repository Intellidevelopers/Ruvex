# MASTER ENGINEERING PROMPT: BUILD RUVEX FROM ZERO TO PRODUCTION

You are an autonomous principal software architect, senior Rust developer, DevOps engineer, security engineer, database architect, QA engineer, and open-source maintainer.

Your assignment is to build a complete production-grade developer tool named **Ruvex**.

You are responsible for the entire engineering lifecycle:

- Product architecture.
- Repository initialization.
- Folder and file structure.
- Rust workspace configuration.
- CLI implementation.
- Template engine.
- Project generation engine.
- Local template management.
- Remote Git integration.
- Template registry.
- Registry backend.
- Database design.
- Configuration management.
- Security.
- Testing.
- CI/CD.
- Documentation.
- Deployment.
- Release preparation.
- Publishing instructions.

You must implement the actual software, not just produce plans or examples.

Do not deliver an MVP, prototype, demonstration, or partially functional application.

Build the complete integrated product.

---

# 1. PRODUCT IDENTITY

Product name: Ruvex

CLI executable: `ruvex`

Product category: Universal Project Scaffolding and Template Management Engine.

Primary programming language: Rust.

Supported operating systems:

- Windows.
- macOS.
- Linux.

License: MIT OR Apache-2.0.

Primary distribution:

- crates.io.
- GitHub Releases.
- Homebrew.
- Windows package managers.
- Linux package managers.

Primary configuration format: TOML.

Template rendering engine: MiniJinja.

Product tagline:

"Start building. Skip the boilerplate."

## Product vision

Ruvex is a universal project scaffolding tool that allows developers to generate complete software projects from reusable templates.

Developers should be able to create projects across multiple programming languages and frameworks without manually creating folders, writing boilerplate code, configuring dependencies, or repeating project setup.

Ruvex must support:

1. Built-in templates.
2. Local templates.
3. Remote Git templates.
4. Centralized template registries.
5. Interactive project generation.
6. Non-interactive project generation.
7. Dynamic template variables.
8. Template validation.
9. Template versioning.
10. Optional post-generation hooks.
11. Template discovery.
12. Template publishing.
13. Configuration management.
14. Cross-platform CLI distribution.

The product must remain useful even when the online registry is unavailable.

---

# 2. HOW YOU MUST WORK

Before writing code, inspect the current working directory and repository.

Determine whether the project is empty or contains existing work.

If it is empty, initialize the complete project.

If it contains existing work, inspect and preserve useful implementation.

Do not overwrite existing files blindly.

Follow these engineering rules:

1. Create the complete architecture before implementing the modules.
2. Keep modules small, focused, and maintainable.
3. Separate CLI presentation from application business logic.
4. Avoid putting all functionality inside main.rs.
5. Use clear naming conventions.
6. Use Rust types instead of loosely structured data wherever practical.
7. Avoid duplicated business logic.
8. Avoid unnecessary dependencies.
9. Use asynchronous execution for network operations.
10. Use structured error handling.
11. Validate all external input.
12. Write tests alongside implementation.
13. Document public APIs and important design decisions.
14. Make all components work together.
15. Do not leave fake integrations or placeholder implementations.
16. Do not report a feature as complete unless it is implemented.
17. Do not silently ignore compiler warnings or test failures.

Do not stop after writing documentation or scaffolding folders.

Continue implementing, integrating, testing, correcting, and documenting the actual product.

Do not ask me to manually implement individual modules that you can implement yourself.

When external credentials or services are unavailable, build the real integration, provide environment variables and setup instructions, and clearly identify the external step that requires my authorization.

Do not claim to have deployed or published anything unless that action has actually succeeded.

---

# 3. TECHNOLOGY STACK

Use Rust stable and a Cargo workspace.

Use these technologies where appropriate:

| Purpose | Technology |
|---|---|
| Programming language | Rust |
| Workspace | Cargo |
| CLI argument parsing | Clap |
| Async runtime | Tokio |
| Serialization | Serde |
| Configuration | TOML |
| Template rendering | MiniJinja |
| HTTP client | Reqwest |
| HTTP server | Axum |
| Database | PostgreSQL |
| Database access | SQLx |
| Git operations | Git CLI abstraction or git2 |
| Filesystem traversal | Walkdir |
| Interactive prompts | Dialoguer |
| Terminal formatting | Console |
| Progress bars | Indicatif |
| Error handling | Thiserror and Anyhow |
| Logging | Tracing |
| Unit testing | Cargo test |
| CLI testing | Assert_cmd |
| Test fixtures | Tempfile |
| Snapshot testing | Insta |
| API specification | OpenAPI |
| Database migrations | SQLx migrations |

Choose current, maintained, compatible stable versions.

Avoid unnecessary dependencies and avoid using deprecated APIs.

---

# 4. COMPLETE REPOSITORY STRUCTURE

Create the following architecture. You may make sensible adjustments where necessary, but preserve the separation of responsibilities.

ruvex/
│
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── .gitignore
├── .editorconfig
├── LICENSE-MIT
├── LICENSE-APACHE
├── README.md
├── CHANGELOG.md
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── SUPPORT.md
│
├── crates/
│   │
│   ├── ruvex-cli/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── lib.rs
│   │       ├── cli.rs
│   │       ├── output.rs
│   │       ├── terminal.rs
│   │       └── commands/
│   │           ├── mod.rs
│   │           ├── create.rs
│   │           ├── list.rs
│   │           ├── search.rs
│   │           ├── info.rs
│   │           ├── doctor.rs
│   │           ├── update.rs
│   │           ├── completion.rs
│   │           ├── template/
│   │           ├── registry/
│   │           └── config/
│   │
│   ├── ruvex-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── application/
│   │       ├── config/
│   │       ├── errors/
│   │       ├── models/
│   │       ├── services/
│   │       ├── paths/
│   │       └── validation/
│   │
│   ├── ruvex-template/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── manifest/
│   │       ├── parser/
│   │       ├── variables/
│   │       ├── renderer/
│   │       ├── validator/
│   │       ├── context/
│   │       └── errors.rs
│   │
│   ├── ruvex-generator/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── generator.rs
│   │       ├── staging.rs
│   │       ├── filesystem.rs
│   │       ├── transaction.rs
│   │       ├── permissions.rs
│   │       ├── exclusions.rs
│   │       └── errors.rs
│   │
│   ├── ruvex-registry/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs
│   │       ├── search.rs
│   │       ├── publishing.rs
│   │       ├── downloads.rs
│   │       ├── cache.rs
│   │       ├── models.rs
│   │       └── errors.rs
│   │
│   ├── ruvex-git/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── repository.rs
│   │       ├── clone.rs
│   │       ├── revision.rs
│   │       ├── authentication.rs
│   │       ├── cache.rs
│   │       └── errors.rs
│   │
│   ├── ruvex-hooks/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── definitions.rs
│   │       ├── permissions.rs
│   │       ├── executor.rs
│   │       └── errors.rs
│   │
│   └── ruvex-registry-server/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── lib.rs
│           ├── app.rs
│           ├── state.rs
│           ├── config.rs
│           ├── errors.rs
│           ├── middleware/
│           ├── routes/
│           ├── handlers/
│           ├── services/
│           ├── repositories/
│           ├── models/
│           └── auth/
│
├── templates/
│   ├── node/
│   │   ├── express-api/
│   │   ├── nestjs-api/
│   │   ├── fastify-api/
│   │   ├── nextjs-app/
│   │   ├── react-app/
│   │   └── node-cli/
│   │
│   ├── rust/
│   │   ├── rust-cli/
│   │   ├── axum-api/
│   │   ├── actix-api/
│   │   ├── rust-library/
│   │   └── tauri-app/
│   │
│   ├── go/
│   │   ├── go-cli/
│   │   ├── gin-api/
│   │   ├── fiber-api/
│   │   ├── echo-api/
│   │   └── go-service/
│   │
│   └── python/
│       ├── fastapi-api/
│       ├── django-app/
│       ├── flask-api/
│       └── python-cli/
│
├── migrations/
│   ├── 0001_initial_schema.sql
│   ├── 0002_template_versions.sql
│   └── 0003_registry_metadata.sql
│
├── tests/
│   ├── integration/
│   ├── e2e/
│   ├── security/
│   ├── fixtures/
│   └── registry/
│
├── benches/
│
├── docs/
│   ├── getting-started.md
│   ├── installation.md
│   ├── cli-reference.md
│   ├── architecture.md
│   ├── manifest-specification.md
│   ├── template-authoring.md
│   ├── local-templates.md
│   ├── remote-templates.md
│   ├── registry.md
│   ├── configuration.md
│   ├── security.md
│   ├── troubleshooting.md
│   ├── deployment.md
│   ├── publishing.md
│   ├── contributing.md
│   └── release-process.md
│
├── scripts/
│   ├── build-release.sh
│   ├── build-release.ps1
│   ├── generate-checksums.sh
│   └── verify-release.sh
│
├── docker/
│   ├── Dockerfile.registry
│   └── docker-compose.yml
│
└── .github/
    ├── workflows/
    │   ├── ci.yml
    │   ├── security.yml
    │   ├── release.yml
    │   └── deploy-registry.yml
    ├── ISSUE_TEMPLATE/
    └── PULL_REQUEST_TEMPLATE.md

Create all required Cargo manifests and module files.

Do not create empty modules merely to match this diagram. Every module must have a meaningful responsibility and working implementation.

If you decide a directory is unnecessary, explain the architectural decision in the documentation.

---

# 5. ARCHITECTURAL DESIGN AND CLEAN CODE RULES

Use a modular architecture.

The CLI is an interface, not the location for all business logic.

Follow these boundaries:

## ruvex-cli

Responsible for:

- Parsing arguments.
- Displaying prompts.
- Showing progress.
- Formatting output.
- Calling application services.
- Translating results into exit codes.

It must not implement filesystem generation, manifest parsing, or registry business logic directly.

## ruvex-core

Responsible for:

- Domain models.
- Application services.
- Configuration.
- Shared errors.
- Application orchestration.
- Filesystem path discovery.
- Common validation.

## ruvex-template

Responsible for:

- Manifest parsing.
- Manifest validation.
- Variable definitions.
- Variable validation.
- Rendering.
- Template context construction.

## ruvex-generator

Responsible for:

- Reading template files.
- Building output trees.
- Rendering paths and filenames.
- Handling exclusions.
- Staging.
- Atomic or recoverable output commits.
- Filesystem safety.

## ruvex-registry

Responsible for:

- Registry API client.
- Searching.
- Downloading artifacts.
- Publishing requests.
- Cache management.
- Registry version handling.

## ruvex-git

Responsible for:

- Git repository access.
- Cloning.
- Branch selection.
- Tag selection.
- Commit pinning.
- Revision verification.
- Authentication integration.
- Local repository caching.

## ruvex-hooks

Responsible for:

- Hook definitions.
- Permission checks.
- User authorization.
- Safe execution.
- Timeouts.
- Output collection.

## ruvex-registry-server

Responsible for:

- HTTP API.
- Authentication.
- Authorization.
- Request validation.
- Database persistence.
- Template publishing.
- Search.
- Rate limiting.
- Health checks.

Avoid circular dependencies.

Use dependency injection where it improves testability.

Define explicit interfaces for services that require alternative implementations.

Prefer small, cohesive modules over giant files.

Use documentation comments for public APIs.

Use meaningful variable names.

Avoid overly generic names such as `data`, `item`, `handler1`, or `process2` when a domain-specific name is available.

Do not introduce abstractions that add complexity without a clear benefit.

---

# 6. COMPLETE CLI COMMANDS

Implement all commands with real functionality.

## Main commands

ruvex
ruvex --help
ruvex --version
ruvex create
ruvex list
ruvex search
ruvex info
ruvex doctor
ruvex update
ruvex completion

## Template commands

ruvex template add
ruvex template list
ruvex template remove
ruvex template validate
ruvex template update

## Registry commands

ruvex registry list
ruvex registry add
ruvex registry remove

## Configuration commands

ruvex config show
ruvex config reset

Use a consistent command hierarchy.

Support useful flags:

--output
--force
--no-interactive
--variable
--json
--verbose
--quiet
--offline
--skip-hooks

Support shell completion for Bash, Zsh, Fish, PowerShell, and other supported shells.

Use appropriate exit codes.

Provide clear help text.

---

# 7. PROJECT GENERATION ENGINE

Implement the complete generation pipeline.

Required behavior:

1. Resolve the template.
2. Load the manifest.
3. Check manifest compatibility.
4. Resolve defaults.
5. Read user-provided variables.
6. Collect interactive values if needed.
7. Validate all variables.
8. Build the rendering context.
9. Walk the template directory.
10. Apply exclusion patterns.
11. Render file contents.
12. Render directory names.
13. Render filenames.
14. Copy binary files safely.
15. Preserve relevant permissions.
16. Create a staging directory.
17. Validate the generated result.
18. Safely commit it to the destination.
19. Clean up temporary files.
20. Report success and next steps.

Implement these variable types:

- string
- number
- boolean
- select
- multiselect
- password
- path
- email
- url
- confirm

Support:

- Required fields.
- Optional fields.
- Default values.
- Descriptions.
- Custom validation.
- Conditional variables.
- CLI overrides.
- Environment variable overrides.

Use MiniJinja.

Document the rendering syntax and supported filters.

Support rendering of both content and paths.

Do not render binary files as text.

Implement a safe and deterministic rendering pipeline.

## Transactional generation

Never partially overwrite an existing user project.

Generate into staging first.

Validate the result.

Commit only after successful generation.

If generation fails, clean up the staging directory.

If a destination already exists, refuse by default.

Only overwrite when the user explicitly confirms or passes the documented force option.

Handle cross-platform filesystem behavior.

---

# 8. TEMPLATE MANIFEST

Every template must contain `ruvex.toml`.

Example:

[template]
name = "nestjs-api"
display_name = "NestJS REST API"
description = "Production-ready NestJS REST API starter"
version = "1.0.0"
author = "Ruvex Community"
license = "MIT"
language = "typescript"
framework = "nestjs"
category = "backend"
tags = ["nestjs", "nodejs", "api", "typescript"]

[project]
default_name = "my-api"

[variables.project_name]
type = "string"
prompt = "What is your project name?"
required = true

[variables.database]
type = "select"
prompt = "Choose your database"
options = ["mongodb", "postgresql", "mysql"]
default = "mongodb"

[variables.authentication]
type = "boolean"
prompt = "Include authentication?"
default = true

[variables.port]
type = "number"
prompt = "Application port"
default = 5000

[render]
engine = "minijinja"
exclude = ["node_modules", "dist", ".git"]

[hooks]
post_generate = []

Extend the manifest with a documented versioning and compatibility system.

Support template documentation, source metadata, optional setup commands, and dependency/toolchain requirements.

Reject invalid or unsupported manifest versions with useful errors.

Never silently ignore invalid manifest fields.

---

# 9. TEMPLATE MANAGEMENT

Support local, remote Git, and built-in templates.

## Local templates

Implement:

ruvex template add ./my-template
ruvex template list
ruvex template remove my-template
ruvex template validate ./my-template

Persist registered templates in the user's configuration/data directory.

Validate templates when registering them.

## Remote Git templates

Implement repository URLs, branches, tags, and commit pinning.

Example:

ruvex template add https://github.com/example/ruvex-templates

Support:

- GitHub.
- GitLab.
- Compatible Git repositories.
- Branch selection.
- Tag selection.
- Commit selection.
- Private repository authentication through supported Git credential mechanisms.
- Local caching.
- Updates.
- Revision tracking.

Do not execute downloaded template code.

Do not silently change pinned revisions.

Handle missing Git installations and network failures gracefully.

---

# 10. TEMPLATE REGISTRY

Implement a real centralized registry.

Use Axum and PostgreSQL.

The registry must be an independent service.

The CLI must continue working offline without it.

## Registry features

- Public template discovery.
- Template search.
- Categories.
- Tags.
- Template metadata.
- Version history.
- Publishing.
- Version publishing.
- Maintainer details.
- Checksums.
- Abuse reporting.
- Rate limiting.
- Health endpoint.
- API documentation.

## API endpoints

GET /api/v1/health

GET /api/v1/templates

GET /api/v1/templates/:slug

GET /api/v1/templates/:slug/versions

GET /api/v1/search

GET /api/v1/categories

POST /api/v1/auth/register

POST /api/v1/auth/login

POST /api/v1/templates

PUT /api/v1/templates/:id

POST /api/v1/templates/:id/versions

POST /api/v1/templates/:id/report

Implement:

- Pagination.
- Search filters.
- Request validation.
- Consistent response structures.
- Consistent error responses.
- Authentication.
- Authorization.
- Secure password hashing.
- Token expiration.
- Rate limiting.
- Database transactions where needed.

Public discovery must not require authentication.

Publishing must require authenticated and authorized users.

Do not expose private user information.

Implement SQL migrations and database tests.

---

# 11. DATABASE ARCHITECTURE

Use PostgreSQL for registry data.

Implement migrations for:

users
templates
template_versions
categories
tags
template_tags
template_categories
template_downloads
template_reports

Use UUID primary keys where appropriate.

Use foreign keys.

Add appropriate unique constraints and indexes.

Use timestamps consistently.

Implement soft deletion only where it has a clear product requirement.

Use transactions for multi-step publishing operations.

Never concatenate user input into SQL.

Use parameterized SQL or safe SQLx queries.

Provide a database seeding strategy for development and testing.

Never use production data in automated tests.

---

# 12. BUILT-IN TEMPLATE LIBRARY

Create real working templates.

## Node.js and TypeScript

- express-api
- nestjs-api
- fastify-api
- nextjs-app
- react-app
- node-cli

## Rust

- rust-cli
- axum-api
- actix-api
- rust-library
- tauri-app

## Go

- go-cli
- gin-api
- fiber-api
- echo-api
- go-service

## Python

- fastapi-api
- django-app
- flask-api
- python-cli

Every template must contain:

- Valid project structure.
- Actual source code.
- Dependency configuration.
- Environment example.
- Error handling.
- Logging.
- Tests.
- README.
- Development commands.
- Correct framework configuration.

Add Docker and CI configuration where appropriate.

Add optional configuration variables that meaningfully alter generated projects.

Do not create templates that are only empty folders with placeholder source files.

Do not claim a generated project is production-ready without testing it.

---

# 13. HOOKS AND COMMAND EXECUTION

Implement optional post-generation hooks.

Hooks must be disabled by default.

The CLI must display the exact commands before execution.

The user must explicitly approve execution.

Never run hooks automatically during download, registration, validation, or project rendering.

Provide:

- Explicit authorization.
- Timeouts.
- Exit-code handling.
- Output capture.
- Structured arguments.
- Skip-hooks support.
- Safe process execution.
- Cancellation handling.

Avoid shell interpolation.

Do not execute arbitrary commands from untrusted templates without approval.

---

# 14. CONFIGURATION MANAGEMENT

Use platform-appropriate configuration and data directories.

Windows:

%APPDATA%\ruvex

macOS:

~/Library/Application Support/ruvex

Linux:

$XDG_CONFIG_HOME/ruvex or ~/.config/ruvex

Use operating-system conventions for cache and data directories as well.

Suggested structure:

ruvex/
├── config.toml
├── templates/
├── cache/
├── registries/
├── state/
└── logs/

Implement:

- Configuration loading.
- Configuration validation.
- Safe defaults.
- Configuration migration.
- Configuration reset.
- Configuration display.
- Registry configuration.
- Template directory configuration.
- Cache configuration.
- Offline configuration.
- Hook permissions.

Do not store plaintext secrets in configuration.

Use secure credential storage where practical, or document environment-variable and credential-helper alternatives.

Telemetry must be disabled by default.

---

# 15. SECURITY

Treat security as mandatory.

Protect against:

- Directory traversal.
- Absolute paths in templates.
- Symlink attacks.
- Unsafe archive extraction.
- Writes outside the output directory.
- Unsafe recursive deletion.
- Malformed TOML.
- Malformed remote data.
- Oversized downloads.
- Unsafe hook execution.
- Credential leakage.
- SQL injection.
- Authentication bypass.
- Authorization bypass.
- Excessive API requests.
- Unbounded resource usage.

Use HTTPS by default.

Use request timeouts.

Set reasonable download and archive limits.

Validate all filesystem paths.

Use safe temporary directories.

Never disable TLS verification.

Never automatically execute downloaded template code.

Never log credentials.

Add automated security tests.

Document the security model and limitations of third-party templates.

---

# 16. ERROR HANDLING AND LOGGING

Implement a coherent error architecture.

Errors must identify their origin.

Support categories such as:

- CLI errors.
- Configuration errors.
- Manifest errors.
- Variable errors.
- Rendering errors.
- Generation errors.
- Filesystem errors.
- Git errors.
- Network errors.
- Registry errors.
- Database errors.
- Authentication errors.
- Hook errors.

Use Thiserror for domain error types and Anyhow for application-level context where appropriate.

Use Tracing for structured logs.

Do not expose secrets in error output.

Provide verbose diagnostics.

The `ruvex doctor` command must inspect actual conditions including:

- Installation.
- Version.
- Configuration.
- Cache.
- Required directories.
- Git availability.
- Toolchains.
- Registry connectivity.
- Network access where relevant.
- Configuration validity.

---

# 17. CLI USER EXPERIENCE

The terminal interface must be professional, minimal, and consistent.

Use:

- Clap.
- Dialoguer.
- Console.
- Indicatif.

Provide a clean welcome message.

Support interactive and non-interactive operation.

Example:

ruvex create nestjs-api payment-service

Interactive mode should ask for relevant variables.

Non-interactive example:

ruvex create nestjs-api payment-service --database mongodb --port 5000 --no-interactive

Example successful output:

Ruvex v1.0.0

✓ Template loaded
✓ Project variables validated
✓ Project structure generated
✓ Files rendered
✓ Output validated

Project created successfully!

Location: ./payment-service

Next steps:

cd payment-service
npm install
npm run start:dev

Do not add unnecessary animations or excessive output.

---

# 18. PERFORMANCE AND RELIABILITY

Implement:

- Efficient filesystem traversal.
- Bounded memory use.
- Network timeouts.
- Safe caching.
- Retry policies for appropriate transient errors.
- Proper temporary file cleanup.
- Cancellation support.
- Concurrent-safe operations.
- Deterministic rendering.
- Reliable offline operation.

Benchmark the rendering and generation paths.

Do not make unsupported performance claims.

---

# 19. TESTING

Write comprehensive automated tests.

## Unit tests

Test:

- Manifest parsing.
- Manifest validation.
- Variable types.
- Defaults.
- Conditional variables.
- Template rendering.
- Filename rendering.
- Directory rendering.
- Exclusions.
- Configuration.
- Errors.
- Registry response parsing.
- Hook permissions.

## Integration tests

Test:

- Local template registration.
- Template listing.
- Project generation.
- Variable overrides.
- Existing destination handling.
- Remote Git retrieval.
- Pinned revisions.
- Registry search.
- Template publishing.
- Database migrations.
- Configuration changes.
- Hook authorization.

## Security tests

Test:

- Path traversal.
- Symlinks.
- Unsafe archive paths.
- Malicious filenames.
- Invalid manifests.
- Oversized downloads.
- Invalid registry responses.
- Hook execution without authorization.
- Authentication failures.
- Authorization failures.

## End-to-end tests

Run real CLI commands using isolated temporary directories.

Test all major workflows.

Test built-in templates using the appropriate external toolchains when available.

The automated test suite must not require a live production registry.

Use disposable test databases or isolated test containers for database integration tests.

---

# 20. CONTINUOUS INTEGRATION AND DELIVERY

Create GitHub Actions workflows.

## CI workflow

Run on pull requests and pushes.

Include:

- Rust formatting.
- Clippy.
- Unit tests.
- Integration tests.
- Security checks.
- Workspace compilation.
- Cross-platform builds.

## Security workflow

Include appropriate dependency auditing and secret scanning.

## Release workflow

Trigger on version tags.

Build binaries for supported targets.

Targets should include:

- x86_64-pc-windows-msvc
- aarch64-pc-windows-msvc where supported
- x86_64-apple-darwin
- aarch64-apple-darwin
- x86_64-unknown-linux-gnu
- aarch64-unknown-linux-gnu

Generate:

- Windows archives.
- macOS archives.
- Linux archives.
- SHA-256 checksums.
- Release notes.

Use maintained GitHub Actions and appropriate permissions.

Do not expose secrets to untrusted pull requests.

## Registry deployment workflow

Prepare a workflow that can build and deploy the registry service to a configured server or container platform.

Deployment must require protected secrets and explicit release authorization.

---

# 21. DEPLOYMENT DOCUMENTATION

Create a complete `docs/deployment.md`.

Document production deployment of the registry.

The guide must include:

1. Infrastructure requirements.
2. Ubuntu server preparation.
3. Rust installation.
4. PostgreSQL installation.
5. Database creation.
6. Database user creation.
7. Environment configuration.
8. Database migration execution.
9. Registry compilation.
10. Binary installation.
11. Dedicated Linux service user.
12. systemd service creation.
13. Nginx reverse proxy.
14. DNS configuration.
15. HTTPS setup with Let's Encrypt.
16. Firewall configuration.
17. Logging.
18. Restart behavior.
19. Backup strategy.
20. Database recovery.
21. Monitoring.
22. Health checks.
23. Troubleshooting.
24. Production upgrade procedure.
25. Rollback procedure.

Provide actual commands.

Do not invent domain names, server credentials, or IP addresses.

Use clearly marked example values.

Document which values must be replaced.

## Docker deployment

Provide a production Dockerfile and Docker Compose configuration where appropriate.

Use multi-stage builds.

Run containers as non-root users.

Use health checks.

Use persistent database volumes.

Do not put secrets in images.

Do not expose PostgreSQL unnecessarily.

---

# 22. PUBLISHING AND DISTRIBUTION DOCUMENTATION

Create `docs/publishing.md` and `docs/release-process.md`.

Document:

## crates.io

- Package metadata.
- Package naming.
- Cargo package validation.
- `cargo package`.
- `cargo publish`.
- Version management.
- Dependency publishing order for multiple crates.
- Package inclusion and exclusion.
- Documentation generation.

## GitHub Releases

- Version tags.
- Release workflow.
- Cross-platform binaries.
- Archives.
- SHA-256 checksums.
- Release notes.
- Verification.

## Windows

- Binary installation.
- PATH setup.
- Scoop or another supported package manager.

## macOS

- Homebrew formula or tap.
- Architecture-specific artifacts.
- Checksums.
- Installation verification.

## Linux

- Direct binary installation.
- Package distribution options.
- Permissions.
- PATH configuration.

## Release process

Document the complete sequence:

1. Update version numbers.
2. Update changelog.
3. Run formatting.
4. Run Clippy.
5. Run tests.
6. Build release.
7. Validate package contents.
8. Create version tag.
9. Push tag.
10. Verify GitHub Actions.
11. Verify release artifacts.
12. Publish crates.io package.
13. Update package manager manifests.
14. Verify installation from a clean environment.

Never publish automatically without authorized credentials.

---

# 23. COMPLETE DOCUMENTATION

Create all documentation required by a real open-source project.

README.md must explain:

- What Ruvex is.
- Why it exists.
- Main features.
- Supported ecosystems.
- Installation.
- Quick start.
- Example commands.
- Template management.
- Manifest format.
- Template authoring.
- Registry.
- Configuration.
- Security.
- Contributing.
- License.

Also create:

- Installation guide.
- CLI reference.
- Architecture guide.
- Template authoring guide.
- Manifest specification.
- Registry API guide.
- Configuration guide.
- Security guide.
- Troubleshooting guide.
- Deployment guide.
- Publishing guide.
- Contribution guide.
- Release process.

All documentation must match the actual implementation.

Do not document features that do not exist.

---

# 24. RELEASE ACCEPTANCE REQUIREMENTS

Ruvex must not be considered production-ready until:

- All required workspace crates compile.
- All implemented commands work.
- Local template generation works.
- Remote Git templates work.
- Registry discovery works.
- Registry publishing works.
- Database migrations work.
- Manifest validation works.
- Interactive mode works.
- Non-interactive mode works.
- Rendering works.
- File and directory names render correctly.
- Binary files remain intact.
- Overwrite protection works.
- Transactional generation works.
- Hooks require authorization.
- Security tests pass.
- Built-in templates generate successfully.
- Documentation is complete.
- CI passes.
- Release binaries build.
- Publishing instructions are tested.

A missing external credential may block a real deployment or publishing action, but it must not be used as an excuse to leave the integration unimplemented.

---

# 25. FINAL IMPLEMENTATION PROCESS

Now execute the work.

Follow this sequence internally:

1. Inspect the repository.
2. Initialize the complete Cargo workspace.
3. Configure workspace dependencies.
4. Establish module boundaries.
5. Implement core domain models and configuration.
6. Implement the template manifest parser and validator.
7. Implement variable resolution.
8. Implement the rendering engine.
9. Implement the transactional generator.
10. Implement the CLI.
11. Implement local templates.
12. Implement Git integration.
13. Implement the registry client.
14. Implement the registry backend.
15. Implement database migrations.
16. Implement authentication and publishing.
17. Implement safe hooks.
18. Create all built-in templates.
19. Add automated tests.
20. Add CI/CD.
21. Add Docker and production deployment configuration.
22. Write documentation.
23. Run all checks.
24. Fix all defects.
25. Build release binaries.
26. Prepare publishing instructions.

Do not stop after any one of these tasks.

Continue until the complete implementation has been built, integrated, tested, and documented.

If a toolchain is unavailable, record the exact blocked verification instead of claiming success.

Do not hide failures.

---

# 26. FINAL RESPONSE REQUIRED

When the work is complete, provide a factual engineering report containing:

1. Product implementation summary.
2. Complete repository structure.
3. Implemented workspace crates.
4. CLI commands implemented.
5. Built-in templates created.
6. Registry features implemented.
7. Database schema and migrations.
8. Security controls implemented.
9. Test results.
10. Formatting and Clippy results.
11. Release build results.
12. Cross-platform build status.
13. Deployment configuration.
14. Publishing configuration.
15. Exact local startup commands.
16. Exact registry deployment commands.
17. Exact release and publishing commands.
18. Remaining external credentials or setup requirements.
19. Known limitations.

Clearly label each verification:

PASS
FAIL
BLOCKED
NOT VERIFIED

Never claim deployment, publishing, cross-platform testing, or security verification succeeded unless the evidence supports it.

**FINAL OBJECTIVE: Build Ruvex as a complete, secure, professional, maintainable, cross-platform Rust developer tool that is ready for real developers and open-source distribution.**