# RUVEX — FULL PRODUCTION CODE REVIEW, SECURITY AUDIT AND INTEGRATION PROMPT

You are acting as an independent principal Rust software architect, senior code reviewer, application security engineer, QA engineer, and release engineer.

Your responsibility is to perform a complete production-readiness review of the Ruvex repository.

Do not assume the existing implementation is correct simply because it compiles.

Independently inspect the entire repository, understand the architecture, trace how every major feature connects, run the actual commands, execute the tests, identify defects, and fix them.

Your objective is to leave Ruvex in a verified, integrated, production-ready condition.

## 1. REVIEW THE ENTIRE CODEBASE

Inspect:

- Cargo workspace.
- All crates.
- CLI commands.
- Core services.
- Template manifest parser.
- Variable validation.
- Template rendering.
- Filesystem generator.
- Transactional generation.
- Local template management.
- Git template integration.
- Registry client.
- Registry backend.
- Database migrations.
- Authentication.
- Authorization.
- Hook execution.
- Configuration management.
- Built-in templates.
- Logging.
- Error handling.
- Documentation.
- CI/CD workflows.
- Release scripts.

Identify duplicated logic, circular dependencies, poor abstractions, unsafe code, unused modules, incomplete implementations, and broken integrations.

## 2. VERIFY REAL FEATURE INTEGRATION

Trace each feature from its CLI command to its underlying service and final result.

Verify that:

- `ruvex create` actually generates projects.
- Interactive prompts supply valid values to the generator.
- CLI variable overrides reach the renderer.
- Manifest defaults are applied correctly.
- File names and directory names are rendered correctly.
- Binary files are copied without corruption.
- Exclusions work.
- Destination paths are respected.
- Existing files are protected.
- Failed generation does not leave partial projects.
- Local templates can be registered and discovered.
- Remote Git templates are downloaded and cached correctly.
- Pinned revisions remain stable.
- Template updates work correctly.
- Registry search returns real data.
- Registry details are displayed correctly.
- Publishing validates and persists template versions.
- Authentication and authorization protect publishing.
- Configuration changes actually affect application behavior.
- Hooks cannot execute without approval.
- Doctor diagnostics inspect real environment conditions.
- Update checks work against the configured release source.
- JSON output is valid and consistent.

Do not accept disconnected modules or functions that are never used by the real application.

## 3. TEST EVERY COMMAND

Run every documented CLI command.

Check:

- Valid inputs.
- Missing arguments.
- Invalid arguments.
- Invalid template names.
- Missing templates.
- Permission failures.
- Invalid configuration.
- Network failures.
- Registry unavailable.
- Git unavailable.
- Existing destinations.
- Malformed manifests.
- Invalid variables.
- Invalid paths.
- Unsupported operating systems.

Make sure help text matches actual behavior.

Make sure exit codes are appropriate.

Make sure errors are understandable.

## 4. SECURITY AUDIT

Perform a dedicated security audit.

Review:

- Path traversal.
- Symlink handling.
- Archive extraction.
- Temporary directories.
- Filesystem permissions.
- Output directory boundaries.
- Template rendering.
- Untrusted template inputs.
- Hook authorization.
- Command argument handling.
- Registry authentication.
- Password hashing.
- Token handling.
- Credential storage.
- HTTPS enforcement.
- Redirect behavior.
- Download limits.
- Network timeouts.
- SQL injection risks.
- Input validation.
- Rate limiting.
- Secret leakage in logs.

Attempt realistic negative tests using disposable temporary directories and test data.

Do not execute unknown downloaded scripts or destructive commands during the audit.

Fix all confirmed security defects.

## 5. RUST QUALITY AUDIT

Check:

- Ownership and borrowing patterns.
- Unnecessary clones.
- Unnecessary allocations.
- Blocking work inside async functions.
- Error propagation.
- Panic-prone production code.
- Unwrap and expect usage.
- Resource cleanup.
- Task cancellation.
- Concurrency safety.
- Dependency health.
- Cargo feature selection.
- Public API stability.
- Cross-platform filesystem assumptions.

Run:

cargo fmt --all -- --check

cargo clippy --workspace --all-targets --all-features -- -D warnings

cargo test --workspace --all-features

cargo build --workspace --release

Fix failures rather than hiding warnings.

If an optional feature requires external infrastructure, provide an appropriate isolated test setup and document the limitation.

## 6. TEMPLATE QUALITY AUDIT

