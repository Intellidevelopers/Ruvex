# Requirements verification

The attached engineering and build prompts are byte-identical to [engineering.md](requirements/engineering.md) and [master-build.md](requirements/master-build.md). The later MongoDB decision supersedes the databases specified in those documents. Registry verification uses isolated databases. Legacy PostgreSQL data is outside the test and deployment procedures.

## Acceptance ledger

| Engineering sections | Implementation and evidence | Remaining acceptance work |
| --- | --- | --- |
| 1–5, product and architecture | Rust workspace with separate CLI, core, template engine, generator, Git, hooks, registry client and server crates. The executable embeds 20 templates. | Architecture presence alone does not establish operational readiness. |
| 6–8, CLI, generation and manifest | Onboarding and noninteractive CLI, documented table-style manifests, variables, compatibility bounds, staged generation, generated-output size/type validation, backup on force and no-replace commit. CLI tests exercise all 20 built-ins offline. | Full output-mode and exit-code matrix and concurrent hostile-filesystem review remain open. |
| 9, template sources | Embedded, registered local, HTTPS Git snapshots and registry creation by version. | Git transfer limits, cache retention and interrupted-transfer recovery need further work. |
| 10–11, registry and database | MongoDB-backed publishing, login/logout, catalog, version history, filtering, HTTP health, rate limiting and operator moderation. Real loopback MongoDB smoke tests cover search, publishing, hidden listings and report resolution. | The registry independently hashes HTTPS artifacts before publication. The live smoke test rejected a mismatched digest and rendered a verified project. Download accounting, full administrative workflows, and production migration reconciliation remain open. Version-history pagination and exact-version lookup passed the MongoDB smoke test. |
| 12, built-in library | All 20 generate offline. The Express project and the other 19 were built or exercised using their ecosystem tools on Windows. Tauri produced an executable and opened a window. All 38 workflow variants in the 19 expanded templates were rendered and parsed. | Hosted cross-platform runs and container builds remain unverified. Tauri frontend behavior has an automated test; the native shell was verified by build and launch. |
| 13, hooks | Hooks are opt-in and require individual confirmation, structured arguments and timeouts. | Process-group cancellation and bounded output capture are implemented. Descendant cleanup needs cross-platform verification. |
| 14, configuration | Cross-platform stores, atomic updates, version validation, local registrations, preferences, managed snapshot/cache overrides and offline mode. | OS credential-store integration and complex migration fixtures are incomplete. |
| 15–18, security, UX, diagnostics and performance | HTTPS artifact download, bounded extraction, digest and optional signature checks, path validation, Windows reparse-point rejection, staged generation and signed updates. Doctor checks configured registry health and supports offline mode. The generator has a repeatable render/generate benchmark. | External security review, race resistance across all platforms, a comprehensive error taxonomy and production load testing remain open. |
| 19, testing | Rust workspace and CLI tests, generated project verification script, MongoDB HTTP/moderation script and Windows signed-feed test. | Clean-host acceptance on each supported OS and infrastructure failure exercises remain open. |
| 20–22, delivery, deployment and distribution | CI definitions, release matrix, checksums, Cargo release-source staging, Homebrew/Scoop manifest generation, Debian package job, and a branch-checked registry deployment helper with application-image rollback. | GitHub-hosted execution, clean package-manager installations, actual registry host rollout, restore rehearsal and external publication are unverified. |
| 23–26, documentation and acceptance | README, CLI, manifest, template, registry, migration, deployment, release, troubleshooting, contribution, conduct and changelog documents. | Production approval depends on the remaining gates above. |

## Local release review

The locked Windows workspace suite and warnings-as-errors Clippy check passed. A disposable MongoDB registry and local HTTPS fixture exercised publishing, checksum rejection, version lookup, moderation, and rendering from an archive. The same fixture served a real Git repository. The CLI registered a pinned commit, then generated from it offline. Windows signed-update installation, backup, checksum rejection and signature rejection passed.

A database test contained an embedded Atlas credential. Its replacement uses a loopback URI. Release-source staging now rejects credential-shaped Atlas URIs, private keys and GitHub personal access tokens in crates and templates. A synthetic credential fixture verified rejection before staging, and clean staging included 255 template files. Rotate the exposed database password and rebuild any previously staged packages before distribution.

The checkout has no commits or configured remote. Hosted release jobs, clean Linux and macOS installation, a current dependency-advisory scan, and a production rollout still need evidence before publication.

## Reproducing checks

- Run `cargo test --locked --workspace` and `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` from the workspace.
- Build the CLI and registry binaries. Set RUVEX_TEST_MONGODB_URI to a disposable loopback MongoDB instance. Run scripts/test-registry.ps1 with -VerifyArtifact and -CliBinary pointing to the built executable. This exercises the public CLI against the same service used for authentication and moderation.
- Run scripts/test-generated-template.ps1 for each template and run scripts/test-signed-update.cjs with a packaged-size executable and the platform identifier. Update payloads share the existing 64 MiB artifact limit.
- Run `cargo bench --locked -p ruvex-generator --bench generation` for repeatable local render and generation timings. Compare results from the same hardware, profile and filesystem.
- Stage Cargo release sources with scripts/prepare-cargo-release.ps1. Verify the packaged file list and run CLI tests from that workspace. Distribution manifest tests must use checksums from the actual release archives before publication.
