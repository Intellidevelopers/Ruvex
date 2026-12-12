# CODEX MASTER BUILD PROMPT — RUVEX

You are acting as a principal Rust engineer, software architect, DevOps engineer, security engineer, and open-source product maintainer.

Your assignment is to design, implement, test, document, and prepare a complete production-grade software product named **Ruvex**.

Do not build a prototype, tutorial, proof of concept, placeholder application, or limited MVP.

Build the complete integrated product described below.

## 1. PRODUCT IDENTITY

Product: Ruvex  
CLI binary: `ruvex`  
Category: Universal project scaffolding and template management tool  
Primary language: Rust  
Platforms: Windows, macOS, Linux  
License: MIT OR Apache-2.0  
Distribution: GitHub Releases, crates.io, and supported package managers.

Ruvex is a universal project scaffolding engine that allows developers to generate production-ready software projects from reusable templates across multiple programming languages and frameworks.

The product must have a professional developer experience, robust internal architecture, excellent error handling, strong security, comprehensive automated tests, and complete documentation.

## 2. EXECUTION REQUIREMENTS

First inspect the existing repository and its current state.

If the repository is empty, initialize the complete workspace.

If existing code is present, understand it before modifying it. Preserve working functionality and avoid unnecessary destructive rewrites.

Do not stop after creating folders, writing architectural documents, or implementing a few demonstration commands.

Implement the complete system and integrate all modules.

Do not divide implementation into phases or deliver an MVP instead of the requested complete product.

Do not leave TODOs, fake implementations, placeholder business logic, mock success responses, or unimplemented commands in the final result.

Do not claim a feature works unless it is implemented and tested.

You may use sensible engineering defaults without repeatedly asking for approval. When a credential or external service is unavailable, implement the real integration, provide environment configuration, and document the required setup. Never fabricate credentials or pretend an external service has been deployed.

Work autonomously through implementation, integration, testing, documentation, and release preparation.

If a command fails, investigate and fix the underlying issue. Do not silently ignore failures.

## 3. REQUIRED TECHNOLOGY STACK

Use:

- Stable Rust.
- Cargo workspace.
- Clap for CLI parsing.
- Tokio for asynchronous operations.
- Serde for serialization.
- TOML for configuration and manifests.
- MiniJinja for template rendering.
- Dialoguer for interactive prompts.
- Console for terminal styling.
- Indicatif for progress indicators.
- Reqwest for HTTP requests.
- Git integration through a secure Git abstraction.
- Walkdir for filesystem traversal.
- Thiserror and Anyhow for error handling.
- Tracing for structured logging.
- Tempfile for isolated filesystem tests.
- Assert_cmd for CLI integration tests.
- Insta for snapshot testing where useful.
- SQLx for PostgreSQL registry persistence.
- Axum for the registry HTTP API.
- OpenAPI documentation for the registry API.

Choose maintained compatible dependency versions. Do not blindly copy outdated dependency versions.

## 4. REQUIRED WORKSPACE

Create a modular Cargo workspace with these components:

- ruvex-cli
- ruvex-core
- ruvex-template
- ruvex-generator
- ruvex-registry
- ruvex-git
- ruvex-hooks
- ruvex-registry-server

Separate business logic from CLI presentation.

The CLI must call application services. Template parsing, rendering, generation, registry access, Git operations, configuration, and hook execution must have clear module boundaries.

Use typed domain models and well-defined error types.

Avoid circular dependencies.

## 5. CLI IMPLEMENTATION

Implement the following commands completely:

ruvex
ruvex --help
ruvex --version
ruvex create
ruvex list
ruvex search
ruvex info
ruvex template add
ruvex template list
ruvex template remove
ruvex template validate
ruvex template update
ruvex registry list
ruvex registry add
ruvex registry remove
ruvex config show
ruvex config reset
ruvex doctor
ruvex update
ruvex completion

Support:

- Interactive and non-interactive operation.
- Variable overrides.
- Output directory selection.
- JSON output.
- Verbose and quiet modes.
- Offline operation where applicable.
- Force mode with explicit overwrite semantics.
- Meaningful exit codes.
- Shell completion generation.

Use professional terminal formatting and concise actionable errors.

## 6. PROJECT GENERATION ENGINE

Implement a complete generation pipeline.

It must:

