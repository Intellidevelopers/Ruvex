# Ruvex

Ruvex is a Rust project scaffolding tool. This repository is under active development and is not yet a production release. The CLI currently includes a first-run menu, local template discovery and generation, local template registration, configuration and public read-only registry browsing. Built-in templates are embedded in the binary and do not require an account or network connection.

With Rust and platform build tools installed, run `cargo run -p ruvex-cli -- --help`. Start interactively with `cargo run -p ruvex-cli --`, or use `cargo run -p ruvex-cli -- create rust-cli my-project --no-interactive`. Set `RUVEX_HOME` to isolate configuration for testing.

For the CLI and a local MongoDB-backed registry, see [Run Ruvex locally](docs/local-run.md).

The included registry server requires MongoDB and `MONGODB_URI`. Start it with `cargo run -p ruvex-registry-server --bin ruvex-registry-server`; it listens on `127.0.0.1:8080` by default and creates MongoDB indexes at startup. The local MongoDB integration and HTTP smoke tests cover authentication, publishing, rate limiting, and moderation. A production security review remains open. Do not expose this server publicly as a production service. See [registry documentation](docs/registry.md).

HTTPS Git templates may be registered with `ruvex template add https://example.com/repository.git --reference main`; `--pinned` prevents updates. Git snapshots are cached locally and never execute template hooks during download. Hooks are disabled by default; `ruvex create TEMPLATE NAME --run-hooks` asks for approval for each hook on an interactive terminal. Approved hooks run with the user's permissions and should only be accepted from trusted sources. Hook timeout currently terminates the direct child process, not necessarily descendants.

The full registry, security review, release automation and comprehensive tests remain incomplete. All 20 embedded starters have passed render validation, and native build and test results vary by ecosystem. Git subprocess timeouts stop the direct child only, clone size is unbounded, and cached snapshots are not automatically pruned. Cross-platform release builds still need verification. See [requirements](docs/requirements/engineering.md) for the full specification.

## From scaffolding to a release

Run `ruvex` for the interactive project picker. For a scripted setup, use `ruvex create TEMPLATE PROJECT --install --no-interactive`. Built-in projects use npm, Cargo, Go modules or an isolated Python virtual environment according to their ecosystem. Tauri uses both npm and Cargo. Every project can also be generated offline with dependency setup deferred.

Application teams can commit the generated source and lockfiles and deploy through their own CI. Maintainers can distribute Ruvex as a standalone executable for each platform. See the [production usage and open-source publishing guide](docs/publishing.md) for both workflows.

See the [contribution guide](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [changelog](CHANGELOG.md), and [troubleshooting guide](docs/troubleshooting.md).
[Platform installation instructions](docs/installation.md)
