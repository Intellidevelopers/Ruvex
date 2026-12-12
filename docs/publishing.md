# Publishing Ruvex

From a reviewed source checkout, install the CLI with `cargo install --locked --path crates/ruvex-cli`. This builds the executable with the templates from the same checkout. Run `ruvex list --offline` to verify the installed catalog.

## Using generated projects in production

Use a reviewed Ruvex release in development or CI. For example:

```sh
ruvex create fastify-api inventory-api --no-interactive --install
cd inventory-api
npm test
npm run build
node dist/index.js
```

The generated repository owns its source, configuration, tests and dependency lockfiles. Commit those files to your application's repository. Its deployment pipeline can install from the lockfile, run tests and deploy the compiled service without installing Ruvex. For Fastify, set HOST and PORT for your hosting environment. Configure secrets in the deployment environment and supply persistent storage for application data.

Use `--offline --no-interactive` without `--install` to scaffold an embedded template on a disconnected machine. Dependency installation needs an installed native toolchain and access to its package cache or registry.

## Publishing the CLI as open source

1. Review the files to publish, the MIT license and copyright attribution. Check the Git index for credentials, local databases, downloaded toolchains and build products before committing. Keep the workspace Cargo.lock under version control.
2. Create a public repository under your chosen GitHub account or organization and push the reviewed source. Open a pull request and verify the workspace, MongoDB, generated-project and platform jobs.
3. Tag the tested commit with its matching version (for example, `v1.0.0`). In GitHub Actions, run **Prepare release artifacts** against that tag. Download each platform archive and its checksum from the workflow run. Test the packaged binary on its target operating system.
4. Draft a GitHub Release for that tag. Attach the archives and checksum files, list supported platforms, include installation commands, and publish the reviewed draft. Users extract the archive, put the ruvex executable on PATH and run `ruvex --version`. Signed automatic updates require the additional signing and feed steps in signed-updates.md.

Publishing the source repository and releasing CLI binaries are independent of operating a public template registry. Built-in templates ship inside the executable.

### Optional crates.io distribution

From a clean release checkout, run `./scripts/prepare-cargo-release.ps1 -Destination ../ruvex-cargo-release` in PowerShell. Run Cargo packaging commands from that staged workspace. It contains the CLI catalog and server OpenAPI schema inside their respective crates. The CLI build restores original filenames before embedding them, including nested Cargo.toml files that Cargo otherwise omits from archives.

Inspect each crate with `cargo package --list -p PACKAGE`. Validate local source with `cargo test --locked --workspace`. Publish dependencies before dependents, starting with ruvex-core, then ruvex-template, then the generator, Git, hook and registry client crates, and finally the CLI. For each package run `cargo publish --dry-run -p PACKAGE` after its dependencies are available. Review the package contents and use an authorized maintainer account for the actual release. Verify the released CLI from a fresh Cargo home and generate an offline project.
### Homebrew, Scoop and Debian

The release workflow prepares a Homebrew formula for macOS and Linux, a Scoop manifest for Windows, and Debian packages for both Linux architectures. The manifest job checks every archive against its SHA-256 file before generating URLs for the version tag. Publish the matched archives at that tag before distributing the manifests. Install the formula through your tap or the Scoop manifest through your bucket and check `ruvex list --offline` on a clean host. For Debian, install the matching package with `sudo apt install ./ruvex_VERSION_ARCH.deb`. The Linux release job installs its own package and generates a project as a smoke test.

### Registry verification at publication

Before storing a new template or version, the registry fetches its HTTPS artifact and compares the SHA-256 digest with the publication request. Use a direct archive URL on an operator-approved origin. The default origin is `https://codeload.github.com`. Operators can replace it using `RUVEX_ARTIFACT_ORIGINS`, a comma-separated list of exact HTTPS origins including any nonstandard ports. Configure only archive services you control or trust. For an internal certificate authority, set `RUVEX_EXTRA_CA_CERT` to its PEM file on the registry host.

Redirects are rejected. A download has a 30-second deadline and a 64 MiB maximum. A checksum mismatch or disallowed origin returns HTTP 422. If all four verification slots are occupied, retry after HTTP 429. Existing records keep their original metadata. Clients continue checking the digest at download time, including when an archive host changes the file after publication.