1. Resolve a requested template.
2. Load its manifest.
3. Validate the manifest version.
4. Resolve all variables.
5. Collect interactive input when requested.
6. Validate all values.
7. Render text file contents.
8. Render directory and filename components.
9. Copy binary files without corrupting them.
10. Apply exclusion patterns.
11. Preserve appropriate file permissions.
12. Generate into a temporary staging directory.
13. Validate the generated output.
14. Safely commit the result to the destination.
15. Report the generated project and next steps.

Support string, number, boolean, select, multiselect, password, path, email, URL, and confirmation variable types.

Support defaults, required fields, validation rules, conditional fields, descriptions, and CLI overrides.

Use MiniJinja with an explicitly documented template context.

Implement deterministic rendering.

Prevent accidental overwrites. Never overwrite user files without explicit confirmation or an appropriate force flag.

Generation must be transactional and must not leave a partially generated project when an operation fails.

## 7. TEMPLATE MANIFEST

Use `ruvex.toml` as the standard template manifest.

Support:

- Template identity.
- Display name.
- Description.
- Version.
- Author.
- License.
- Programming language.
- Framework.
- Category.
- Tags.
- Default project name.
- Variable definitions.
- Rendering configuration.
- Exclusion rules.
- Hook declarations.
- Compatibility requirements.
- Optional template documentation.

Implement strict validation and clear diagnostics.

Document the complete manifest specification.

Support manifest versioning and compatibility errors.

## 8. TEMPLATE SOURCES

Implement:

A. Built-in templates.
B. Local filesystem templates.
C. Remote Git templates.
D. Configurable remote registries.

Remote Git support must include repository URLs, branch/tag selection, pinned commits, local caching, updates, and source revision tracking.

Do not silently change pinned template revisions.

Handle network errors, timeouts, authentication failures, invalid repositories, and corrupted downloads properly.

Do not require internet connectivity for local templates.

## 9. TEMPLATE REGISTRY

Implement a functional registry service using Axum and PostgreSQL.

Include:

- Template catalog.
- Search and filtering.
- Template details.
- Categories and tags.
- Template versions.
- Maintainer information.
- Template source information.
- Checksums and integrity metadata.
- Publishing.
- Template updates.
- Abuse reporting.
- Rate limiting.
- Health checks.

Create database migrations.

Use SQLx with typed query handling where practical.

Implement input validation, pagination, authentication for publishing, authorization, and secure password handling.

Public template discovery must not require an account.

Provide a configurable registry URL in the CLI.

The CLI must remain useful when the registry is unavailable.

Provide OpenAPI documentation and environment configuration.

## 10. HOOK EXECUTION

Implement optional template hooks.

Hooks must be disabled by default.

A downloaded template must never automatically execute its hooks.

The user must explicitly approve every hook execution.

Show the commands before execution.

Implement timeouts, exit-code handling, output capture, and safe argument passing.

Avoid shell interpolation where possible.

Do not execute hooks during template validation or download.

Provide a skip-hooks option.

## 11. BUILT-IN TEMPLATES

Implement complete templates for:

Node.js and TypeScript:
- Express REST API.
- NestJS REST API.
- Fastify API.
- Next.js application.
- React application.
- Node.js CLI.

Rust:
- Rust CLI.
- Axum API.
- Actix Web API.
- Rust library.
- Tauri application.

Go:
- Go CLI.
- Gin API.
- Fiber API.
- Echo API.
- Go microservice.

Python:
- FastAPI API.
- Django application.
- Flask API.
- Python CLI.

Templates must contain real working source code, correct dependency manifests, environment examples, tests, README documentation, sensible error handling, logging, and development commands.

Include Docker and CI configuration where appropriate.

Do not label a template production-ready unless its generated project has been tested using the relevant ecosystem tooling.

Keep templates independently maintainable.

## 12. CONFIGURATION

Implement cross-platform configuration and data directories using operating-system conventions.

Support:

- Global configuration.
- Template storage.
- Registry definitions.
- Local caches.
- Application state.
- Logs where necessary.

Configuration must use TOML.

Support safe defaults, validation, migration, reset, and display commands.

Never store credentials or passwords in plaintext configuration unless protected using a suitable operating-system credential store. Otherwise, use documented environment-variable or credential-helper approaches.

Telemetry must be disabled by default.

## 13. SECURITY REQUIREMENTS

Treat security as a core product requirement.

Implement defenses against:

- Path traversal.
- Unsafe archive extraction.
- Symlink attacks.
- Absolute output paths.
- Writes outside the destination.
- Unexpected manifest values.
- Malformed remote data.
- Oversized downloads.
- Unsafe hook execution.
- Credential leakage.
- Accidental file deletion.
- Untrusted template execution.

