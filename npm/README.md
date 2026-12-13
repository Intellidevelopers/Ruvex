# Ruvex CLI

Generate projects from 20 embedded templates. This package provides the native Ruvex CLI for Windows, macOS and glibc Linux on x64 and ARM64. Node.js 18 or newer launches the matching executable. All six binaries are included so installation needs no postinstall script or additional download.

## Install Ruvex 1.0.0

Ruvex 1.0.0 is live on [npm](https://www.npmjs.com/package/@intellidevelopers/ruvex/v/1.0.0) and [GitHub Releases](https://github.com/Intellidevelopers/Ruvex/releases/tag/v1.0.0). With Node.js and npm installed, run:

```sh
npm install --global @intellidevelopers/ruvex@1.0.0
ruvex --version
```

The expected output is `ruvex 1.0.0`. The CLI supports Node.js 18 or newer. Use **Node.js 22 or newer** for the Express project below.

## Launch the interactive menu

Open a terminal in the directory where you keep your projects and run:

```sh
ruvex
```

Choose **Create a project**, select a template, enter a project name and choose whether to install its dependencies. Choose **Explore local templates** to browse the 20 built-in templates offline. In CI or a redirected terminal, use an explicit command such as the example below.

## Example: generate, test and run an Express API

Start in a directory where `inventory-api` does not already exist. After installing Ruvex, run these commands in your first terminal:

```sh
ruvex create express-api inventory-api --install --no-interactive
cd inventory-api
npm test
npm start
```

Ruvex creates the TypeScript application and installs its dependencies. The test command builds the app and exercises task validation, creation and listing over HTTP. The start command serves the compiled application on port 3000 by default.

Leave the server running. In a second terminal, check the health endpoint:

```sh
node -e "fetch('http://localhost:3000/health').then(r => r.json()).then(console.log)"
```

Expect `{ status: 'ok' }`. You can also open `http://localhost:3000/health` in a browser. Press **Ctrl+C** in the first terminal to stop the server. To continue development, run `npm run dev` inside `inventory-api`.

For a one-off invocation with a pinned version:

```sh
npm exec --yes --package=@intellidevelopers/ruvex@1.0.0 -- ruvex create rust-cli demo --offline --no-interactive
```

Use the generated project's README for its runtime, tests and deployment instructions. Ecosystem dependency installation needs its own toolchain. For signed standalone updates use the standalone distribution; manage this installation with npm.

[Source and documentation](https://github.com/Intellidevelopers/Ruvex) · [Release downloads](https://github.com/Intellidevelopers/Ruvex/releases)