Generate every built-in template.

For each generated project:

- Inspect the resulting folder structure.
- Check the dependency manifest.
- Check environment examples.
- Check source code.
- Check scripts.
- Check README instructions.
- Check tests.
- Check Docker configuration.
- Check CI workflows.
- Verify that placeholders were rendered.
- Verify that unwanted template files were excluded.

Run the appropriate validation commands where toolchains are available.

Examples:

Node.js:
npm install
npm test
npm run build

Rust:
cargo check
cargo test

Go:
go mod tidy
go test ./...

Python:
python -m compileall .
python -m pytest

Do not report a generated template as verified if its ecosystem toolchain was unavailable.

## 7. REGISTRY REVIEW

Test the registry independently and through the CLI.

Verify:

- Database connectivity.
- Migrations.
- Health endpoint.
- Search.
- Pagination.
- Categories.
- Template details.
- Version history.
- Publishing.
- Version updates.
- Authentication.
- Authorization.
- Validation.
- Rate limiting.
- Error responses.
- API documentation.

Test unavailable database and unavailable registry scenarios.

Make sure the CLI reports useful errors and continues to support local template generation when the registry is offline.

## 8. CROSS-PLATFORM REVIEW

Review Windows, macOS, and Linux behavior.

Pay particular attention to:

- Path separators.
- Filesystem permissions.
- Home directory discovery.
- Configuration directories.
- Cache directories.
- Executable permissions.
- Shell command execution.
- Git availability.
- Symlinks.
- File locking.
- Atomic filesystem operations.

Use cross-platform CI where actual operating systems are available.

Do not claim a platform was manually tested if it was only checked through static inspection.

## 9. PERFORMANCE AND RELIABILITY

Review:

- CLI startup.
- Template rendering.
- Large template handling.
- Network timeouts.
- Cache behavior.
- Concurrent requests.
- Registry pagination.
- Memory consumption.
- Temporary file cleanup.
- Failed generation recovery.

Add benchmarks for critical paths where appropriate.

Fix performance problems that materially affect everyday usage.

## 10. DOCUMENTATION ACCURACY

Compare documentation with actual code.

Verify:

- Every documented command exists.
- Every documented option works.
- Examples are correct.
- Installation instructions are accurate.
- Configuration examples are valid.
- Manifest examples pass validation.
- Deployment instructions work.
- Publishing instructions match Cargo metadata.
- Security guarantees match actual behavior.

Remove unsupported claims.

## 11. CI/CD AND RELEASE REVIEW

Inspect all GitHub Actions workflows.

Verify:

- Formatting.
- Clippy.
- Tests.
- Cross-platform builds.
- Security checks.
- Release packaging.
- Checksums.
- Version consistency.
- Publishing permissions.
- Secret handling.

Prevent untrusted pull requests from triggering privileged publishing or deployment operations.

Check that release assets use consistent names and include the correct executable binaries.

## 12. FIX THE ISSUES

Do not merely produce a report.

Make the necessary code changes.

Fix integration failures, broken commands, missing tests, incorrect configuration, incomplete error handling, security weaknesses, and documentation inaccuracies.

Do not remove features simply to make tests pass.

Do not weaken validation or security controls.

Do not replace real functionality with mocks.

Do not suppress errors or warnings without a valid engineering reason.

## 13. FINAL VERIFICATION

After fixing the issues, rerun:

cargo fmt --all -- --check

cargo clippy --workspace --all-targets --all-features -- -D warnings

cargo test --workspace --all-features

cargo build --workspace --release

Run the CLI end-to-end tests and the registry integration tests.

Verify representative project generation from every supported language.

## 14. FINAL REPORT

Provide a factual report with:

1. Overall production readiness assessment.
2. Critical defects discovered.
3. Security vulnerabilities discovered.
4. Integration defects discovered.
5. Changes made.
6. Tests executed.
7. Tests passed.
8. Tests failed or blocked.
9. Cross-platform verification status.
10. Built-in template verification status.
11. Registry verification status.
12. Build results.
13. Remaining external configuration requirements.
14. Remaining known limitations.

Use the following status categories:

- PASS: Verified successfully.
- FAIL: Defect remains.
- BLOCKED: Could not verify because a required external dependency or credential was unavailable.
- NOT APPLICABLE: Does not apply.

Do not mark something PASS based on assumptions.

Your final goal is a genuinely integrated, tested, secure, maintainable Ruvex release candidate.