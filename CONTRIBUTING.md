# Contributing to Ruvex

Build the CLI from the workspace root with `cargo build --locked -p ruvex-cli`. Use a temporary RUVEX_HOME while developing so local registrations, preferences and onboarding state stay isolated.

## Verify a change

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
```

For a template change, generate the affected built-in through the CLI. Run its own tests and build from the generated directory. PowerShell can automate this, for example with `./scripts/test-generated-template.ps1 -Binary target/debug/ruvex -Template flask-api`. On Windows use target/debug/ruvex.exe. Include the platform, exact commands and observed results in the pull request.

For registry changes use a disposable loopback MongoDB instance. Build the registry binaries and set RUVEX_TEST_MONGODB_URI before running scripts/test-registry.ps1. Keep operational credentials, local database files, build products and caches out of commits.

Describe the behavior change, compatibility impact, tests and any unverified platforms. Include a regression test for a reproducible bug. Report security issues privately to the maintainers and omit secrets from reports.