Validate all paths before filesystem operations.

Use safe temporary directories.

Use bounded downloads and timeouts.

Use HTTPS for remote services by default.

Never disable TLS verification.

Never execute template code automatically.

Do not log passwords, tokens, or secrets.

Add dedicated security tests.

## 14. OBSERVABILITY AND ERROR HANDLING

Use structured tracing.

Provide actionable errors with context.

Distinguish user input errors, configuration errors, filesystem errors, template errors, network errors, registry errors, and internal errors.

Support verbose diagnostics without exposing secrets.

Provide `ruvex doctor` to check:

- Ruvex installation.
- Configuration.
- Required directories.
- Git availability.
- Network access where relevant.
- Registry connectivity.
- Supported toolchain availability.
- Cache health.
- Configuration validity.

## 15. TESTING

Write comprehensive tests.

Include:

- Unit tests.
- Integration tests.
- CLI tests.
- Filesystem tests.
- Template rendering tests.
- Registry API tests.
- Database tests.
- Security tests.
- Built-in template generation tests.
- Cross-platform CI tests.

Test successful and failed generation.

Test existing destination handling.

Test invalid manifests.

Test missing variables.

Test remote Git errors.

Test registry failures.

Test hook authorization.

Test path traversal and malicious archive scenarios.

Use isolated temporary directories and disposable test databases.

Do not make the main test suite dependent on an external production service.

Every critical feature must have automated test coverage.

## 16. CI/CD

Create GitHub Actions workflows for:

- Formatting.
- Clippy.
- Unit tests.
- Integration tests.
- Security checks.
- Dependency auditing.
- Cross-platform builds.
- Release asset generation.

Run CI on Windows, macOS, and Linux.

Pin actions to secure maintained versions or commit SHAs according to repository policy.

Cache Cargo dependencies appropriately.

Build release binaries for supported architectures.

Generate checksums.

Prepare GitHub Release artifacts.

Add a separate deployment workflow for the registry service.

Do not publish packages automatically from an untrusted pull request.

## 17. DOCUMENTATION

Write complete professional documentation:

- README.
- Installation guide.
- Quick start.
- CLI reference.
- Architecture documentation.
- Template authoring guide.
- Manifest specification.
- Registry API documentation.
- Security policy.
- Contribution guide.
- Code of conduct.
- Changelog.
- License.
- Deployment guide.
- Release and publishing guide.
- Troubleshooting guide.

The README must clearly explain what Ruvex does, provide installation instructions, show real examples, and link to detailed documentation.

## 18. RELEASE PREPARATION

Prepare Ruvex for:

- crates.io publishing.
- GitHub Releases.
- Windows binaries.
- macOS binaries.
- Linux binaries.
- Homebrew distribution.
- Windows package manager distribution.
- Linux package distribution.

Set correct Cargo package metadata.

Ensure binary naming is consistent.

Document release versioning and package publishing.

Do not publish to crates.io or deploy external infrastructure without the repository owner's explicit credentials and authorization.

Prepare all workflows and commands so the maintainer can perform those actions safely.

## 19. QUALITY STANDARD

The finished product must:

- Compile in release mode.
- Pass formatting checks.
- Pass Clippy without unexplained warnings.
- Pass automated tests.
- Work on supported platforms.
- Generate real projects.
- Validate real templates.
- Handle errors correctly.
- Protect user files.
- Provide useful documentation.
- Have no placeholder features.
- Have no fake integrations.
- Have no unimplemented command handlers.

Do not sacrifice security or reliability to make a feature appear complete.

## 20. FINAL EXECUTION

After implementation:

1. Run formatting.
2. Run Clippy.
3. Run all tests.
4. Build release binaries.
5. Run end-to-end CLI tests.
6. Test representative generated projects.
7. Validate the registry API.
8. Validate database migrations.
9. Check security-sensitive paths.
10. Review documentation against actual command behavior.
11. Fix every discovered issue.
12. Produce a final implementation report.

The final report must include:

- Completed features.
- Actual workspace structure.
- Implemented commands.
- Supported platforms.
- Built-in templates.
- Tests executed and their results.
- Build results.
- Known limitations.
- External services that still require credentials.
- Exact local startup instructions.
- Exact registry deployment instructions.
- Exact release and publishing commands.

Be truthful about anything that could not be executed or verified.

Build Ruvex as a coherent, maintainable, secure, production-grade open-source product.