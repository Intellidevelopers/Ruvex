# Ruvex CLI

Generate projects from 20 embedded templates. This package provides the native Ruvex CLI for Windows, macOS and glibc Linux on x64 and ARM64. Node.js 18 or newer launches the matching executable. All six binaries are included so installation needs no postinstall script or additional download.

## Install Ruvex 2.0.0

Install the versioned npm package with the following commands:

```sh
npm install --global @intellidevelopers/ruvex@2.0.0
ruvex --version
```

The expected output is `ruvex 2.0.0`. The CLI supports Node.js 18 or newer. Use **Node.js 22 or newer** for the Express project below.

## Modular monolith projects

Run `ruvex generate --feature reports` from the generated project root. Each feature lives under `src/modules/reports/` and registers with the application in the same command.

| Template | What gets registered | How to use it |
| --- | --- | --- |
| Express | Router, controller, service, repository, interface, types, schema and validation | GET or POST /api/v1/reports |
| NestJS | Feature module with a decorated controller and injectable service | GET or POST /api/v1/reports |
| Fastify | Encapsulated plugin with validation, service and repository | GET or POST /api/v1/reports |
| Node CLI | ES module command in the command dispatcher | node src/index.js reports hello |

The generated API collection accepts a JSON object such as `{"name":"Weekly summary"}`. POST returns the record with its ID. GET lists the records created during that app instance. Connect a persistent repository before using these sample collections for durable data.

Use a fresh v2 template for the matching module registry. Existing v1 projects keep their current source layout when the CLI is upgraded. Feature generation refuses to overwrite an existing module.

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
ruvex generate --feature reports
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
npm exec --yes --package=@intellidevelopers/ruvex@2.0.0 -- ruvex create rust-cli demo --offline --no-interactive
```

Use the generated project's README for its runtime, tests and deployment instructions. Ecosystem dependency installation needs its own toolchain. For signed standalone updates use the standalone distribution; manage this installation with npm.

[Source and documentation](https://github.com/Intellidevelopers/Ruvex) · [Release downloads](https://github.com/Intellidevelopers/Ruvex/releases)
