# Publish Ruvex to GitHub Releases and npm

Ruvex has two public distribution channels. GitHub hosts the source and standalone downloads. The scoped npm package, `@intellidevelopers/ruvex`, installs a `ruvex` command that starts the native binary for the user's platform. Both channels use the same version and release build. Publishing the CLI does not deploy a MongoDB registry or publish user templates.

## Before the first release

1. Use a GitHub account with write access to `Intellidevelopers/Ruvex`. Enable Actions. In repository settings, create an environment named `release` and add release reviewers if your plan supports them. The release job requests permission to create GitHub Releases.
2. Sign in to npm with an account that owns the `intellidevelopers` user scope or can publish packages in that organization. GitHub and npm account ownership are separate. Enable two-factor authentication. If the scope belongs to someone else, resolve ownership before creating a public release.
3. Install Git, Node.js with npm and a Rust toolchain for local checks. Windows PowerShell examples below assume the repository is the current directory. For CI, enable the Windows, macOS and Linux runners listed in the release workflow.
4. Rotate the Atlas password previously found in a test and retire all older staged archives. Use freshly built artifacts. Keep credentials in the registry host or release environment.
5. Check that the Rust workspace version and `npm/package.json` version match. Review the changelog, CI results and open acceptance items in `docs/requirements-gap-audit.md`. The release workflow packages Linux GNU binaries; musl/Alpine is outside the published binary matrix.

## Build the GitHub release

Commit the reviewed source and workflow to the default branch. Wait for CI, template validation and security checks for that commit. From the clean checkout, tag exactly that commit:

```sh
git status --short
git tag -a v1.0.0 -m "Ruvex 1.0.0"
git push origin v1.0.0
```

In **Actions → Prepare release artifacts → Run workflow**, select the **v1.0.0 tag**. A dispatch against a branch only prepares workflow artifacts. A dispatch against a matching version tag also runs the protected public-release job. Review any environment approval request.

The workflow builds six standalone archives, checksums, Debian packages and distribution manifests. It verifies archive checksums, extracts each binary, packs npm, installs that exact tarball on Linux, checks the version and generates an offline project. The resulting GitHub Release includes the scoped npm tarball and its SHA-256 file. Verify the release is visible while signed out and download the files from the intended repository.

## Publish the exact npm tarball

Download `intellidevelopers-ruvex-1.0.0.tgz` and its `.sha256` file from the GitHub Release into a clean directory. Verify them in PowerShell:

```powershell
$file = 'intellidevelopers-ruvex-1.0.0.tgz'
$expected = ((Get-Content "$file.sha256" -Raw).Trim() -split '\s+')[0]
if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $expected) { throw 'Checksum mismatch' }
tar -tf $file
```

Check the archive contains the launcher, six native executables, README, license and manifest. Authenticate interactively on your machine. Complete npm's browser and second-factor prompts there.

```sh
npm login --registry=https://registry.npmjs.org/
npm whoami --registry=https://registry.npmjs.org/
npm publish ./intellidevelopers-ruvex-1.0.0.tgz --access public --dry-run
npm publish ./intellidevelopers-ruvex-1.0.0.tgz --access public --registry=https://registry.npmjs.org/
```

Publish the downloaded tarball. A source checkout of the npm directory has no bundled binaries until release preparation completes. Keep the second-factor code and npm credentials out of source, issues and chat.

## Verify public installation

In a new directory, use a clean npm cache and pin the exact version. The first npm download requires internet. The generated Rust project can then be created offline.

```powershell
$cache = Join-Path ([IO.Path]::GetTempPath()) ("ruvex-npm-" + [guid]::NewGuid())
npm view @intellidevelopers/ruvex@1.0.0 version dist.integrity --registry=https://registry.npmjs.org/
npm exec --cache $cache --yes --package=@intellidevelopers/ruvex@1.0.0 -- ruvex --version
npm exec --cache $cache --yes --package=@intellidevelopers/ruvex@1.0.0 -- ruvex create rust-cli hello --offline --no-interactive
cd hello
cargo test
```

Verify a fresh install on Windows, macOS and Linux before announcing support. Global users can install the pinned version with `npm install --global @intellidevelopers/ruvex@1.0.0`. Use npm to upgrade or uninstall that installation.

## Recovery and subsequent releases

- **npm ENEEDAUTH or E403**. Run `npm whoami`, confirm the registry, verify scope ownership and complete two-factor authentication. A successful dry run checks packaging but does not establish publish rights.
- **An existing version or tag**. Inspect its published contents. npm versions are immutable. Ship corrections with a new patch version, changelog entry, tag and new artifacts.
- **GitHub succeeded and npm failed**. Keep the verified GitHub Release. Resolve authentication or scope access, then publish the same checksum-verified tarball.
- **A released version is faulty**. Document the issue on GitHub and publish a fixed version. Deprecate the affected npm version with a specific migration message using `npm deprecate @intellidevelopers/ruvex@VERSION "Upgrade to FIXED_VERSION"`. Users can temporarily install a known-good exact version.
- **Automating npm later**. Configure npm trusted publishing for the exact repository, workflow and environment before enabling unattended publication. The workflow in this repository leaves npm publication under the maintainer's authenticated session.

See [npm publish](https://docs.npmjs.com/cli/commands/npm-publish/) and [trusted publishing](https://docs.npmjs.com/trusted-publishers/) for account and registry configuration.
