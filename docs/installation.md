# Installing Ruvex

## From a reviewed source checkout

Install Rust and the native linker for your operating system. In the root of this workspace run:

```sh
cargo install --locked --path crates/ruvex-cli
ruvex --version
ruvex list --offline
```

Cargo installs the executable in its bin directory. By default this is $HOME/.cargo/bin on macOS and Linux and %USERPROFILE%\.cargo\bin on Windows. Add that directory to PATH if your terminal cannot find ruvex.

## From a release archive

Choose the archive for your operating system and CPU from the maintainer's GitHub Release. Compare its SHA-256 digest against the trusted release digest before extracting it.

- PowerShell: use `Get-FileHash -Algorithm SHA256 -LiteralPath ARCHIVE.zip`, then `Expand-Archive -LiteralPath ARCHIVE.zip -DestinationPath ./ruvex-release`. Put the extracted ruvex.exe in a directory on PATH.
- macOS: use `shasum -a 256 ARCHIVE.tar.gz`, then `tar -xzf ARCHIVE.tar.gz`. Install the extracted ruvex executable into a directory on PATH.
- Linux: use `sha256sum ARCHIVE.tar.gz`, then `tar -xzf ARCHIVE.tar.gz`. Use `install -m 0755 PATH_TO_EXTRACTED_RUVEX ~/.local/bin/ruvex` after creating ~/.local/bin and adding it to PATH.

Use the filename and paths from your selected archive. Run `ruvex doctor` to inspect local toolchains, cache paths and configured registries.

## First project

Run `ruvex` in a terminal to choose a template interactively. To check offline generation from a script:

```sh
ruvex create rust-cli hello-world --offline --no-interactive
cd hello-world
cargo run
```

Built-in generation requires no account or registry connection. Install the native toolchain for any project you intend to run. Use --install during online generation to let Ruvex set up that template's dependencies.
