# Ruvex CLI

Generate projects from 20 embedded templates. This package provides the native Ruvex CLI for Windows, macOS and glibc Linux on x64 and ARM64. Node.js 18 or newer launches the matching executable. All six binaries are included so installation needs no postinstall script or additional download.

```sh
npm install --global @intellidevelopers/ruvex
ruvex --version
ruvex list --offline
ruvex create express-api my-api --install
```

For a one-off invocation with a pinned version:

```sh
npm exec --yes --package=@intellidevelopers/ruvex@1.0.0 -- ruvex create rust-cli demo --offline --no-interactive
```

Use the generated project's README for its runtime, tests and deployment instructions. Ecosystem dependency installation needs its own toolchain. For signed standalone updates use the standalone distribution; manage this installation with npm.

[Source and documentation](https://github.com/Intellidevelopers/Ruvex) · [Release downloads](https://github.com/Intellidevelopers/Ruvex/releases)
